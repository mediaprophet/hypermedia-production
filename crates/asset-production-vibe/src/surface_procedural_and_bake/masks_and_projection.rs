//! Clean-room mesh-map smart mask generator (`generate_mesh_mask`) and
//! seamless 3D procedural/image projector (`project_3d_pattern`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, number, record, required};
use std::collections::BTreeMap;
use vibe::Value;

fn eval_3d_procedural(kind: &str, p: [f32; 3], seed: u32) -> f32 {
    match kind {
        "clouds" | "perlin" | "noise" => fbm_3d(p, 5, seed),
        "grunge" => {
            let a = fbm_3d(p, 5, seed);
            let b = fbm_3d([p[0] * 3.7, p[1] * 3.7, p[2] * 3.7], 3, seed ^ 0x55);
            clamp01(((a * 0.7 + b * 0.3) - 0.45) * 3.5 + 0.5)
        }
        "scratches" => {
            let n = value_noise_3d([p[0] * 0.2, p[1] * 6.0, p[2] * 6.0], seed);
            let line = 1.0 - ((n - 0.5).abs() * 32.0).min(1.0);
            let gate = smoothstep(0.45, 0.7, value_noise_3d(p, seed ^ 0x99));
            clamp01(line * gate)
        }
        "wood" | "bark" => {
            let warp = fbm_3d([p[0] * 0.2, p[1] * 0.6, p[2]], 3, seed);
            let t = ((p[1] + (warp - 0.5) * 0.9) * 5.0).rem_euclid(1.0);
            let ring = 1.0 - smoothstep(0.45, 1.0, t);
            let fiber = value_noise_3d([p[0] * 2.0, p[1] * 24.0, p[2]], seed ^ 0x3C);
            clamp01(ring * 0.65 + fiber * 0.35)
        }
        "bricks" => {
            let row = (p[1] * 2.0).floor() as i32;
            let x = p[0] + if row.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
            let fx = x.rem_euclid(1.0);
            let fy = (p[1] * 2.0).rem_euclid(1.0);
            let edge = fx.min(1.0 - fx).min(fy.min(1.0 - fy) * 0.5);
            smoothstep(0.02, 0.05, edge)
        }
        "tiles" => {
            let fx = p[0].rem_euclid(1.0);
            let fy = p[1].rem_euclid(1.0);
            let edge = fx.min(1.0 - fx).min(fy.min(1.0 - fy));
            smoothstep(0.02, 0.04, edge)
        }
        "weave" | "twill" => {
            let period = if kind == "twill" { 4 } else { 2 };
            let cx = (p[0] * 2.0).floor() as i32;
            let cy = (p[1] * 2.0).floor() as i32;
            let fx = (p[0] * 2.0).rem_euclid(1.0);
            let fy = (p[1] * 2.0).rem_euclid(1.0);
            let warp = (cx + cy).rem_euclid(period) < period / 2;
            let across = if warp { fy } else { fx };
            clamp01((std::f32::consts::PI * across).sin().max(0.0).sqrt())
        }
        "checker" => {
            let c = p[0].floor() as i32 + p[1].floor() as i32 + p[2].floor() as i32;
            if c.rem_euclid(2) == 0 { 1.0 } else { 0.0 }
        }
        "stripes" => if p[0].rem_euclid(1.0) < 0.5 { 1.0 } else { 0.0 },
        "cells" | "voronoi" => periodic_voronoi_2d(p[0], p[1], 4, seed),
        _ => fbm_3d(p, 4, seed),
    }
}

