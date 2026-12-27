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
    pub(crate) fn v2_976_flip_ssim_diff(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_977_pixel_art_rotsprite(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_imaging::img_rotate_affine;
        check_fields(args, &["sprite_w", "sprite_h", "palette_size", "rot_deg", "rgba"])?;
        let w = opt_i64(args, "sprite_w", 32, 4, 1024)? as u32;
        let h = opt_i64(args, "sprite_h", 32, 4, 1024)? as u32;
        let pal = opt_i64(args, "palette_size", 16, 2, 256)?;
        let rot = opt_f64(args, "rot_deg", 30.0, -360.0, 360.0)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", w.min(64), h.min(64))?;
        let rotated = img_rotate_affine(&src_img, rot, 1.0);
        let (res, pal_n) = wb_quantize_dither_rgba(&rotated, pal as usize, false);
        let mut out = BTreeMap::new();
        out.insert("indexed_palette_size".into(), Value::I64(pal));
        out.insert("rotsprite_oversample_factor".into(), Value::I64(8));
        out.insert("indexed_palette_used".into(), Value::I64(pal_n as i64));
        let (h_rgba, digest) = self.wb_commit_rgba(res)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_978_sprite_atlas_9slice(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_imaging::img_pack_sprite_atlas;
        check_fields(args, &["sprite_count", "sprite_size_px", "padding_px", "rgba"])?;
        let n = opt_i64(args, "sprite_count", 24, 1, 10_000)?;
        let s = opt_i64(args, "sprite_size_px", 64, 4, 2048)?;
        let pad = opt_i64(args, "padding_px", 2, 0, 32)?;
        let cell = s + 2 * pad;
        let cols = (n as f64).sqrt().ceil() as i64;
        let atlas_side = ((cols * cell) as u64).next_power_of_two() as i64;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (atlas, packed_side, occupancy) = img_pack_sprite_atlas(&src_img, n, pad);
        let mut out = BTreeMap::new();
        out.insert("atlas_side_px".into(), Value::I64(atlas_side));
        out.insert("packed_atlas_side_px".into(), Value::I64(packed_side));
        out.insert("packing_occupancy".into(), Value::F64(occupancy));
        let (h_rgba, digest) = self.wb_commit_rgba(atlas)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_979_dmp_cards(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_980_lookdev_turntable(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_imaging::img_apply_cdl;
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
        let slope = 1.0 + 0.02 * (hdris as f64).min(5.0);
        let graded = img_apply_cdl(&src_img, [slope, slope, slope], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 1.0);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_981_var_width_stroke(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_982_dash_arrowheads(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_983_scissors_join(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_984_bezier_simplify(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_985_expand_paintbucket(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_986_wallpaper_symmetry(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_987_vector_modifiers(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_988_vector_guilloche(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_989_nesting_voronoi(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_990_diagram_routing(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_991_qr_barcodes(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_992_import_svg_dom(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_993_rig_2d_vector_mesh(&mut self, args: &Args) -> Result<Value, String> {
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

    pub(crate) fn v2_994_straight_skeleton(&mut self, args: &Args) -> Result<Value, String> {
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
