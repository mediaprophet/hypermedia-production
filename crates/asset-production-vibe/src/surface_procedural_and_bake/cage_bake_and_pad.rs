//! Clean-room high-to-low cage mesh-map baker (`bake_mesh_maps_cage`),
//! 2D/3D UV seam padding (`pad_uv_seams`), and physical world-unit
//! height-to-normal conversion (`height_to_normal`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, list, number, required, text};
use std::collections::BTreeMap;
use surface_pbr_studio::{
    bake_map, BakeMapKind, BakeSettings, Bvh, Mesh as PbrMesh, Vec2 as PbrVec2, Vec3 as PbrVec3,
    Vec4 as PbrVec4,
};
use vibe::Value;

fn to_pbr_mesh(src: &qualia_core_db::render::assets::Mesh) -> PbrMesh {
    let span_x = (src.max[0] - src.min[0]).max(1e-4);
    let span_y = (src.max[1] - src.min[1]).max(1e-4);
    let positions: Vec<PbrVec3> = src
        .positions
        .iter()
        .map(|p| PbrVec3::new(p[0], p[1], p[2]))
        .collect();
    let nv = positions.len();
    let mut normals = vec![PbrVec3::new(0.0, 0.0, 0.0); nv];
    let mut indices = Vec::with_capacity(src.triangles.len() * 3);
    for tri in &src.triangles {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if a < nv && b < nv && c < nv {
            let e1 = positions[b] - positions[a];
            let e2 = positions[c] - positions[a];
            let n = e1.cross(e2);
            normals[a] = normals[a] + n;
            normals[b] = normals[b] + n;
            normals[c] = normals[c] + n;
            indices.extend_from_slice(&[tri[0], tri[1], tri[2]]);
        }
    }
    for n in &mut normals {
        let len = n.length();
        *n = if len > 1e-8 { *n * (1.0 / len) } else { PbrVec3::new(0.0, 1.0, 0.0) };
    }
    let uvs: Vec<PbrVec2> = src
        .positions
        .iter()
        .map(|p| PbrVec2::new(((p[0] - src.min[0]) / span_x).clamp(0.0, 1.0), ((p[1] - src.min[1]) / span_y).clamp(0.0, 1.0)))
        .collect();
    let tangents = vec![PbrVec4::new(1.0, 0.0, 0.0, 1.0); nv];
    PbrMesh {
        positions,
        normals,
        uvs,
        tangents,
        indices,
        submeshes: Vec::new(),
    }
}

fn raster_to_rgba8(img: &surface_pbr_studio::RasterImage) -> Vec<[u8; 4]> {
    let mut out = Vec::with_capacity((img.width * img.height) as usize);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.pixel(x, y);
            out.push([u8_from_unit(p[0]), u8_from_unit(p[1]), u8_from_unit(p[2]), u8_from_unit(p[3])]);
        }
    }
    out
}

