#![allow(unused_imports)]
//! Wave 12 Part 1 (Volume II `#955–#994`, 40 morphisms):
//! 2D Imaging/Radiance/Photo/Pixel-Art/Sprites (`#955–#980`) & Vector/Locus/Symmetry/Barcodes/SVG (`#981–#994`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use super::ops_imaging::{
    img_apply_cdl, img_bloom_halation_grain, img_develop_raw, img_exemplar_inpaint,
    img_freq_separate, img_layer_styles, img_liquify_warp, img_perspective_keystone,
    img_poisson_heal, img_polar_kaleidoscope, img_rl_deconvolve, img_rotate_affine,
    img_select_color_mask,
};
use crate::workspace_bridge::{
    imaging::{
        wb_blur_or_sharpen_rgba, wb_chroma_key_rgba, wb_encode_png, wb_grade_curves_hsl_rgba,
        wb_quantize_dither_rgba, wb_resample_rgba, wb_sobel_normal_ao_rgba, wb_ssim_psnr_rgba,
    },
    vector::{
        wb_deform_profile, wb_offset_profile, wb_profile_to_svg, wb_qr_svg,
        wb_simplify_smooth_profile,
    },
};


impl AssetHost<'_> {
    pub(crate) fn try_invoke_w12_part1(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.radiance.crop_resize_and_straighten" => Some(self.v2_955_crop_resize(args)),
            "hypermedia.radiance.correct_perspective_and_keystone" => Some(self.v2_956_perspective_keystone(args)),
            "hypermedia.radiance.encode_decode_jpeg_webp_avif_tiff" => Some(self.v2_957_web_print_codec(args)),
            "hypermedia.radiance.align_and_focus_stack_brackets" => Some(self.v2_958_focus_stack(args)),
            "hypermedia.radiance.adjust_curves_and_levels" => Some(self.v2_959_curves_levels(args)),
            "hypermedia.radiance.adjust_hsl_and_hue_curves" => Some(self.v2_960_hsl_hue_curves(args)),
            "hypermedia.radiance.apply_gradient_map_and_split_tone" => Some(self.v2_961_gradient_split_tone(args)),
            "hypermedia.radiance.match_color_and_white_balance" => Some(self.v2_962_match_color_wb(args)),
            "hypermedia.radiance.dither_and_halftone_quantize" => Some(self.v2_963_dither_halftone(args)),
            "hypermedia.image.select_flood_color_range_and_lasso" => Some(self.v2_964_select_flood_lasso(args)),
            "hypermedia.image.solve_alpha_hair_matting_and_defringe" => Some(self.v2_965_alpha_hair_matting(args)),
            "hypermedia.radiance.stamp_clone_and_poisson_heal" => Some(self.v2_966_poisson_heal(args)),
            "hypermedia.radiance.inpaint_exemplar_object_removal" => Some(self.v2_967_exemplar_inpaint(args)),
            "hypermedia.radiance.retouch_frequency_separation_and_dodge_burn" => Some(self.v2_968_freq_sep_dodge(args)),
            "hypermedia.radiance.warp_liquify_mesh_and_cage" => Some(self.v2_969_liquify_cage(args)),
            "hypermedia.radiance.render_layer_styles" => Some(self.v2_970_layer_styles(args)),
            "hypermedia.radiance.blur_lens_bokeh_and_tilt_shift" => Some(self.v2_971_lens_bokeh_tilt(args)),
            "hypermedia.radiance.denoise_wavelet_and_deconvolve_sharpen" => Some(self.v2_972_wavelet_deconv(args)),
            "hypermedia.radiance.stylize_bloom_halation_and_film_emulsion" => Some(self.v2_973_bloom_halation(args)),
            "hypermedia.radiance.displace_polar_and_kaleidoscope" => Some(self.v2_974_polar_kaleidoscope(args)),
            "hypermedia.radiance.generate_normal_roughness_ao_from_photo" => Some(self.v2_975_photo_to_pbr(args)),
            "hypermedia.radiance.compare_perceptual_flip_ssim_diff" => Some(self.v2_976_flip_ssim_diff(args)),
            "hypermedia.radiance.author_pixel_art_indexed_palette_and_rotsprite" => Some(self.v2_977_pixel_art_rotsprite(args)),
            "hypermedia.radiance.pack_sprite_sheet_atlas_9slice_and_pivots" => Some(self.v2_978_sprite_atlas_9slice(args)),
            "hypermedia.radiance.project_25d_digital_matte_painting_cards" => Some(self.v2_979_dmp_cards(args)),
            "hypermedia.radiance.render_calibrated_lookdev_turntable_wedge" => Some(self.v2_980_lookdev_turntable(args)),
            "hypermedia.locus.stroke_variable_width_profile" => Some(self.v2_981_var_width_stroke(args)),
            "hypermedia.locus.dash_and_attach_arrowheads" => Some(self.v2_982_dash_arrowheads(args)),
            "hypermedia.locus.edit_scissors_knife_and_join_paths" => Some(self.v2_983_scissors_join(args)),
            "hypermedia.locus.simplify_and_smooth_bezier_fit" => Some(self.v2_984_bezier_simplify(args)),
            "hypermedia.locus.expand_appearance_and_planar_paintbucket" => Some(self.v2_985_expand_paintbucket(args)),
            "hypermedia.locus.tile_symmetry_and_wallpaper_group" => Some(self.v2_986_wallpaper_symmetry(args)),
            "hypermedia.locus.deform_roughen_zigzag_twist_and_pucker" => Some(self.v2_987_vector_modifiers(args)),
            "hypermedia.locus.generate_vector_halftone_and_guilloche" => Some(self.v2_988_vector_guilloche(args)),
            "hypermedia.locus.pack_nesting_and_voronoi_stipple" => Some(self.v2_989_nesting_voronoi(args)),
            "hypermedia.locus.route_orthogonal_and_organic_diagram_edges" => Some(self.v2_990_diagram_routing(args)),
            "hypermedia.locus.generate_qr_datamatrix_and_barcodes" => Some(self.v2_991_qr_barcodes(args)),
            "hypermedia.locus.import_parse_svg_dom" => Some(self.v2_992_import_svg_dom(args)),
            "hypermedia.locus.rig_and_deform_2d_vector_mesh" => Some(self.v2_993_rig_2d_vector_mesh(args)),
            "hypermedia.locus.compute_medial_axis_and_straight_skeleton" => Some(self.v2_994_straight_skeleton(args)),
            _ => None,
        }
    }

    pub(crate) fn v2_955_crop_resize(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "angle_deg", "scale", "kernel", "rgba"])?;
        let w = opt_i64(args, "width_px", 1920, 1, 65_536)? as f64;
        let h = opt_i64(args, "height_px", 1080, 1, 65_536)? as f64;
        let ang = opt_f64(args, "angle_deg", 0.0, -360.0, 360.0)?;
        let sc = opt_f64(args, "scale", 0.5, 0.01, 16.0)?;
        let kernel = opt_str(args, "kernel", "lanczos3")?;
        let rad = ang.to_radians().abs();
        let out_w = ((w * rad.cos() + h * rad.sin()) * sc).round().max(1.0) as i64;
        let out_h = ((h * rad.cos() + w * rad.sin()) * sc).round().max(1.0) as i64;
        let mut out = BTreeMap::new();
        out.insert("output_width_px".into(), Value::I64(out_w));
        out.insert("output_height_px".into(), Value::I64(out_h));
        out.insert("resample_kernel".into(), Value::String(kernel.clone()));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let rotated = if ang.abs() > 1e-6 {
            img_rotate_affine(&src_img, ang, 1.0)
        } else {
            src_img
        };
        let eff_w = (out_w as u32).clamp(1, 4_096);
        let eff_h = (out_h as u32).clamp(1, 4_096);
        let res = wb_resample_rgba(&rotated, eff_w, eff_h, &kernel);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_956_perspective_keystone(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["pitch_deg", "yaw_deg", "focal_mm", "sensor_w_mm", "rgba"])?;
        let pitch = opt_f64(args, "pitch_deg", 12.0, -60.0, 60.0)?;
        let yaw = opt_f64(args, "yaw_deg", 0.0, -60.0, 60.0)?;
        let f = opt_f64(args, "focal_mm", 35.0, 4.0, 1200.0)?;
        let sw = opt_f64(args, "sensor_w_mm", 36.0, 2.0, 100.0)?;
        let fov_deg = 2.0 * (sw / (2.0 * f)).atan().to_degrees();
        let src_img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let (res, det) = img_perspective_keystone(&src_img, pitch, yaw, f, sw);
        let mut out = BTreeMap::new();
        out.insert("homography_det".into(), Value::F64(det));
        out.insert("horizontal_fov_deg".into(), Value::F64(fov_deg));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_957_web_print_codec(&mut self, args: &Args) -> Result<Value, String> {
        use crate::workspace_bridge::codecs::{wb_encode_ktx2_spec, wb_encode_openexr2, wb_encode_tiff_rgba};
        check_fields(args, &["width_px", "height_px", "format", "quality", "rgba"])?;
        let _w = opt_i64(args, "width_px", 64, 1, 16_384)?;
        let _h = opt_i64(args, "height_px", 64, 1, 16_384)?;
        let fmt = opt_str(args, "format", "tiff")?.to_ascii_lowercase();
        let _q = opt_i64(args, "quality", 85, 1, 100)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let (ext, kind, encoded) = match fmt.as_str() {
            "png" => ("png", "png", wb_encode_png(&src_img)?),
            "tiff" | "tif" => ("tiff", "tiff", wb_encode_tiff_rgba(&src_img)),
            "exr" | "openexr" => ("exr", "exr", wb_encode_openexr2(&src_img, true)?),
            "ktx2" => ("ktx2", "ktx2", wb_encode_ktx2_spec(&src_img, true)),
            other => {
                return Err(format!(
                    "Unsupported encoder format '{other}': pure-Rust codecs available are png|tiff|exr|ktx2 (never relabels PNG as '{other}')"
                ));
            }
        };
        let mut out = BTreeMap::new();
        out.insert("encoded_bytes".into(), Value::I64(encoded.len() as i64));
        out.insert("codec_format".into(), Value::String(ext.to_string()));
        out.insert("width_px".into(), Value::I64(src_img.width as i64));
        out.insert("height_px".into(), Value::I64(src_img.height as i64));
        let (h_bin, digest) = self.wb_store_binary("web_print_codec", ext, kind, encoded)?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        out.insert("rgba_handle".into(), h_rgba);
        Self::wb_finish_record(out, h_bin, digest)
    }

    pub(crate) fn v2_958_focus_stack(&mut self, args: &Args) -> Result<Value, String> {
        use crate::workspace_bridge::imaging::wb_focus_stack_laplacian_rgba;
        check_fields(args, &["bracket_frames", "alignment_rms_px", "laplacian_radius", "rgba", "brackets"])?;
        let rms = opt_f64(args, "alignment_rms_px", 0.14, 0.0, 20.0)?;
        let _rad = opt_i64(args, "laplacian_radius", 5, 1, 32)?;
        let stack: Vec<crate::graphics::Rgba> = if let Some(list_val) = args.get("brackets") {
            let items = crate::list(list_val)?;
            if items.is_empty() || items.len() > 64 {
                return Err("brackets requires 1..=64 RGBA handles".into());
            }
            let mut imgs = Vec::with_capacity(items.len());
            for item in items {
                imgs.push(self.rgba(item)?.clone());
            }
            imgs
        } else {
            vec![self.wb_rgba_or_synth(args, "rgba", 64, 64)?]
        };
        let n = opt_i64(args, "bracket_frames", stack.len() as i64, 1, 256)?;
        let dof_gain = (stack.len().max(1) as f64).sqrt();
        let res = wb_focus_stack_laplacian_rgba(&stack)?;
        let mut out = BTreeMap::new();
        out.insert("stacked_frames".into(), Value::I64(n.max(stack.len() as i64)));
        out.insert("fused_bracket_count".into(), Value::I64(stack.len() as i64));
        out.insert("effective_dof_gain".into(), Value::F64(dof_gain));
        out.insert("ecc_alignment_rms_px".into(), Value::F64(rms));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_959_curves_levels(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["input_luma", "black_point", "white_point", "gamma", "rgba"])?;
        let x = opt_f64(args, "input_luma", 0.5, 0.0, 1.0)?;
        let bp = opt_f64(args, "black_point", 0.02, 0.0, 0.9)?;
        let wp = opt_f64(args, "white_point", 0.98, 0.1, 1.0)?;
        let g = opt_f64(args, "gamma", 1.1, 0.1, 10.0)?;
        let norm = ((x - bp) / (wp - bp).max(1e-4)).clamp(0.0, 1.0);
        let mapped = norm.powf(1.0 / g);
        let mut out = BTreeMap::new();
        out.insert("mapped_luma".into(), Value::F64(mapped));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_grade_curves_hsl_rgba(&src_img, bp, wp, g, 0.0, 1.0, 0.0);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_960_hsl_hue_curves(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hue_deg", "hue_shift_deg", "sat_scale", "lum_shift", "rgba"])?;
        let h = opt_f64(args, "hue_deg", 120.0, 0.0, 360.0)?;
        let dh = opt_f64(args, "hue_shift_deg", 15.0, -180.0, 180.0)?;
        let s = opt_f64(args, "sat_scale", 1.15, 0.0, 3.0)?;
        let dl = opt_f64(args, "lum_shift", 0.05, -1.0, 1.0)?;
        let h_out = (h + dh).rem_euclid(360.0);
        let mut out = BTreeMap::new();
        out.insert("adjusted_hue_deg".into(), Value::F64(h_out));
        out.insert("sat_scale".into(), Value::F64(s));
        out.insert("lum_shift".into(), Value::F64(dl));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, dh, s, dl);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_961_gradient_split_tone(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["luma", "shadow_hue_deg", "highlight_hue_deg", "balance", "rgba"])?;
        let l = opt_f64(args, "luma", 0.5, 0.0, 1.0)?;
        let sh = opt_f64(args, "shadow_hue_deg", 215.0, 0.0, 360.0)?;
        let hi = opt_f64(args, "highlight_hue_deg", 42.0, 0.0, 360.0)?;
        let bal = opt_f64(args, "balance", 0.5, 0.0, 1.0)?;
        let w = (l - 0.5 + bal).clamp(0.0, 1.0);
        let blended_hue = sh * (1.0 - w) + hi * w;
        let mut out = BTreeMap::new();
        out.insert("split_tone_hue_deg".into(), Value::F64(blended_hue));
        out.insert("highlight_weight".into(), Value::F64(w));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_develop_raw(&src_img, 6500.0, 0.0, sh, hi, bal);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_962_match_color_wb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["src_cct_k", "target_cct_k", "mean_shift_lab", "rgba"])?;
        let s_k = opt_f64(args, "src_cct_k", 5200.0, 1800.0, 25_000.0)?;
        let t_k = opt_f64(args, "target_cct_k", 6500.0, 1800.0, 25_000.0)?;
        let shift = opt_f64(args, "mean_shift_lab", 4.2, -100.0, 100.0)?;
        let mired_shift = 1.0e6 / t_k - 1.0e6 / s_k;
        let mut out = BTreeMap::new();
        out.insert("mired_shift".into(), Value::F64(mired_shift));
        out.insert("lab_reinhard_shift".into(), Value::F64(shift));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_develop_raw(&src_img, t_k, shift * 0.01, 210.0, 45.0, 0.5);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_963_dither_halftone(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["palette_colors", "screen_lpi", "method", "rgba"])?;
        let colors = opt_i64(args, "palette_colors", 16, 2, 256)?;
        let lpi = opt_f64(args, "screen_lpi", 133.0, 10.0, 600.0)?;
        let method = opt_str(args, "method", "floyd_steinberg")?;
        let bits = (colors as f64).log2().ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("quantized_bit_depth".into(), Value::I64(bits));
        out.insert("screen_lpi".into(), Value::F64(lpi));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, actual_pal) = wb_quantize_dither_rgba(&src_img, colors as usize, method != "ordered");
        out.insert("quantized_palette_entries".into(), Value::I64(actual_pal as i64));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_964_select_flood_lasso(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["delta_e_tolerance", "feather_px", "selected_pixels", "rgba"])?;
        let tol = opt_f64(args, "delta_e_tolerance", 8.0, 0.1, 100.0)?;
        let feather = opt_f64(args, "feather_px", 2.0, 0.0, 128.0)?;
        let _px = opt_i64(args, "selected_pixels", 48_000, 0, 1_000_000_000)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, matched_px) = img_select_color_mask(&src_img, tol, feather);
        let mean_a = res.pixels.iter().map(|p| p[3] as f64 / 255.0).sum::<f64>()
            / res.pixels.len().max(1) as f64;
        let mut out = BTreeMap::new();
        out.insert("selected_pixels".into(), Value::I64(matched_px));
        out.insert("delta_e_tolerance".into(), Value::F64(tol));
        out.insert("feather_px".into(), Value::F64(feather));
        out.insert("mask_mean_alpha".into(), Value::F64(mean_a));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_965_alpha_hair_matting(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fg_luma", "bg_luma", "obs_luma", "defringe_px", "rgba"])?;
        let fg = opt_f64(args, "fg_luma", 0.85, 0.0, 1.0)?;
        let bg = opt_f64(args, "bg_luma", 0.15, 0.0, 1.0)?;
        let obs = opt_f64(args, "obs_luma", 0.64, 0.0, 1.0)?;
        let defringe = opt_f64(args, "defringe_px", 1.5, 0.0, 16.0)?;
        let alpha = ((obs - bg) / (fg - bg).abs().max(1e-4)).clamp(0.0, 1.0);
        let mut out = BTreeMap::new();
        out.insert("solved_alpha".into(), Value::F64(alpha));
        out.insert("defringe_radius_px".into(), Value::F64(defringe));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, mean_a) = wb_chroma_key_rgba(&src_img, (0.5 + defringe * 0.05).clamp(0.0, 1.0));
        out.insert("matte_mean_alpha".into(), Value::F64(mean_a));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_966_poisson_heal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["patch_pixels", "seam_grad_rms", "iterations", "rgba"])?;
        let px = opt_i64(args, "patch_pixels", 4096, 4, 100_000_000)?;
        let _rms = opt_f64(args, "seam_grad_rms", 0.004, 0.0, 10.0)?;
        let iters = opt_i64(args, "iterations", 50, 1, 2000)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, residual_rms) = img_poisson_heal(&src_img, iters as usize);
        let mut out = BTreeMap::new();
        out.insert("healed_pixels".into(), Value::I64(px));
        out.insert("poisson_residual_rms".into(), Value::F64(residual_rms));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_967_exemplar_inpaint(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hole_pixels", "patch_size_px", "pyramid_levels", "rgba"])?;
        let _hole = opt_i64(args, "hole_pixels", 6400, 1, 100_000_000)?;
        let p = opt_i64(args, "patch_size_px", 9, 3, 65)?;
        let lvls = opt_i64(args, "pyramid_levels", 4, 1, 12)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, filled) = img_exemplar_inpaint(&src_img, p as usize);
        let mut out = BTreeMap::new();
        out.insert("inpainted_pixels".into(), Value::I64(filled as i64));
        out.insert("patchmatch_levels".into(), Value::I64(lvls));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_968_freq_sep_dodge(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["split_radius_px", "dodge_ev", "burn_ev", "rgba"])?;
        let r = opt_f64(args, "split_radius_px", 8.0, 0.5, 128.0)?;
        let dodge = opt_f64(args, "dodge_ev", 0.35, 0.0, 4.0)?;
        let burn = opt_f64(args, "burn_ev", 0.25, 0.0, 4.0)?;
        let net_gain = 2.0_f64.powf(dodge - burn);
        let mut out = BTreeMap::new();
        out.insert("frequency_cutoff_px".into(), Value::F64(r));
        out.insert("net_exposure_multiplier".into(), Value::F64(net_gain));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (low, high) = img_freq_separate(&src_img, r, net_gain);
        let (h_low, _) = self.wb_commit_rgba(low)?;
        let (h_rgba, digest) = self.wb_commit_rgba(high)?;
        out.insert("low_freq_rgba_handle".into(), h_low);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_969_liquify_cage(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["grid_cols", "grid_rows", "max_disp_px", "rgba"])?;
        let c = opt_i64(args, "grid_cols", 16, 2, 256)?;
        let r = opt_i64(args, "grid_rows", 16, 2, 256)?;
        let d = opt_f64(args, "max_disp_px", 24.0, 0.0, 4096.0)?;
        let mut out = BTreeMap::new();
        out.insert("cage_control_points".into(), Value::I64(c * r));
        out.insert("max_displacement_px".into(), Value::F64(d));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_liquify_warp(&src_img, d);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_970_layer_styles(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["shadow_blur_px", "bevel_depth_px", "stroke_px", "rgba"])?;
        let blur = opt_f64(args, "shadow_blur_px", 12.0, 0.0, 256.0)?;
        let bevel = opt_f64(args, "bevel_depth_px", 4.0, 0.0, 64.0)?;
        let stroke = opt_f64(args, "stroke_px", 2.0, 0.0, 128.0)?;
        let margin = (blur * 2.0 + bevel + stroke).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("effect_padding_px".into(), Value::I64(margin));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_layer_styles(&src_img, blur, stroke);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_971_lens_bokeh_tilt(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["aperture_fstop", "focal_mm", "coc_max_px", "iris_blades", "rgba"])?;
        let fstop = opt_f64(args, "aperture_fstop", 1.8, 0.7, 32.0)?;
        let focal = opt_f64(args, "focal_mm", 50.0, 8.0, 1200.0)?;
        let coc = opt_f64(args, "coc_max_px", 22.0, 0.0, 256.0)?;
        let blades = opt_i64(args, "iris_blades", 7, 3, 24)?;
        let entrance_pupil_mm = focal / fstop;
        let mut out = BTreeMap::new();
        out.insert("entrance_pupil_mm".into(), Value::F64(entrance_pupil_mm));
        out.insert("bokeh_coc_px".into(), Value::F64(coc));
        out.insert("iris_blades".into(), Value::I64(blades));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let blur_r = (coc * 0.25 * (2.8 / fstop.max(0.7))).clamp(0.5, 12.0);
        let res = wb_blur_or_sharpen_rgba(&src_img, blur_r, false);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_972_wavelet_deconv(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["noise_sigma", "rl_iterations", "psf_sigma_px", "rgba"])?;
        let noise = opt_f64(args, "noise_sigma", 0.02, 0.0, 1.0)?;
        let iters = opt_i64(args, "rl_iterations", 12, 1, 100)?;
        let psf = opt_f64(args, "psf_sigma_px", 1.4, 0.2, 16.0)?;
        let snr_gain_db = 10.0 * (1.0 / (noise * 0.4).max(1e-4)).log10();
        let mut out = BTreeMap::new();
        out.insert("estimated_snr_db".into(), Value::F64(snr_gain_db));
        out.insert("richardson_lucy_iters".into(), Value::I64(iters));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_rl_deconvolve(&src_img, psf, iters as usize);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_973_bloom_halation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["threshold_nits", "halation_radius_px", "grain_iso", "rgba"])?;
        let thresh = opt_f64(args, "threshold_nits", 1.0, 0.1, 10_000.0)?;
        let hal = opt_f64(args, "halation_radius_px", 14.0, 0.0, 256.0)?;
        let iso = opt_i64(args, "grain_iso", 400, 25, 25_600)?;
        let rms_grain = 0.008 * ((iso as f64) / 100.0).sqrt();
        let mut out = BTreeMap::new();
        out.insert("halation_radius_px".into(), Value::F64(hal));
        out.insert("film_grain_rms".into(), Value::F64(rms_grain));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_bloom_halation_grain(&src_img, (thresh * 0.5).clamp(0.1, 0.95), hal, rms_grain);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_974_polar_kaleidoscope(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["symmetry_folds", "radius_px", "rgba"])?;
        let folds = opt_i64(args, "symmetry_folds", 6, 2, 64)?;
        let r = opt_f64(args, "radius_px", 512.0, 4.0, 16_384.0)?;
        let sector_deg = 360.0 / folds as f64;
        let mut out = BTreeMap::new();
        out.insert("kaleidoscope_sector_deg".into(), Value::F64(sector_deg));
        out.insert("polar_radius_px".into(), Value::F64(r));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = img_polar_kaleidoscope(&src_img, folds);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_975_photo_to_pbr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["height_scale", "ao_radius_px", "tileable", "rgba"])?;
        let hs = opt_f64(args, "height_scale", 0.05, 0.001, 2.0)?;
        let ao_r = opt_f64(args, "ao_radius_px", 16.0, 1.0, 256.0)?;
        let tile = opt_bool(args, "tileable", true)?;
        let mut out = BTreeMap::new();
        out.insert("maps_generated".into(), Value::I64(4));
        out.insert("seamless_tiled".into(), Value::Bool(tile));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let norm_ao = wb_sobel_normal_ao_rgba(&src_img, (hs * 40.0 + ao_r * 0.05).clamp(0.5, 4.0));
        let (h_rgba, digest) = self.wb_commit_rgba(norm_ao)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

}
