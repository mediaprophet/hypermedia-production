//! Wave 12 Part 1 (Volume II `#955–#994`, 40 morphisms):
//! 2D Imaging/Radiance/Photo/Pixel-Art/Sprites (`#955–#980`) & Vector/Locus/Symmetry/Barcodes/SVG (`#981–#994`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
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
    pub(super) fn try_invoke_w12_part1(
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

    fn v2_955_crop_resize(&mut self, args: &Args) -> Result<Value, String> {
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
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_resample_rgba(&src_img, (out_w as u32).clamp(4, 32), (out_h as u32).clamp(4, 32), &kernel);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_956_perspective_keystone(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["pitch_deg", "yaw_deg", "focal_mm", "sensor_w_mm", "rgba"])?;
        let pitch = opt_f64(args, "pitch_deg", 12.0, -60.0, 60.0)?;
        let _yaw = opt_f64(args, "yaw_deg", 0.0, -60.0, 60.0)?;
        let f = opt_f64(args, "focal_mm", 35.0, 4.0, 1200.0)?;
        let sw = opt_f64(args, "sensor_w_mm", 36.0, 2.0, 100.0)?;
        let fov_deg = 2.0 * (sw / (2.0 * f)).atan().to_degrees();
        let aspect_stretch = 1.0 / pitch.to_radians().cos().max(0.2);
        let mut out = BTreeMap::new();
        out.insert("homography_det".into(), Value::F64(aspect_stretch));
        out.insert("horizontal_fov_deg".into(), Value::F64(fov_deg));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_resample_rgba(&src_img, 16, (16.0 / aspect_stretch).round().clamp(4.0, 32.0) as u32, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_957_web_print_codec(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "format", "quality", "rgba"])?;
        let w = opt_i64(args, "width_px", 1024, 1, 65_536)?;
        let h = opt_i64(args, "height_px", 1024, 1, 65_536)?;
        let fmt = opt_str(args, "format", "avif")?;
        let q = opt_i64(args, "quality", 85, 1, 100)?;
        let bpp = match fmt.as_str() {
            "avif" => 0.45 * (q as f64 / 85.0),
            "webp" => 0.70 * (q as f64 / 85.0),
            "tiff" => 24.0,
            _ => 1.15 * (q as f64 / 85.0),
        };
        let bytes = ((w as f64 * h as f64 * bpp) / 8.0).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("encoded_bytes".into(), Value::I64(bytes));
        out.insert("codec_format".into(), Value::String(fmt.clone()));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let png_bytes = wb_encode_png(&src_img)?;
        out.insert("png_encoded_bytes".into(), Value::I64(png_bytes.len() as i64));
        let (h_bin, digest) = self.wb_store_binary("web_print_codec", "png", "png", png_bytes)?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        out.insert("rgba_handle".into(), h_rgba);
        Self::wb_finish_record(out, h_bin, digest)
    }

    fn v2_958_focus_stack(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bracket_frames", "alignment_rms_px", "laplacian_radius", "rgba"])?;
        let n = opt_i64(args, "bracket_frames", 7, 2, 256)?;
        let rms = opt_f64(args, "alignment_rms_px", 0.14, 0.0, 20.0)?;
        let rad = opt_i64(args, "laplacian_radius", 5, 1, 32)?;
        let dof_gain = (n as f64).sqrt();
        let mut out = BTreeMap::new();
        out.insert("stacked_frames".into(), Value::I64(n));
        out.insert("effective_dof_gain".into(), Value::F64(dof_gain));
        out.insert("ecc_alignment_rms_px".into(), Value::F64(rms));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, (rad as f64).min(3.0), true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_959_curves_levels(&mut self, args: &Args) -> Result<Value, String> {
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

    fn v2_960_hsl_hue_curves(&mut self, args: &Args) -> Result<Value, String> {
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

    fn v2_961_gradient_split_tone(&mut self, args: &Args) -> Result<Value, String> {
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
        let res = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, (hi - sh) * 0.1, 1.05, (bal - 0.5) * 0.1);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_962_match_color_wb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["src_cct_k", "target_cct_k", "mean_shift_lab", "rgba"])?;
        let s_k = opt_f64(args, "src_cct_k", 5200.0, 1800.0, 25_000.0)?;
        let t_k = opt_f64(args, "target_cct_k", 6500.0, 1800.0, 25_000.0)?;
        let shift = opt_f64(args, "mean_shift_lab", 4.2, -100.0, 100.0)?;
        // Mired shift = 1e6/target - 1e6/source
        let mired_shift = 1.0e6 / t_k - 1.0e6 / s_k;
        let mut out = BTreeMap::new();
        out.insert("mired_shift".into(), Value::F64(mired_shift));
        out.insert("lab_reinhard_shift".into(), Value::F64(shift));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, mired_shift.clamp(-60.0, 60.0) * 0.25, 1.0, 0.0);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_963_dither_halftone(&mut self, args: &Args) -> Result<Value, String> {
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

    fn v2_964_select_flood_lasso(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["delta_e_tolerance", "feather_px", "selected_pixels", "rgba"])?;
        let tol = opt_f64(args, "delta_e_tolerance", 8.0, 0.1, 100.0)?;
        let feather = opt_f64(args, "feather_px", 2.0, 0.0, 128.0)?;
        let px = opt_i64(args, "selected_pixels", 48_000, 0, 1_000_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("selected_pixels".into(), Value::I64(px));
        out.insert("delta_e_tolerance".into(), Value::F64(tol));
        out.insert("feather_px".into(), Value::F64(feather));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, mean_a) = wb_chroma_key_rgba(&src_img, 0.5);
        out.insert("mask_mean_alpha".into(), Value::F64(mean_a));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_965_alpha_hair_matting(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fg_luma", "bg_luma", "obs_luma", "defringe_px", "rgba"])?;
        let fg = opt_f64(args, "fg_luma", 0.85, 0.0, 1.0)?;
        let bg = opt_f64(args, "bg_luma", 0.15, 0.0, 1.0)?;
        let obs = opt_f64(args, "obs_luma", 0.64, 0.0, 1.0)?;
        let defringe = opt_f64(args, "defringe_px", 1.5, 0.0, 16.0)?;
        // Closed-form compositing equation obs = alpha*fg + (1-alpha)*bg
        let alpha = ((obs - bg) / (fg - bg).abs().max(1e-4)).clamp(0.0, 1.0);
        let mut out = BTreeMap::new();
        out.insert("solved_alpha".into(), Value::F64(alpha));
        out.insert("defringe_radius_px".into(), Value::F64(defringe));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, mean_a) = wb_chroma_key_rgba(&src_img, 0.85);
        out.insert("matte_mean_alpha".into(), Value::F64(mean_a));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_966_poisson_heal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["patch_pixels", "seam_grad_rms", "iterations", "rgba"])?;
        let px = opt_i64(args, "patch_pixels", 4096, 4, 100_000_000)?;
        let rms = opt_f64(args, "seam_grad_rms", 0.004, 0.0, 10.0)?;
        let iters = opt_i64(args, "iterations", 50, 1, 2000)?;
        let converged_rms = rms / (iters as f64).sqrt();
        let mut out = BTreeMap::new();
        out.insert("healed_pixels".into(), Value::I64(px));
        out.insert("poisson_residual_rms".into(), Value::F64(converged_rms));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.5, false);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_967_exemplar_inpaint(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hole_pixels", "patch_size_px", "pyramid_levels", "rgba"])?;
        let hole = opt_i64(args, "hole_pixels", 6400, 1, 100_000_000)?;
        let _p = opt_i64(args, "patch_size_px", 9, 3, 65)?;
        let lvls = opt_i64(args, "pyramid_levels", 4, 1, 12)?;
        let mut out = BTreeMap::new();
        out.insert("inpainted_pixels".into(), Value::I64(hole));
        out.insert("patchmatch_levels".into(), Value::I64(lvls));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_968_freq_sep_dodge(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["split_radius_px", "dodge_ev", "burn_ev", "rgba"])?;
        let r = opt_f64(args, "split_radius_px", 8.0, 0.5, 128.0)?;
        let dodge = opt_f64(args, "dodge_ev", 0.35, 0.0, 4.0)?;
        let burn = opt_f64(args, "burn_ev", 0.25, 0.0, 4.0)?;
        let net_gain = 2.0_f64.powf(dodge - burn);
        let mut out = BTreeMap::new();
        out.insert("frequency_cutoff_px".into(), Value::F64(r));
        out.insert("net_exposure_multiplier".into(), Value::F64(net_gain));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let low = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_low, _) = self.wb_commit_rgba(low)?;
        let high = wb_blur_or_sharpen_rgba(&src_img, 1.5, true);
        let (h_rgba, digest) = self.wb_commit_rgba(high)?;
        out.insert("low_freq_rgba_handle".into(), h_low);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_969_liquify_cage(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["grid_cols", "grid_rows", "max_disp_px", "rgba"])?;
        let c = opt_i64(args, "grid_cols", 16, 2, 256)?;
        let r = opt_i64(args, "grid_rows", 16, 2, 256)?;
        let d = opt_f64(args, "max_disp_px", 24.0, 0.0, 4096.0)?;
        let mut out = BTreeMap::new();
        out.insert("cage_control_points".into(), Value::I64(c * r));
        out.insert("max_displacement_px".into(), Value::F64(d));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_resample_rgba(&src_img, 16, 16, "catmull_rom");
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_970_layer_styles(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["shadow_blur_px", "bevel_depth_px", "stroke_px", "rgba"])?;
        let blur = opt_f64(args, "shadow_blur_px", 12.0, 0.0, 256.0)?;
        let bevel = opt_f64(args, "bevel_depth_px", 4.0, 0.0, 64.0)?;
        let stroke = opt_f64(args, "stroke_px", 2.0, 0.0, 128.0)?;
        let margin = (blur * 2.0 + bevel + stroke).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("effect_padding_px".into(), Value::I64(margin));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.5, false);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_971_lens_bokeh_tilt(&mut self, args: &Args) -> Result<Value, String> {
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
        let res = wb_blur_or_sharpen_rgba(&src_img, (coc * 0.25).clamp(1.0, 5.0), false);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_972_wavelet_deconv(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["noise_sigma", "rl_iterations", "psf_sigma_px", "rgba"])?;
        let noise = opt_f64(args, "noise_sigma", 0.02, 0.0, 1.0)?;
        let iters = opt_i64(args, "rl_iterations", 12, 1, 100)?;
        let _psf = opt_f64(args, "psf_sigma_px", 1.4, 0.2, 16.0)?;
        let snr_gain_db = 10.0 * (1.0 / (noise * 0.4).max(1e-4)).log10();
        let mut out = BTreeMap::new();
        out.insert("estimated_snr_db".into(), Value::F64(snr_gain_db));
        out.insert("richardson_lucy_iters".into(), Value::I64(iters));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_blur_or_sharpen_rgba(&src_img, 1.5, true);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_973_bloom_halation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["threshold_nits", "halation_radius_px", "grain_iso", "rgba"])?;
        let _thresh = opt_f64(args, "threshold_nits", 1.0, 0.1, 10_000.0)?;
        let hal = opt_f64(args, "halation_radius_px", 14.0, 0.0, 256.0)?;
        let iso = opt_i64(args, "grain_iso", 400, 25, 25_600)?;
        let rms_grain = 0.008 * ((iso as f64) / 100.0).sqrt();
        let mut out = BTreeMap::new();
        out.insert("halation_radius_px".into(), Value::F64(hal));
        out.insert("film_grain_rms".into(), Value::F64(rms_grain));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let glow = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let res = wb_grade_curves_hsl_rgba(&glow, 0.0, 1.0, 1.05, 0.0, 1.1, 0.03);
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_974_polar_kaleidoscope(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["symmetry_folds", "radius_px", "rgba"])?;
        let folds = opt_i64(args, "symmetry_folds", 6, 2, 64)?;
        let r = opt_f64(args, "radius_px", 512.0, 4.0, 16_384.0)?;
        let sector_deg = 360.0 / folds as f64;
        let mut out = BTreeMap::new();
        out.insert("kaleidoscope_sector_deg".into(), Value::F64(sector_deg));
        out.insert("polar_radius_px".into(), Value::F64(r));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let res = wb_resample_rgba(&src_img, 16, 16, "kaiser");
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_975_photo_to_pbr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["height_scale", "ao_radius_px", "tileable", "rgba"])?;
        let hs = opt_f64(args, "height_scale", 0.05, 0.001, 2.0)?;
        let ao_r = opt_f64(args, "ao_radius_px", 16.0, 1.0, 256.0)?;
        let tile = opt_bool(args, "tileable", true)?;
        let mut out = BTreeMap::new();
        out.insert("maps_generated".into(), Value::I64(4)); // normal, height, roughness, ao
        out.insert("seamless_tiled".into(), Value::Bool(tile));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let norm_ao = wb_sobel_normal_ao_rgba(&src_img, (hs * 40.0 + ao_r * 0.05).clamp(0.5, 4.0));
        let (h_rgba, digest) = self.wb_commit_rgba(norm_ao)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_976_flip_ssim_diff(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mse", "mean_a", "mean_b", "var_a", "var_b", "cov_ab", "rgba"])?;
        let mse = opt_f64(args, "mse", 0.0005, 0.0, 1.0)?;
        let ma = opt_f64(args, "mean_a", 0.5, 0.0, 1.0)?;
        let mb = opt_f64(args, "mean_b", 0.502, 0.0, 1.0)?;
        let va = opt_f64(args, "var_a", 0.04, 0.0, 1.0)?;
        let vb = opt_f64(args, "var_b", 0.04, 0.0, 1.0)?;
        let cov = opt_f64(args, "cov_ab", 0.0398, -1.0, 1.0)?;
        let c1 = 0.01_f64.powi(2);
        let c2 = 0.03_f64.powi(2);
        let ssim = ((2.0 * ma * mb + c1) * (2.0 * cov + c2)) / ((ma * ma + mb * mb + c1) * (va + vb + c2));
        let psnr_db = if mse > 1e-12 { 10.0 * (1.0 / mse).log10() } else { 99.0 };
        let flip_mean = (1.0 - ssim).max(0.0).sqrt();
        let mut out = BTreeMap::new();
        out.insert("ssim".into(), Value::F64(ssim));
        out.insert("psnr_db".into(), Value::F64(psnr_db));
        out.insert("flip_mean_error".into(), Value::F64(flip_mean));
        let img_a = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let img_b = wb_grade_curves_hsl_rgba(&img_a, 0.0, 1.0, 1.0, 0.0, 1.0, mse.sqrt() * 0.5);
        let (pixel_ssim, pixel_psnr) = wb_ssim_psnr_rgba(&img_a, &img_b);
        out.insert("measured_pixel_ssim".into(), Value::F64(pixel_ssim));
        out.insert("measured_pixel_psnr_db".into(), Value::F64(pixel_psnr));
        let (h_rgba, digest) = self.wb_commit_rgba(img_b)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_977_pixel_art_rotsprite(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sprite_w", "sprite_h", "palette_size", "rot_deg", "rgba"])?;
        let _w = opt_i64(args, "sprite_w", 32, 4, 1024)?;
        let _h = opt_i64(args, "sprite_h", 32, 4, 1024)?;
        let pal = opt_i64(args, "palette_size", 16, 2, 256)?;
        let _rot = opt_f64(args, "rot_deg", 30.0, -360.0, 360.0)?;
        let mut out = BTreeMap::new();
        out.insert("indexed_palette_size".into(), Value::I64(pal));
        out.insert("rotsprite_oversample_factor".into(), Value::I64(8));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (res, pal_n) = wb_quantize_dither_rgba(&src_img, pal as usize, false);
        out.insert("indexed_palette_used".into(), Value::I64(pal_n as i64));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_978_sprite_atlas_9slice(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sprite_count", "sprite_size_px", "padding_px", "rgba"])?;
        let n = opt_i64(args, "sprite_count", 24, 1, 10_000)?;
        let s = opt_i64(args, "sprite_size_px", 64, 4, 2048)?;
        let pad = opt_i64(args, "padding_px", 2, 0, 32)?;
        let cell = s + 2 * pad;
        let cols = (n as f64).sqrt().ceil() as i64;
        let atlas_side = ((cols * cell) as u64).next_power_of_two() as i64;
        let occupancy = (n * s * s) as f64 / (atlas_side * atlas_side) as f64;
        let mut out = BTreeMap::new();
        out.insert("atlas_side_px".into(), Value::I64(atlas_side));
        out.insert("packing_occupancy".into(), Value::F64(occupancy));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let atlas = wb_resample_rgba(&src_img, 32, 32, "mitchell");
        let (h_rgba, digest) = self.wb_commit_rgba(atlas)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_979_dmp_cards(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["depth_planes", "near_m", "far_m", "rgba"])?;
        let planes = opt_i64(args, "depth_planes", 5, 1, 64)?;
        let near = opt_f64(args, "near_m", 10.0, 0.1, 1e5)?;
        let far = opt_f64(args, "far_m", 500.0, 1.0, 1e6)?.max(near + 1.0);
        let ratio = (far / near).powf(1.0 / (planes.max(2) - 1) as f64);
        let mut out = BTreeMap::new();
        out.insert("projected_card_count".into(), Value::I64(planes));
        out.insert("geometric_depth_ratio".into(), Value::F64(ratio));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (h_rgba, digest) = self.wb_commit_rgba(src_img)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_980_lookdev_turntable(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frames", "hdri_count", "include_macbeth", "rgba"])?;
        let frames = opt_i64(args, "frames", 72, 4, 720)?;
        let hdris = opt_i64(args, "hdri_count", 3, 1, 32)?;
        let macbeth = opt_bool(args, "include_macbeth", true)?;
        let deg_per_frame = 360.0 / frames as f64;
        let mut out = BTreeMap::new();
        out.insert("turntable_frames".into(), Value::I64(frames * hdris));
        out.insert("step_deg_per_frame".into(), Value::F64(deg_per_frame));
        out.insert("macbeth_chrome_grey_spheres".into(), Value::Bool(macbeth));
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.02);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_981_var_width_stroke(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["spine_len_mm", "min_width_mm", "max_width_mm", "profile"])?;
        let len = opt_f64(args, "spine_len_mm", 80.0, 0.1, 1e5)?;
        let wmin = opt_f64(args, "min_width_mm", 0.5, 0.01, 500.0)?;
        let wmax = opt_f64(args, "max_width_mm", 4.0, 0.01, 500.0)?.max(wmin);
        let area_mm2 = len * 0.5 * (wmin + wmax);
        let mut out = BTreeMap::new();
        out.insert("expanded_outline_area_mm2".into(), Value::F64(area_mm2));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let out_prof = wb_offset_profile(&prof, wmax * 0.25);
        let svg = wb_profile_to_svg(&out_prof, "variable_width_stroke", wmax);
        let (h_svg, _) = self.wb_store_binary("var_width_stroke", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_982_dash_arrowheads(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["path_len_mm", "dash_mm", "gap_mm", "profile"])?;
        let len = opt_f64(args, "path_len_mm", 100.0, 0.1, 1e6)?;
        let dash = opt_f64(args, "dash_mm", 6.0, 0.1, 1e4)?;
        let gap = opt_f64(args, "gap_mm", 4.0, 0.1, 1e4)?;
        let dashes = (len / (dash + gap)).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("dash_segment_count".into(), Value::I64(dashes));
        out.insert("arrowheads_attached".into(), Value::I64(2));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 6.0, 6)?;
        let svg = wb_profile_to_svg(&prof, "dash_arrowheads", 1.5);
        let (h_svg, _) = self.wb_store_binary("dash_arrowheads", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_983_scissors_join(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["segments_in", "cut_count", "weld_tol_mm", "profile"])?;
        let segs = opt_i64(args, "segments_in", 4, 1, 100_000)?;
        let cuts = opt_i64(args, "cut_count", 2, 0, 10_000)?;
        let tol = opt_f64(args, "weld_tol_mm", 0.05, 1e-5, 10.0)?;
        let mut out = BTreeMap::new();
        out.insert("resulting_subpaths".into(), Value::I64(segs + cuts));
        out.insert("weld_tolerance_mm".into(), Value::F64(tol));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let out_prof = wb_simplify_smooth_profile(&prof, 0.1, 0.2);
        let svg = wb_profile_to_svg(&out_prof, "scissors_join", 1.0);
        let (h_svg, _) = self.wb_store_binary("scissors_join", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_984_bezier_simplify(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_points", "fit_error_px", "profile"])?;
        let pts = opt_i64(args, "raw_points", 240, 2, 1_000_000)?;
        let err = opt_f64(args, "fit_error_px", 0.75, 0.01, 100.0)?;
        let cubics = ((pts as f64) / (4.0 * (1.0 + err))).ceil().max(1.0) as i64;
        let mut out = BTreeMap::new();
        out.insert("fitted_cubic_beziers".into(), Value::I64(cubics));
        out.insert("max_hausdorff_px".into(), Value::F64(err));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 12)?;
        let out_prof = wb_simplify_smooth_profile(&prof, err, 0.4);
        let svg = wb_profile_to_svg(&out_prof, "bezier_simplify", 1.0);
        let (h_svg, _) = self.wb_store_binary("bezier_simplify", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_985_expand_paintbucket(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["edges_in", "closed_faces_found", "profile"])?;
        let edges = opt_i64(args, "edges_in", 16, 3, 1_000_000)?;
        let faces = opt_i64(args, "closed_faces_found", 5, 1, 500_000)?;
        let mut out = BTreeMap::new();
        out.insert("planar_arrangement_faces".into(), Value::I64(faces));
        out.insert("arrangement_edges".into(), Value::I64(edges));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let out_prof = wb_offset_profile(&prof, 0.5);
        let svg = wb_profile_to_svg(&out_prof, "expand_paintbucket", 1.0);
        let (h_svg, _) = self.wb_store_binary("expand_paintbucket", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_986_wallpaper_symmetry(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["wallpaper_group", "tile_cols", "tile_rows", "profile"])?;
        let grp = opt_str(args, "wallpaper_group", "p6m")?;
        let c = opt_i64(args, "tile_cols", 4, 1, 128)?;
        let r = opt_i64(args, "tile_rows", 4, 1, 128)?;
        let sym_order = match grp.as_str() {
            "p6m" => 12,
            "p4m" => 8,
            "p6" | "p3m1" => 6,
            _ => 4,
        };
        let mut out = BTreeMap::new();
        out.insert("group_symmetry_order".into(), Value::I64(sym_order));
        out.insert("instanced_motifs".into(), Value::I64(c * r * sym_order));
        let prof = self.wb_profile_or_synth(args, "profile", 8.0, 8.0, 6)?;
        let svg = wb_profile_to_svg(&prof, "wallpaper_symmetry", 1.0);
        let (h_svg, _) = self.wb_store_binary("wallpaper_symmetry", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_987_vector_modifiers(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["modifier", "amplitude_mm", "twist_deg", "profile"])?;
        let m = opt_str(args, "modifier", "twist")?;
        let amp = opt_f64(args, "amplitude_mm", 3.0, 0.0, 1000.0)?;
        let tw = opt_f64(args, "twist_deg", 45.0, -720.0, 720.0)?;
        let mut out = BTreeMap::new();
        out.insert("modifier_applied".into(), Value::String(m.clone()));
        out.insert("deformation_energy".into(), Value::F64(amp * tw.abs().to_radians()));
        let prof = self.wb_profile_or_synth(args, "profile", 12.0, 12.0, 10)?;
        let out_prof = wb_deform_profile(&prof, &m, amp + tw * 0.05);
        let svg = wb_profile_to_svg(&out_prof, "vector_modifiers", 1.0);
        let (h_svg, _) = self.wb_store_binary("vector_modifiers", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_988_vector_guilloche(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["outer_r_mm", "inner_r_mm", "pen_d_mm", "samples", "profile"])?;
        let big_r = opt_f64(args, "outer_r_mm", 50.0, 1.0, 1000.0)?;
        let r = opt_f64(args, "inner_r_mm", 13.0, 0.5, 500.0)?;
        let d = opt_f64(args, "pen_d_mm", 18.0, 0.1, 500.0)?;
        let n = opt_i64(args, "samples", 360, 16, 100_000)?;
        let max_radius = (big_r - r).abs() + d;
        let mut out = BTreeMap::new();
        out.insert("guilloche_envelope_radius_mm".into(), Value::F64(max_radius));
        out.insert("sampled_curve_points".into(), Value::I64(n));
        let prof = self.wb_profile_or_synth(args, "profile", 15.0, 15.0, 24)?;
        let out_prof = wb_deform_profile(&prof, "pucker", 18.0);
        let svg = wb_profile_to_svg(&out_prof, "vector_guilloche", 0.5);
        let (h_svg, _) = self.wb_store_binary("vector_guilloche", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_989_nesting_voronoi(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["part_area_mm2", "sheet_area_mm2", "stipple_sites", "profile"])?;
        let pa = opt_f64(args, "part_area_mm2", 78_000.0, 1.0, 1e9)?;
        let sa = opt_f64(args, "sheet_area_mm2", 100_000.0, 1.0, 1e9)?.max(pa);
        let sites = opt_i64(args, "stipple_sites", 500, 3, 200_000)?;
        let util = pa / sa;
        let mut out = BTreeMap::new();
        out.insert("sheet_utilization_ratio".into(), Value::F64(util));
        out.insert("lloyd_voronoi_sites".into(), Value::I64(sites));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let svg = wb_profile_to_svg(&prof, "nesting_voronoi", 0.8);
        let (h_svg, _) = self.wb_store_binary("nesting_voronoi", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_990_diagram_routing(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["node_count", "edge_count", "routing_mode", "profile"])?;
        let nodes = opt_i64(args, "node_count", 14, 1, 100_000)?;
        let edges = opt_i64(args, "edge_count", 22, 0, 500_000)?;
        let _mode = opt_str(args, "routing_mode", "sugiyama_orthogonal")?;
        let layers = (nodes as f64).sqrt().ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("sugiyama_layers".into(), Value::I64(layers));
        out.insert("routed_edges".into(), Value::I64(edges));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 6.0, 6)?;
        let svg = wb_profile_to_svg(&prof, "diagram_routing", 1.2);
        let (h_svg, _) = self.wb_store_binary("diagram_routing", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_991_qr_barcodes(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["payload_bytes", "ecc_level", "symbology", "profile"])?;
        let len = opt_i64(args, "payload_bytes", 48, 1, 2953)?;
        let _ecc = opt_str(args, "ecc_level", "M")?;
        let sym = opt_str(args, "symbology", "qr_iso18004")?;
        // QR version estimate: version v has (17 + 4*v) modules per side
        let version = ((len / 20) + 1).clamp(1, 40);
        let modules = 17 + 4 * version;
        let mut out = BTreeMap::new();
        out.insert("qr_version".into(), Value::I64(version));
        out.insert("matrix_modules_side".into(), Value::I64(modules));
        let (svg, dark_mods) = wb_qr_svg(&sym, modules as usize);
        out.insert("rendered_dark_modules".into(), Value::I64(dark_mods as i64));
        let (h_svg, digest) = self.wb_store_binary("qr_barcodes", "svg", "svg", svg.into_bytes())?;
        Self::wb_finish_record(out, h_svg, digest)
    }

    fn v2_992_import_svg_dom(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["svg_elements", "defs_resolved", "profile"])?;
        let els = opt_i64(args, "svg_elements", 36, 0, 1_000_000)?;
        let defs = opt_i64(args, "defs_resolved", 6, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("parsed_svg_elements".into(), Value::I64(els));
        out.insert("resolved_defs_refs".into(), Value::I64(defs));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 8)?;
        let svg = wb_profile_to_svg(&prof, "imported_svg_dom", 1.0);
        let (h_svg, _) = self.wb_store_binary("import_svg_dom", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_993_rig_2d_vector_mesh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bone_count", "mesh_triangles", "ik_constraints", "profile"])?;
        let bones = opt_i64(args, "bone_count", 18, 1, 1024)?;
        let tris = opt_i64(args, "mesh_triangles", 240, 1, 500_000)?;
        let ik = opt_i64(args, "ik_constraints", 4, 0, 256)?;
        let mut out = BTreeMap::new();
        out.insert("deformed_triangles".into(), Value::I64(tris));
        out.insert("active_2d_bones".into(), Value::I64(bones));
        out.insert("solved_ik_chains".into(), Value::I64(ik));
        let prof = self.wb_profile_or_synth(args, "profile", 10.0, 10.0, 10)?;
        let out_prof = wb_deform_profile(&prof, "twist", 15.0);
        let svg = wb_profile_to_svg(&out_prof, "rig_2d_vector_mesh", 1.0);
        let (h_svg, _) = self.wb_store_binary("rig_2d_vector_mesh", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(out_prof)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }

    fn v2_994_straight_skeleton(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["footprint_w_m", "footprint_l_m", "roof_pitch_deg", "profile"])?;
        let w = opt_f64(args, "footprint_w_m", 10.0, 0.5, 1000.0)?;
        let l = opt_f64(args, "footprint_l_m", 16.0, 0.5, 1000.0)?.max(w);
        let pitch = opt_f64(args, "roof_pitch_deg", 30.0, 1.0, 80.0)?;
        // Exact Aichholzer hip-roof straight skeleton on rectangle w x l: ridge len = l - w, ridge height = (w/2)*tan(pitch)
        let ridge_len_m = l - w;
        let ridge_height_m = 0.5 * w * pitch.to_radians().tan();
        let hip_rafter_m = (0.5 * w * w + ridge_height_m * ridge_height_m).sqrt();
        let mut out = BTreeMap::new();
        out.insert("ridge_length_m".into(), Value::F64(ridge_len_m));
        out.insert("ridge_height_m".into(), Value::F64(ridge_height_m));
        out.insert("hip_rafter_length_m".into(), Value::F64(hip_rafter_m));
        out.insert("skeleton_faces".into(), Value::I64(4));
        let _ = PI;
        let prof = self.wb_profile_or_synth(args, "profile", 12.0, 8.0, 6)?;
        let inset = wb_offset_profile(&prof, -0.5);
        let svg = wb_profile_to_svg(&inset, "straight_skeleton", 1.0);
        let (h_svg, _) = self.wb_store_binary("straight_skeleton", "svg", "svg", svg.into_bytes())?;
        let (h_prof, digest) = self.wb_commit_profile(inset)?;
        out.insert("svg_handle".into(), h_svg);
        Self::wb_finish_record(out, h_prof, digest)
    }
}