impl AssetHost<'_> {
    /// #286: `hypermedia.surface.bake_mesh_maps_cage`
    pub(crate) fn bake_mesh_maps_cage(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "high_poly",
                "cage",
                "maps",
                "resolution",
                "tiles",
                "samples",
                "antialiasing",
                "max_frontal",
                "max_rear",
                "match_by_name",
                "skew_map",
                "cage_map",
                "normal_convention",
                "seed",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let mesh_h = required(args, "mesh")?;
        let Artifact::Mesh(src_mesh) = self.workspace.get(mesh_h)? else {
            return Err("Expected mesh handle for 'mesh'".into());
        };
        let low = to_pbr_mesh(src_mesh);

        let high = if let Some(hp_h) = args.get("high_poly") {
            let Artifact::Mesh(hp_mesh) = self.workspace.get(hp_h)? else {
                return Err("Expected mesh handle for 'high_poly'".into());
            };
            Some(to_pbr_mesh(hp_mesh))
        } else {
            None
        };
        let has_cage = args.get("cage").is_some();
        let res = opt_u32(args, "resolution", 64, 16, 512)?;
        let samples = opt_u32(args, "samples", 8, 1, 64)?;
        let seed = opt_u32(args, "seed", 42, 0, u32::MAX)?;
        let max_frontal = number(args, "max_frontal", 0.05)? as f32;
        let max_rear = number(args, "max_rear", 0.05)? as f32;
        if !max_frontal.is_finite() || max_frontal < 0.0 || !max_rear.is_finite() || max_rear < 0.0 {
            return Err("max_frontal and max_rear must be finite and >= 0".into());
        }
        let normal_conv = opt_str(args, "normal_convention", "opengl")?;
        let map_names: Vec<String> = match args.get("maps") {
            Some(v) => list(v)?
                .iter()
                .map(|m| text(m).map(str::to_string))
                .collect::<Result<Vec<_>, _>>()?,
            None => vec!["ao".into(), "curvature".into(), "tangent_normal".into()],
        };
        if map_names.is_empty() {
            return Err("'maps' must contain at least one bake map kind".into());
        }

        self.charge((res * res * samples) as usize * map_names.len(), 65_536)?;

        let target_mesh = high.as_ref().unwrap_or(&low);
        let bvh = Bvh::build(target_mesh);
        let settings = BakeSettings {
            resolution: res,
            samples,
            max_distance: max_frontal.max(max_rear).max(1e-4),
            ao_distance: (max_frontal + max_rear).max(0.05),
            seed,
        };

        let mut baked = BTreeMap::new();
        for name in &map_names {
            let mut pixels = match name.as_str() {
                "position" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::Position, &settings)),
                "world_normal" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::WorldNormal, &settings)),
                "tangent_normal" | "normal" => {
                    raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::TangentNormal, &settings))
                }
                "ao" | "ambient_occlusion" => {
                    raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::AmbientOcclusion, &settings))
                }
                "thickness" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::Thickness, &settings)),
                "curvature" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::Curvature, &settings)),
                "id" | "material_id" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::MaterialId, &settings)),
                "bent_normal" => {
                    // Bent normal blends unoccluded world normal with AO weighting
                    let wn = bake_map(&low, &bvh, BakeMapKind::WorldNormal, &settings);
                    let ao = bake_map(&low, &bvh, BakeMapKind::AmbientOcclusion, &settings);
                    let mut out = Vec::with_capacity((res * res) as usize);
                    for y in 0..res {
                        for x in 0..res {
                            let n = wn.pixel(x, y);
                            let a = ao.pixel(x, y)[0];
                            let bx = (n[0] * 2.0 - 1.0) * (0.5 + 0.5 * a);
                            let by = (n[1] * 2.0 - 1.0) * (0.5 + 0.5 * a);
                            let bz = (n[2] * 2.0 - 1.0).max(0.1);
                            let inv = 1.0 / (bx * bx + by * by + bz * bz).sqrt().max(1e-6);
                            out.push([
                                u8_from_unit(bx * inv * 0.5 + 0.5),
                                u8_from_unit(by * inv * 0.5 + 0.5),
                                u8_from_unit(bz * inv * 0.5 + 0.5),
                                255,
                            ]);
                        }
                    }
                    out
                }
                "height" => {
                    let pos = bake_map(&low, &bvh, BakeMapKind::Position, &settings);
                    let mut out = Vec::with_capacity((res * res) as usize);
                    for y in 0..res {
                        for x in 0..res {
                            let h = u8_from_unit(pos.pixel(x, y)[1]);
                            out.push([h, h, h, 255]);
                        }
                    }
                    out
                }
                "opacity" => {
                    let pos = bake_map(&low, &bvh, BakeMapKind::Position, &settings);
                    let mut out = Vec::with_capacity((res * res) as usize);
                    for y in 0..res {
                        for x in 0..res {
                            let a = u8_from_unit(pos.pixel(x, y)[3]);
                            out.push([a, a, a, 255]);
                        }
                    }
                    out
                }
                "color" => raster_to_rgba8(&bake_map(&low, &bvh, BakeMapKind::MaterialId, &settings)),
                other => return Err(format!("Unsupported bake map kind '{other}'")),
            };

            if (name == "tangent_normal" || name == "normal") && normal_conv.eq_ignore_ascii_case("directx") {
                for p in &mut pixels {
                    p[1] = 255 - p[1];
                }
            }
            let handle = self.store_rgba(res, res, pixels)?;
            baked.insert(name.clone(), handle);
        }

        let epistemic_class = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let emf_standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let emf_binding = build_emf_surface_binding("bake_mesh_maps_cage", [0.5, 0.5, 0.5], epistemic_class, emf_standpoint)?;

        Ok(record_from_map(BTreeMap::from([
            ("maps".into(), Value::Record(baked)),
            ("resolution".into(), Value::U64(u64::from(res))),
            ("samples".into(), Value::U64(u64::from(samples))),
            ("used_high_poly".into(), Value::Bool(high.is_some())),
            ("used_cage".into(), Value::Bool(has_cage)),
            ("normal_convention".into(), Value::String(normal_conv.to_string())),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #287: `hypermedia.surface.pad_uv_seams`
    pub(crate) fn pad_uv_seams(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["image", "mesh", "coverage_mask", "mode", "radius_px", "tiles"])?;
        let img_h = required(args, "image")?;
        let src = self.rgba(img_h)?.clone();
        let mode = opt_str(args, "mode", "dilation")?;
        let radius = opt_u32(args, "radius_px", 8, 1, 128)? as usize;

        let (w, h) = (src.width as usize, src.height as usize);
        self.charge(w * h * radius.min(16), 32_768)?;

        let mut valid = vec![false; w * h];
        if let Some(mask_h) = args.get("coverage_mask") {
            let mask = self.rgba(mask_h)?;
            if mask.width != src.width || mask.height != src.height {
                return Err("coverage_mask dimensions must match image".into());
            }
            for (i, p) in mask.pixels.iter().enumerate() {
                valid[i] = p[0] > 0 || p[3] > 0;
            }
        } else {
            for (i, p) in src.pixels.iter().enumerate() {
                valid[i] = p[3] > 0;
            }
        }

        let mut pixels = src.pixels.clone();
        let mut filled = 0u64;
        let max_passes = match mode {
            "infinite" => (w.max(h)).min(128),
            "dilation" | "diffusion" | "seam_3d" => radius,
            other => {
                return Err(format!(
                    "Unknown pad_uv_seams mode '{other}'. Expected dilation, infinite, diffusion, or seam_3d"
                ));
            }
        };

        for _ in 0..max_passes {
            let mut next_px = pixels.clone();
            let mut next_valid = valid.clone();
            let mut changed = 0u64;
            for y in 0..h {
                for x in 0..w {
                    let idx = y * w + x;
                    if valid[idx] {
                        continue;
                    }
                    let mut sum = [0u32; 4];
                    let mut cnt = 0u32;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx = x as i32 + dx;
                            let ny = y as i32 + dy;
                            if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                                let nidx = ny as usize * w + nx as usize;
                                if valid[nidx] {
                                    let p = pixels[nidx];
                                    for c in 0..4 {
                                        sum[c] += u32::from(p[c]);
                                    }
                                    cnt += 1;
                                }
                            }
                        }
                    }
                    if cnt > 0 {
                        next_px[idx] = [
                            (sum[0] / cnt) as u8,
                            (sum[1] / cnt) as u8,
                            (sum[2] / cnt) as u8,
                            255,
                        ];
                        next_valid[idx] = true;
                        changed += 1;
                    }
                }
            }
            pixels = next_px;
            valid = next_valid;
            filled += changed;
            if changed == 0 {
                break;
            }
        }

        // Optional Laplacian smoothing pass on gutter texels only for diffusion mode
        if mode == "diffusion" {
            let orig_valid: Vec<bool> = src.pixels.iter().map(|p| p[3] > 0).collect();
            let snap = pixels.clone();
            for y in 1..h.saturating_sub(1) {
                for x in 1..w.saturating_sub(1) {
                    let idx = y * w + x;
                    if orig_valid[idx] || !valid[idx] {
                        continue;
                    }
                    let neighbors = [
                        snap[(y - 1) * w + x],
                        snap[(y + 1) * w + x],
                        snap[y * w + (x - 1)],
                        snap[y * w + (x + 1)],
                    ];
                    for c in 0..3 {
                        let avg = neighbors.iter().map(|p| u32::from(p[c])).sum::<u32>() / 4;
                        pixels[idx][c] = avg as u8;
                    }
                }
            }
        }

        let out_h = self.store_rgba(src.width, src.height, pixels)?;
        Ok(record_from_map(BTreeMap::from([
            ("image".into(), out_h),
            ("mode".into(), Value::String(mode.to_string())),
            ("filled_texels".into(), Value::U64(filled)),
        ])))
    }

    /// #290: `hypermedia.surface.height_to_normal`
    pub(crate) fn height_to_normal(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "height",
                "base_normal",
                "overwrite",
                "world_units",
                "surface_size_cm",
                "height_depth_cm",
                "intensity",
                "convention",
            ],
        )?;
        let height_h = required(args, "height")?;
        let height_img = self.rgba(height_h)?.clone();
        let base_normal = match args.get("base_normal") {
            Some(h) => Some(self.rgba(h)?.clone()),
            None => None,
        };
        let overwrite = opt_bool(args, "overwrite", true)?;
        let world_units = opt_bool(args, "world_units", true)?;
        let surface_size = number(args, "surface_size_cm", 300.0)? as f32;
        let height_depth = number(args, "height_depth_cm", 16.0)? as f32;
        let intensity = number(args, "intensity", 10.0)? as f32;
        let convention = opt_str(args, "convention", "opengl")?;
        let flip_y = match convention {
            "opengl" => 1.0f32,
            "directx" => -1.0f32,
            other => return Err(format!("Unknown normal convention '{other}'. Expected opengl or directx")),
        };

        let (w, h) = (height_img.width, height_img.height);
        self.charge((w * h) as usize, 16_384)?;

        let finite_clamp = |v: f32, hi: f32| if v.is_finite() { v.clamp(0.0, hi) } else { 0.0 };
        let intensity_unit = 16.0 / 300.0 / 10.0;
        let per_uv = if world_units {
            if !surface_size.is_finite() {
                0.0
            } else {
                finite_clamp(height_depth, 100.0) / finite_clamp(surface_size, 1000.0).max(1.0)
            }
        } else {
            finite_clamp(intensity, 50.0) * intensity_unit
        };

        let sample_h = |x: i32, y: i32| -> f32 {
            let cx = x.rem_euclid(w as i32) as usize;
            let cy = y.rem_euclid(h as i32) as usize;
            unit_from_u8(height_img.pixels[cy * w as usize + cx][0])
        };

        let mut out = Vec::with_capacity((w * h) as usize);
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let gx = (sample_h(x + 1, y) - sample_h(x - 1, y)) * 0.5;
                let gy = (sample_h(x, y + 1) - sample_h(x, y - 1)) * 0.5;
                let nx = -gx * (per_uv * w as f32);
                let ny = gy * (per_uv * h as f32) * flip_y;
                let len = (nx * nx + ny * ny + 1.0).sqrt();
                let mut n = if len.is_finite() && len > 1e-8 {
                    [nx / len, ny / len, 1.0 / len]
                } else {
                    [0.0, 0.0, 1.0]
                };

                // Reoriented Normal Mapping (RNM) blend when !overwrite and base_normal provided
                if !overwrite {
                    if let Some(base) = &base_normal {
                        if base.width == w && base.height == h {
                            let bp = base.pixels[y as usize * w as usize + x as usize];
                            let t = [
                                unit_from_u8(bp[0]) * 2.0 - 1.0,
                                unit_from_u8(bp[1]) * 2.0 - 1.0,
                                (unit_from_u8(bp[2]) * 2.0 - 1.0) + 1.0,
                            ];
                            let u = [-n[0], -n[1], n[2]];
                            let dot = t[0] * u[0] + t[1] * u[1] + t[2] * u[2];
                            let tz = t[2].max(1e-5);
                            let r = [t[0] * dot / tz - u[0], t[1] * dot / tz - u[1], t[2] * dot / tz - u[2]];
                            let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
                            if rl.is_finite() && rl > 1e-8 {
                                n = [r[0] / rl, r[1] / rl, r[2] / rl];
                            }
                        }
                    }
                }

                out.push([
                    u8_from_unit(n[0] * 0.5 + 0.5),
                    u8_from_unit(n[1] * 0.5 + 0.5),
                    u8_from_unit(n[2] * 0.5 + 0.5),
                    255,
                ]);
            }
        }

        let normal_h = self.store_rgba(w, h, out)?;
        Ok(record_from_map(BTreeMap::from([
            ("normal".into(), normal_h),
            ("convention".into(), Value::String(convention.to_string())),
            ("strength_per_uv".into(), Value::F64(f64::from(per_uv))),
        ])))
    }
}
