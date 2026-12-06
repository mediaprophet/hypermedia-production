//! Clean-room PBR physical albedo/metalness validator (`validate_pbr_albedo`)
//! and template-driven multi-engine channel packer (`export_packed_texture_set`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use crate::{fields, record, required};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #291: `hypermedia.surface.validate_pbr_albedo`
    pub(crate) fn validate_pbr_albedo(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &["base_color", "metallic", "mode", "albedo_dark_srgb", "metal_low_pct"],
        )?;
        let bc_h = required(args, "base_color")?;
        let bc = self.rgba(bc_h)?.clone();
        let metallic = match args.get("metallic") {
            Some(h) => {
                let m = self.rgba(h)?.clone();
                if m.width != bc.width || m.height != bc.height {
                    return Err("metallic dimensions must match base_color".into());
                }
                Some(m)
            }
            None => None,
        };
        let mode = opt_str(args, "mode", "combined")?;
        let check_albedo = matches!(mode, "combined" | "albedo");
        let check_metal = matches!(mode, "combined" | "metal");
        if !check_albedo && !check_metal {
            return Err(format!("Unknown validation mode '{mode}'. Expected combined, albedo, or metal"));
        }
        let albedo_dark = opt_u32(args, "albedo_dark_srgb", 30, 0, 128)? as f32 / 255.0;
        let albedo_bright = 240.0 / 255.0;
        let metal_low = opt_u32(args, "metal_low_pct", 60, 10, 95)? as f32 / 100.0;

        let (w, h) = (bc.width, bc.height);
        self.charge((w * h) as usize, 16_384)?;

        let mut heatmap = Vec::with_capacity(bc.pixels.len());
        let mut violations = 0u64;
        for (i, p) in bc.pixels.iter().enumerate() {
            let lin = [
                srgb_to_linear(unit_from_u8(p[0])),
                srgb_to_linear(unit_from_u8(p[1])),
                srgb_to_linear(unit_from_u8(p[2])),
            ];
            let srgb_lum = linear_to_srgb(luma_linear(lin));
            let metal = metallic
                .as_ref()
                .map(|m| unit_from_u8(m.pixels[i][0]))
                .unwrap_or(0.0);
            let valid = if metal >= 0.5 {
                !check_metal || srgb_lum >= metal_low
            } else {
                !check_albedo || (albedo_dark..=albedo_bright).contains(&srgb_lum)
            };
            if valid {
                heatmap.push(*p);
            } else {
                violations += 1;
                heatmap.push([255, 0, 0, 255]);
            }
        }

        let total = u64::from(w) * u64::from(h);
        let fraction = if total > 0 {
            violations as f64 / total as f64
        } else {
            0.0
        };
        let mean_rgb = mean_linear_rgb_from_rgba8(&bc.pixels);
        let jakob = uplift_rgb_to_jakob_spectral(mean_rgb);
        let emf_energy_conserving = (380..=780)
            .step_by(20)
            .all(|nm| (0.0..=1.0).contains(&eval_jakob_reflectance(jakob, nm as f32)));
        let emf_binding = build_emf_surface_binding("validate_pbr_albedo", mean_rgb, "VIS_ONLY", "HumanPhotopicD65")?;
        let heatmap_h = self.store_rgba(w, h, heatmap)?;
        Ok(record_from_map(BTreeMap::from([
            ("heatmap".into(), heatmap_h),
            ("mode".into(), Value::String(mode.to_string())),
            ("violation_texels".into(), Value::U64(violations)),
            ("total_texels".into(), Value::U64(total)),
            ("violation_fraction".into(), Value::F64(fraction)),
            ("passed".into(), Value::Bool(violations == 0)),
            ("emf_energy_conserving".into(), Value::Bool(emf_energy_conserving)),
            ("emf_binding".into(), emf_binding),
        ])))
    }

    /// #292: `hypermedia.surface.export_packed_texture_set`
    pub(crate) fn export_packed_texture_set(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "channels",
                "preset",
                "template",
                "format",
                "bit_depth",
                "dither",
                "padding",
                "normal_convention",
                "texture_set_name",
                "tiles",
                "epistemic_class",
                "emf_standpoint",
            ],
        )?;
        let channels_rec = record(required(args, "channels")?)?;
        let preset = opt_str(args, "preset", "gltf")?;
        let format = opt_str(args, "format", "png")?;
        let bit_depth = opt_u32(args, "bit_depth", 8, 8, 16)?;
        let normal_conv = opt_str(args, "normal_convention", "opengl")?;
        let set_name = opt_str(args, "texture_set_name", "Material")?;
        let epistemic_class = opt_str(args, "epistemic_class", "VIS_ONLY")?;
        let emf_standpoint = opt_str(args, "emf_standpoint", "HumanPhotopicD65")?;
        let flip_dx = normal_conv.eq_ignore_ascii_case("directx");

        let first_h = channels_rec
            .values()
            .next()
            .ok_or_else(|| "channels must contain at least one PBR channel handle".to_string())?;
        let (w, h) = {
            let img = self.rgba(first_h)?;
            (img.width, img.height)
        };
        self.charge((w * h) as usize * channels_rec.len().max(1), 32_768)?;

        let mut loaded: BTreeMap<String, crate::graphics::Rgba> = BTreeMap::new();
        for (k, hv) in channels_rec {
            let img = self.rgba(hv)?.clone();
            if img.width != w || img.height != h {
                return Err(format!("channels.{k} dimensions must match ({w}x{h})"));
            }
            loaded.insert(k.clone(), img);
        }

        let sample_ch = |name: &str, idx: usize, default: u8| -> u8 {
            loaded
                .get(name)
                .map(|img| img.pixels[idx][0])
                .unwrap_or(default)
        };

        // Build packed map definitions per engine preset
        let mut packed_maps: Vec<(String, Vec<[u8; 4]>, &'static str)> = Vec::new();
        let n = (w * h) as usize;

        if let Some(bc) = loaded.get("base_color") {
            let mut px = bc.pixels.clone();
            if let Some(op) = loaded.get("opacity") {
                for i in 0..n {
                    px[i][3] = op.pixels[i][0];
                }
            }
            packed_maps.push((format!("{set_name}_BaseColor.{format}"), px, "srgb"));
        }

        if let Some(norm) = loaded.get("normal") {
            let mut px = norm.pixels.clone();
            if flip_dx {
                for p in &mut px {
                    p[1] = 255 - p[1];
                }
            }
            packed_maps.push((format!("{set_name}_Normal.{format}"), px, "linear"));
        }

        match preset {
            "gltf" | "unreal" | "godot4" | "orm" => {
                // R=AO, G=Roughness, B=Metallic
                let mut orm = Vec::with_capacity(n);
                for i in 0..n {
                    orm.push([
                        sample_ch("ao", i, 255),
                        sample_ch("roughness", i, 128),
                        sample_ch("metallic", i, 0),
                        255,
                    ]);
                }
                packed_maps.push((format!("{set_name}_ORM.{format}"), orm, "linear"));
            }
            "unity_hdrp" | "unity_urp" => {
                // MaskMap: R=Metallic, G=AO, B=Detail(0), A=Smoothness(1-Roughness)
                let mut mask = Vec::with_capacity(n);
                for i in 0..n {
                    mask.push([
                        sample_ch("metallic", i, 0),
                        sample_ch("ao", i, 255),
                        0,
                        255 - sample_ch("roughness", i, 128),
                    ]);
                }
                packed_maps.push((format!("{set_name}_MaskMap.{format}"), mask, "linear"));
            }
            "openpbr" | "usd_preview_surface" | "blender" => {
                for ch in ["roughness", "metallic", "ao", "height", "emissive"] {
                    if let Some(img) = loaded.get(ch) {
                        let cs = if ch == "emissive" { "srgb" } else { "linear" };
                        packed_maps.push((format!("{set_name}_{ch}.{format}"), img.pixels.clone(), cs));
                    }
                }
            }
            other => {
                return Err(format!(
                    "Unknown export preset '{other}'. Expected gltf, openpbr, usd_preview_surface, unreal, unity_hdrp, unity_urp, blender, godot4, or orm"
                ));
            }
        }

        let mut resources = BTreeMap::new();
        let mut manifest_entries = Vec::new();
        for (file_name, px, color_space) in packed_maps {
            let bytes = if bit_depth == 16 {
                let px16: Vec<[u16; 4]> = px
                    .iter()
                    .map(|p| [u16::from(p[0]) * 257, u16::from(p[1]) * 257, u16::from(p[2]) * 257, u16::from(p[3]) * 257])
                    .collect();
                encode_rgba16_png(w, h, &px16)?
            } else {
                encode_rgba8_png(w, h, &px)?
            };
            let byte_len = bytes.len();
            let h_res = store_encoded_resource(self, file_name.clone(), "png", bytes)?;
            resources.insert(file_name.clone(), h_res);
            manifest_entries.push(Value::Record(BTreeMap::from([
                ("file".into(), Value::String(file_name)),
                ("color_space".into(), Value::String(color_space.to_string())),
                ("bit_depth".into(), Value::U64(u64::from(bit_depth))),
                ("bytes".into(), Value::U64(byte_len as u64)),
            ])));
        }

        let mean_rgb = loaded
            .get("base_color")
            .map(|img| mean_linear_rgb_from_rgba8(&img.pixels))
            .unwrap_or([0.5, 0.5, 0.5]);
        let emf_binding = build_emf_surface_binding(set_name, mean_rgb, epistemic_class, emf_standpoint)?;

        Ok(record_from_map(BTreeMap::from([
            ("preset".into(), Value::String(preset.to_string())),
            ("resources".into(), Value::Record(resources)),
            ("manifest".into(), Value::List(manifest_entries)),
            ("normal_convention".into(), Value::String(normal_conv.to_string())),
            ("emf_binding".into(), emf_binding),
        ])))
    }
}