impl AssetHost<'_> {
    /// #288: `hypermedia.surface.generate_mesh_mask`
    pub(crate) fn generate_mesh_mask(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "generator",
                "mesh_maps",
                "balance",
                "contrast",
                "grunge_amount",
                "grunge_scale",
                "micro_height",
                "target_id_color",
                "seed",
            ],
        )?;
        let generator = opt_str(args, "generator", "edge_wear")?;
        let maps_rec = record(required(args, "mesh_maps")?)?;
        let balance = number(args, "balance", 0.5)? as f32;
        let contrast = number(args, "contrast", 0.5)? as f32;
        let grunge_amount = number(args, "grunge_amount", 0.25)? as f32;
        let grunge_scale = (number(args, "grunge_scale", 6.0)? as f32).clamp(0.5, 64.0);
        let seed = opt_u32(args, "seed", 13, 0, u32::MAX)?;

        // Resolve dimensions from the first supplied mesh map
        let first_h = maps_rec
            .values()
            .next()
            .ok_or_else(|| "mesh_maps must contain at least one baked map handle".to_string())?;
        let (w, h) = {
            let img = self.rgba(first_h)?;
            (img.width, img.height)
        };
        self.charge((w * h) as usize, 16_384)?;

        let get_map = |key: &str| -> Result<Option<crate::graphics::Rgba>, String> {
            match maps_rec.get(key) {
                Some(hv) => {
                    let img = self.rgba(hv)?.clone();
                    if img.width != w || img.height != h {
                        return Err(format!("mesh_maps.{key} dimensions must match ({w}x{h})"));
                    }
                    Ok(Some(img))
                }
                None => Ok(None),
            }
        };

        let curvature = get_map("curvature")?;
        let ao = get_map("ao")?;
        let thickness = get_map("thickness")?;
        let position = get_map("position")?;
        let world_normal = get_map("world_normal")?;
        let id_map = get_map("id")?;
        let micro_height = match args.get("micro_height") {
            Some(hv) => Some(self.rgba(hv)?.clone()),
            None => None,
        };

        let target_id = match args.get("target_id_color") {
            Some(Value::List(items)) if items.len() >= 3 => [
                val_f32(&items[0], "target_id_color")?,
                val_f32(&items[1], "target_id_color")?,
                val_f32(&items[2], "target_id_color")?,
            ],
            _ => [1.0, 0.0, 0.0],
        };

        let mut pixels = Vec::with_capacity((w * h) as usize);
        let mut hist = [0u64; 8];
        let mut mean_acc = 0.0f64;

        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) as usize;
                let u = x as f32 / w as f32;
                let v = y as f32 / h as f32;
                let pos_3d = position
                    .as_ref()
                    .map(|p| {
                        let px = p.pixels[idx];
                        [unit_from_u8(px[0]), unit_from_u8(px[1]), unit_from_u8(px[2])]
                    })
                    .unwrap_or([u, v, 0.0]);
                let grunge = fbm_3d(
                    [pos_3d[0] * grunge_scale, pos_3d[1] * grunge_scale, pos_3d[2] * grunge_scale],
                    4,
                    seed,
                );

                let base = match generator {
                    "edge_wear" | "curvature" => {
                        let c = curvature
                            .as_ref()
                            .map(|m| unit_from_u8(m.pixels[idx][0]))
                            .unwrap_or(0.5);
                        // Convex edges have curvature > 0.5
                        clamp01((c - 0.5) * 2.0)
                    }
                    "dirt" | "ao" => {
                        let a = ao
                            .as_ref()
                            .map(|m| unit_from_u8(m.pixels[idx][0]))
                            .unwrap_or(1.0);
                        clamp01(1.0 - a)
                    }
                    "thin_areas" => {
                        let t = thickness
                            .as_ref()
                            .map(|m| unit_from_u8(m.pixels[idx][0]))
                            .unwrap_or(1.0);
                        clamp01(1.0 - t)
                    }
                    "position_gradient" => clamp01(pos_3d[1]),
                    "direction_gradient" => {
                        let ny = world_normal
                            .as_ref()
                            .map(|m| unit_from_u8(m.pixels[idx][1]) * 2.0 - 1.0)
                            .unwrap_or(1.0);
                        clamp01(ny)
                    }
                    "id_select" => {
                        let p = id_map
                            .as_ref()
                            .map(|m| m.pixels[idx])
                            .unwrap_or([0, 0, 0, 255]);
                        let dr = unit_from_u8(p[0]) - target_id[0];
                        let dg = unit_from_u8(p[1]) - target_id[1];
                        let db = unit_from_u8(p[2]) - target_id[2];
                        let dist = (dr * dr + dg * dg + db * db).sqrt();
                        smoothstep(0.25, 0.05, dist)
                    }
                    "dripping_rust" => {
                        let a = ao.as_ref().map(|m| 1.0 - unit_from_u8(m.pixels[idx][0])).unwrap_or(0.3);
                        let streak = periodic_fbm_2d(u * 4.0, v * 0.5, 4, 3, seed ^ 0xA5);
                        clamp01(a * 0.6 + streak * 0.4)
                    }
                    other => return Err(format!("Unsupported smart-mask generator '{other}'")),
                };

                let micro = micro_height
                    .as_ref()
                    .filter(|m| m.width == w && m.height == h)
                    .map(|m| (unit_from_u8(m.pixels[idx][0]) - 0.5) * 0.35)
                    .unwrap_or(0.0);

                let mixed = clamp01(base + (grunge - 0.5) * grunge_amount + micro);
                let gain = 1.0 + contrast.clamp(0.0, 1.0) * 6.0;
                let shaped = clamp01((mixed - (1.0 - balance.clamp(0.0, 1.0))) * gain + 0.5);
                mean_acc += f64::from(shaped);
                let bin = ((shaped * 8.0).floor() as usize).min(7);
                hist[bin] += 1;
                let byte = u8_from_unit(shaped);
                pixels.push([byte, byte, byte, 255]);
            }
        }

        let mask_h = self.store_rgba(w, h, pixels)?;
        let hist_val = Value::List(hist.into_iter().map(Value::U64).collect());
        Ok(record_from_map(BTreeMap::from([
            ("mask".into(), mask_h),
            ("generator".into(), Value::String(generator.to_string())),
            ("mean_coverage".into(), Value::F64(mean_acc / f64::from(w * h))),
            ("histogram_8bin".into(), hist_val),
        ])))
    }

    /// #289: `hypermedia.surface.project_3d_pattern`
    pub(crate) fn project_3d_pattern(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "source_kind",
                "procedural",
                "image",
                "projection",
                "resolution",
                "scale",
                "rotation_deg",
                "offset",
                "blend_sharpness",
                "mirror_axis",
                "seed",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let mesh_h = required(args, "mesh")?;
        let Artifact::Mesh(src_mesh) = self.workspace.get(mesh_h)? else {
            return Err("Expected mesh handle for 'mesh'".into());
        };
        let min = src_mesh.min;
        let max = src_mesh.max;
        let span = [
            (max[0] - min[0]).max(1e-4),
            (max[1] - min[1]).max(1e-4),
            (max[2] - min[2]).max(1e-4),
        ];

        let source_kind = opt_str(args, "source_kind", "procedural")?;
        let procedural = opt_str(args, "procedural", "wood")?;
        let projection = opt_str(args, "projection", "triplanar")?;
        let res = opt_u32(args, "resolution", 64, 8, MAX_SURFACE_DIM)?;
        let scale = (number(args, "scale", 2.0)? as f32).clamp(1e-3, 128.0);
        let rot = (number(args, "rotation_deg", 0.0)? as f32).to_radians();
        let sharpness = (number(args, "blend_sharpness", 4.0)? as f32).clamp(0.5, 32.0);
        let mirror_axis = opt_str(args, "mirror_axis", "none")?;
        let seed = opt_u32(args, "seed", 19, 0, u32::MAX)?;
        let src_img = match args.get("image") {
            Some(h) => Some(self.rgba(h)?.clone()),
            None => None,
        };
        if source_kind == "image" && src_img.is_none() {
            return Err("source_kind='image' requires an 'image' handle".into());
        }

        self.charge((res * res) as usize, 16_384)?;
        let (cr, sr) = (rot.cos(), rot.sin());
        let mut pixels = Vec::with_capacity((res * res) as usize);

        for y in 0..res {
            for x in 0..res {
                let u = x as f32 / res as f32;
                let v = y as f32 / res as f32;
                // Map UV onto normalized mesh bounding domain for deterministic world-space coordinates
                let mut wp = [
                    (u - 0.5) * span[0] / span[0].max(span[1]).max(span[2]),
                    (v - 0.5) * span[1] / span[0].max(span[1]).max(span[2]),
                    ((u + v) * 0.5 - 0.5) * span[2] / span[0].max(span[1]).max(span[2]),
                ];
                match mirror_axis {
                    "x" => wp[0] = wp[0].abs(),
                    "y" => wp[1] = wp[1].abs(),
                    "z" => wp[2] = wp[2].abs(),
                    _ => {}
                }
                let rx = (wp[0] * cr - wp[1] * sr) * scale;
                let ry = (wp[0] * sr + wp[1] * cr) * scale;
                let rz = wp[2] * scale;

                let sample_2d = |su: f32, sv: f32| -> [f32; 4] {
                    if let Some(img) = &src_img {
                        if source_kind == "image" {
                            return sample_toroidal_rgba(img.width, img.height, &img.pixels, su, sv);
                        }
                    }
                    let val = eval_3d_procedural(procedural, [su, sv, 0.0], seed);
                    [val, val, val, 1.0]
                };

                let rgba = match projection {
                    "uv" => sample_2d(u * scale, v * scale),
                    "planar" | "decal" => {
                        let in_decal = projection != "decal"
                            || ((0.0..=1.0).contains(&(rx + 0.5)) && (0.0..=1.0).contains(&(ry + 0.5)));
                        if in_decal {
                            sample_2d(rx + 0.5, ry + 0.5)
                        } else {
                            [0.0, 0.0, 0.0, 0.0]
                        }
                    }
                    "spherical" => {
                        let theta = rz.atan2(rx) / std::f32::consts::TAU + 0.5;
                        let r = (rx * rx + ry * ry + rz * rz).sqrt().max(1e-6);
                        let phi = (ry / r).clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
                        sample_2d(theta, phi)
                    }
                    "cylindrical" => {
                        let theta = rz.atan2(rx) / std::f32::consts::TAU + 0.5;
                        sample_2d(theta, ry + 0.5)
                    }
                    "triplanar" => {
                        if source_kind == "image" {
                            let wx = (rx.abs() + 0.1).powf(sharpness);
                            let wy = (ry.abs() + 0.1).powf(sharpness);
                            let wz = (rz.abs() + 0.1).powf(sharpness);
                            let inv = 1.0 / (wx + wy + wz);
                            let px = sample_2d(ry, rz);
                            let py = sample_2d(rx, rz);
                            let pz = sample_2d(rx, ry);
                            [
                                (px[0] * wx + py[0] * wy + pz[0] * wz) * inv,
                                (px[1] * wx + py[1] * wy + pz[1] * wz) * inv,
                                (px[2] * wx + py[2] * wy + pz[2] * wz) * inv,
                                1.0,
                            ]
                        } else {
                            let val = eval_3d_procedural(procedural, [rx, ry, rz], seed);
                            [val, val, val, 1.0]
                        }
                    }
                    other => {
                        return Err(format!(
                            "Unknown projection '{other}'. Expected uv, triplanar, planar, spherical, cylindrical, or decal"
                        ));
                    }
                };
                pixels.push([
                    u8_from_unit(rgba[0]),
                    u8_from_unit(rgba[1]),
                    u8_from_unit(rgba[2]),
                    u8_from_unit(rgba[3]),
                ]);
            }
        }

        let mean_rgb = mean_linear_rgb_from_rgba8(&pixels);
        let epistemic_class = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let emf_standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let emf_binding = build_emf_surface_binding(procedural, mean_rgb, epistemic_class, emf_standpoint)?;
        let img_h = self.store_rgba(res, res, pixels)?;
        Ok(record_from_map(BTreeMap::from([
            ("image".into(), img_h),
            ("projection".into(), Value::String(projection.to_string())),
            ("source_kind".into(), Value::String(source_kind.to_string())),
            ("resolution".into(), Value::U64(u64::from(res))),
            ("emf_binding".into(), emf_binding),
        ])))
    }
}
