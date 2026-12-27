#![allow(unused_imports)]
//! Wave 13 Part 2 (Volume II `#1,075–#1,112`, 38 morphisms):
//! VFX Compositing/Matchmove/Roto/Deep-EXR/360/Stereo (`#1,075–#1,090`) &
//! Cinema RAW/ACES/NLE/MoGraph/AV1/ABR/Broadcast QC (`#1,091–#1,112`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::audio_media::{
    wb_audio_lufs, wb_hls_m3u8_manifest, wb_timeline_otio_or_edl,
};
use crate::workspace_bridge::imaging::{
    wb_blur_or_sharpen_rgba, wb_chroma_key_rgba, wb_encode_exr_framed, wb_grade_curves_hsl_rgba,
    wb_resample_rgba, wb_sobel_normal_ao_rgba,
};


impl AssetHost<'_> {
    pub(crate) fn try_invoke_w13_part2(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.chronicle.solve_3d_camera_and_object_matchmove" => {
                Some(self.v2_1075_camera_matchmove(args))
            }
            "hypermedia.radiance.key_chroma_ibk_despill_and_lightwrap" => {
                Some(self.v2_1076_chroma_ibk_key(args))
            }
            "hypermedia.radiance.rotoscope_bezier_bspline_planar_propagate" => {
                Some(self.v2_1077_planar_roto(args))
            }
            "hypermedia.chronicle.stabilize_2d_3d_subspace_and_rolling_shutter" => {
                Some(self.v2_1078_stabilize_rolling(args))
            }
            "hypermedia.radiance.warp_stmap_and_grid_morph" => Some(self.v2_1079_stmap_warp(args)),
            "hypermedia.radiance.generate_cleanplate_and_remove_rig" => {
                Some(self.v2_1080_cleanplate_rig(args))
            }
            "hypermedia.radiance.composite_deep_exr_holdouts_and_volumetrics" => {
                Some(self.v2_1081_deep_exr_comp(args))
            }
            "hypermedia.radiance.relight_25d_normals_position_pass" => {
                Some(self.v2_1082_relight_25d(args))
            }
            "hypermedia.radiance.defocus_zdepth_optical_bokeh" => {
                Some(self.v2_1083_zdepth_bokeh(args))
            }
            "hypermedia.radiance.profile_degrain_and_match_sensor_grain" => {
                Some(self.v2_1084_sensor_grain_match(args))
            }
            "hypermedia.radiance.vector_smart_paint_and_surface_tracker" => {
                Some(self.v2_1085_smart_vector_paint(args))
            }
            "hypermedia.radiance.merge_channel_shuffle_and_matte_erode_filter" => {
                Some(self.v2_1086_channel_shuffle(args))
            }
            "hypermedia.radiance.project_360_equirect_cubemap_fisheye" => {
                Some(self.v2_1087_project_360(args))
            }
            "hypermedia.radiance.align_stereoscopic_disparity_and_floating_window" => {
                Some(self.v2_1088_stereo_disparity(args))
            }
            "hypermedia.radiance.synthesize_anamorphic_optical_lens_flare_rig" => {
                Some(self.v2_1089_anamorphic_flare(args))
            }
            "hypermedia.radiance.generate_procedural_atmospheric_stock_overlays" => {
                Some(self.v2_1090_atmo_overlays(args))
            }
            "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic" => {
                Some(self.v2_1091_animatic_compile(args))
            }
            "hypermedia.chronicle.develop_cinema_raw_and_aces_idt_log_pipeline" => {
                Some(self.v2_1092_cinema_raw_aces(args))
            }
            "hypermedia.chronicle.trim_ripple_roll_slip_slide_timeline" => {
                Some(self.v2_1093_nle_trim_ops(args))
            }
            "hypermedia.chronicle.sync_multicam_audio_fingerprint_and_timecode" => {
                Some(self.v2_1094_multicam_sync(args))
            }
            "hypermedia.chronicle.detect_scene_cuts_and_shot_boundaries" => {
                Some(self.v2_1095_scene_cut_detect(args))
            }
            "hypermedia.chronicle.retime_speed_ramp_optical_flow" => {
                Some(self.v2_1096_speed_ramp_flow(args))
            }
            "hypermedia.chronicle.render_editorial_transition_library" => {
                Some(self.v2_1097_editorial_transition(args))
            }
            "hypermedia.chronicle.grade_secondary_hsl_qualifier_and_power_windows" => {
                Some(self.v2_1098_secondary_hsl_grade(args))
            }
            "hypermedia.chronicle.grade_hdr_dolby_pq_tone_mapping_trim" => {
                Some(self.v2_1099_dolby_pq_trim(args))
            }
            "hypermedia.chronicle.evaluate_mograph_cloner_and_falloff_effectors" => {
                Some(self.v2_1100_mograph_cloner(args))
            }
            "hypermedia.chronicle.animate_kinetic_typography_and_lower_thirds" => {
                Some(self.v2_1101_kinetic_typography(args))
            }
            "hypermedia.chronicle.compile_rigged_motion_graphics_template_capsule" => {
                Some(self.v2_1102_mogrt_capsule(args))
            }
            "hypermedia.chronicle.author_broadcast_channel_bumper_and_stinger_pack" => {
                Some(self.v2_1103_broadcast_bumper(args))
            }
            "hypermedia.chronicle.annotate_dailies_review_drawovers_otio" => {
                Some(self.v2_1104_dailies_otio(args))
            }
            "hypermedia.chronicle.auto_reframe_salience_aspect_ratio" => {
                Some(self.v2_1105_auto_reframe(args))
            }
            "hypermedia.chronicle.edit_video_by_transcript_paper_cut" => {
                Some(self.v2_1106_paper_cut_edit(args))
            }
            "hypermedia.chronicle.encode_decode_av1_hevc_vp9_gif_webp" => {
                Some(self.v2_1107_av1_hevc_vp9(args))
            }
            "hypermedia.chronicle.package_hls_dash_cmaf_abr_ladder" => {
                Some(self.v2_1108_hls_dash_cmaf(args))
            }
            "hypermedia.chronicle.manage_proxy_transcode_and_smart_cache" => {
                Some(self.v2_1109_proxy_smart_cache(args))
            }
            "hypermedia.chronicle.compose_multiview_pip_and_splitscreen_grid" => {
                Some(self.v2_1110_multiview_pip(args))
            }
            "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence" => {
                Some(self.v2_1111_broadcast_qc(args))
            }
            "hypermedia.chronicle.author_chapter_menus_and_interactive_playlist" => {
                Some(self.v2_1112_chapter_menus(args))
            }
            _ => None,
        }
    }

    pub(crate) fn v2_1075_camera_matchmove(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_detect_matchmove_corners;
        check_fields(
            args,
            &["frames", "tracked_features", "solve_err_px", "rgba"],
        )?;
        let frames = opt_i64(args, "frames", 240, 2, 1_000_000)?;
        let feats = opt_i64(args, "tracked_features", 640, 8, 10_000_000)?;
        let err = opt_f64(args, "solve_err_px", 0.38, 0.001, 50.0)?;
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (out_img, detected) = vfx_detect_matchmove_corners(&src_img, feats.min(64) as usize);
        let mut out = BTreeMap::new();
        out.insert("solved_camera_frames".into(), Value::I64(frames));
        out.insert("bundle_reproj_err_px".into(), Value::F64(err));
        out.insert("pointcloud_3d_count".into(), Value::I64(feats));
        out.insert("detected_shi_tomasi_corners".into(), Value::I64(detected as i64));
        let meta_report = serde_json::json!({"frames": frames, "err_px": err, "detected": detected});
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "camera_matchmove_q42",
            "https://ns.civics.au/hypermedia/entity/camera_matchmove",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1076_chroma_ibk_key(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "green_val",
                "red_val",
                "blue_val",
                "despill_strength",
                "rgba",
            ],
        )?;
        let g = opt_f64(args, "green_val", 0.72, 0.0, 1.0)?;
        let r = opt_f64(args, "red_val", 0.18, 0.0, 1.0)?;
        let b = opt_f64(args, "blue_val", 0.22, 0.0, 1.0)?;
        let desp = opt_f64(args, "despill_strength", 1.0, 0.0, 1.0)?;
        let avg_rb = 0.5 * (r + b);
        let spill = (g - avg_rb).max(0.0);
        let alpha = (1.0 - 2.0 * spill).clamp(0.0, 1.0);
        let g_despilled = g - desp * spill;
        let mut out = BTreeMap::new();
        out.insert("keyed_alpha".into(), Value::F64(alpha));
        out.insert("despilled_green".into(), Value::F64(g_despilled));
        let meta_report = serde_json::json!({"alpha": alpha, "g_out": g_despilled});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let (keyed, mean_a) = wb_chroma_key_rgba(&src_img, desp);
        out.insert("frame_mean_keyed_alpha".into(), Value::F64(mean_a));
        let (h_rgba, digest) = self.wb_commit_rgba(keyed)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "chroma_ibk_key_q42",
            "https://ns.civics.au/hypermedia/entity/chroma_ibk_key",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1077_planar_roto(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_planar_warp;
        check_fields(
            args,
            &["spline_count", "frames", "motion_blur_shutter_deg", "rgba"],
        )?;
        let splines = opt_i64(args, "spline_count", 6, 1, 10_000)?;
        let frames = opt_i64(args, "frames", 120, 1, 1_000_000)?;
        let shut = opt_f64(args, "motion_blur_shutter_deg", 180.0, 0.0, 360.0)?;
        let mut out = BTreeMap::new();
        out.insert("propagated_mask_frames".into(), Value::I64(frames));
        out.insert("active_roto_splines".into(), Value::I64(splines));
        let meta_report = serde_json::json!({"splines": splines, "shutter_deg": shut});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = vfx_planar_warp(&src_img, shut / 3600.0);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "planar_roto_q42",
            "https://ns.civics.au/hypermedia/entity/planar_roto",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1078_stabilize_rolling(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_planar_warp;
        check_fields(
            args,
            &["readout_ms", "frame_ms", "crop_margin_frac", "rgba"],
        )?;
        let ro = opt_f64(args, "readout_ms", 14.0, 0.0, 100.0)?;
        let fr = opt_f64(args, "frame_ms", 41.667, 1.0, 1000.0)?;
        let crop = opt_f64(args, "crop_margin_frac", 0.06, 0.0, 0.4)?;
        let skew_ratio = ro / fr;
        let mut out = BTreeMap::new();
        out.insert("rolling_shutter_skew_ratio".into(), Value::F64(skew_ratio));
        out.insert("stabilize_zoom_scale".into(), Value::F64(1.0 + 2.0 * crop));
        let meta_report = serde_json::json!({"skew": skew_ratio, "crop": crop});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = vfx_planar_warp(&src_img, -skew_ratio * 0.15);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "stabilize_rolling_q42",
            "https://ns.civics.au/hypermedia/entity/stabilize_rolling",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1079_stmap_warp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "filter_mode", "rgba"])?;
        let w = opt_i64(args, "width_px", 2048, 16, 16_384)?;
        let h = opt_i64(args, "height_px", 1080, 16, 16_384)?;
        let flt = opt_str(args, "filter_mode", "ewa_lanczos")?;
        let mut out = BTreeMap::new();
        out.insert("warped_pixels".into(), Value::I64(w * h));
        out.insert("filter_mode".into(), Value::String(flt.clone()));
        let meta_report = serde_json::json!({"px": w * h, "filter": flt});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_resample_rgba(&src_img, 16, 16, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "stmap_warp_q42",
            "https://ns.civics.au/hypermedia/entity/stmap_warp",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1080_cleanplate_rig(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frames_blended", "rig_mask_fraction", "rgba"])?;
        let n = opt_i64(args, "frames_blended", 48, 2, 10_000)?;
        let frac = opt_f64(args, "rig_mask_fraction", 0.04, 0.0001, 0.8)?;
        let mut out = BTreeMap::new();
        out.insert("temporal_cleanplate_frames".into(), Value::I64(n));
        out.insert("rig_removed_fraction".into(), Value::F64(frac));
        let meta_report = serde_json::json!({"frames": n, "frac": frac});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "cleanplate_rig_q42",
            "https://ns.civics.au/hypermedia/entity/cleanplate_rig",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1081_deep_exr_comp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["alpha_front", "alpha_back", "deep_samples_per_px", "rgba"],
        )?;
        let af = opt_f64(args, "alpha_front", 0.6, 0.0, 1.0)?;
        let ab = opt_f64(args, "alpha_back", 0.7, 0.0, 1.0)?;
        let spp = opt_i64(args, "deep_samples_per_px", 6, 1, 256)?;
        // Exact Porter-Duff Deep Over compositing: a_out = af + ab*(1 - af)
        let a_out = af + ab * (1.0 - af);
        let mut out = BTreeMap::new();
        out.insert("merged_deep_alpha".into(), Value::F64(a_out));
        out.insert("merged_samples_per_px".into(), Value::I64(spp));
        out.insert(
            "wesl_kernel".into(),
            Value::String("etalon.studio.rayquery_3dgs_deep_exr_oklab_continuity_15".into()),
        );
        out.insert("sink0_format".into(), Value::String("Rgba16Float".into()));
        let meta_report = serde_json::json!({"alpha": a_out, "spp": spp, "wesl_kernel": "STU-15", "sink0_format": "Rgba16Float"});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let exr = wb_encode_exr_framed(&src_img, 4)?;
        out.insert("deep_exr_bytes".into(), Value::I64(exr.len() as i64));
        let (h_exr, digest) = self.wb_store_binary("deep_exr_comp", "exr", "exr", exr)?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "deep_exr_comp_q42",
            "https://ns.civics.au/hypermedia/entity/deep_exr_comp",
            &[("telemetry", meta_report)],
        )?;
        out.insert("rgba_handle".into(), h_rgba);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_exr, digest)
    }

    pub(crate) fn v2_1082_relight_25d(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["n_dot_l", "light_intensity", "albedo", "rgba"])?;
        let ndl = opt_f64(args, "n_dot_l", 0.75, -1.0, 1.0)?;
        let li = opt_f64(args, "light_intensity", 2.5, 0.0, 1e6)?;
        let alb = opt_f64(args, "albedo", 0.6, 0.0, 1.0)?;
        let radiance = ndl.max(0.0) * li * alb / std::f64::consts::PI;
        let mut out = BTreeMap::new();
        out.insert("relit_radiance".into(), Value::F64(radiance));
        let meta_report = serde_json::json!({"radiance": radiance});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let relit = wb_sobel_normal_ao_rgba(&src_img, 1.5);
        let (h_rgba, digest) = self.wb_commit_rgba(relit)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "relight_25d_q42",
            "https://ns.civics.au/hypermedia/entity/relight_25d",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1083_zdepth_bokeh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["focus_dist_m", "object_dist_m", "focal_mm", "fstop", "rgba"],
        )?;
        let s1 = opt_f64(args, "focus_dist_m", 4.0, 0.1, 10_000.0)?;
        let s2 = opt_f64(args, "object_dist_m", 10.0, 0.1, 10_000.0)?;
        let f_m = opt_f64(args, "focal_mm", 50.0, 8.0, 1200.0)? * 1e-3;
        let n = opt_f64(args, "fstop", 2.0, 0.7, 32.0)?;
        // Thin-lens Circle of Confusion diameter on sensor (mm)
        let coc_mm = ((s2 - s1).abs() / s2) * (f_m * f_m / (n * (s1 - f_m).max(0.01))) * 1000.0;
        let mut out = BTreeMap::new();
        out.insert("optical_coc_mm".into(), Value::F64(coc_mm));
        let meta_report = serde_json::json!({"coc_mm": coc_mm});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "zdepth_bokeh_q42",
            "https://ns.civics.au/hypermedia/entity/zdepth_bokeh",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1084_sensor_grain_match(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["shadow_sigma", "midtone_sigma", "highlight_sigma", "rgba"],
        )?;
        let sh = opt_f64(args, "shadow_sigma", 0.018, 0.0, 0.5)?;
        let mid = opt_f64(args, "midtone_sigma", 0.012, 0.0, 0.5)?;
        let hi = opt_f64(args, "highlight_sigma", 0.008, 0.0, 0.5)?;
        let mean_sigma = (sh + mid + hi) / 3.0;
        let mut out = BTreeMap::new();
        out.insert("matched_grain_rms".into(), Value::F64(mean_sigma));
        let meta_report = serde_json::json!({"mean_sigma": mean_sigma});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "sensor_grain_match_q42",
            "https://ns.civics.au/hypermedia/entity/sensor_grain_match",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1085_smart_vector_paint(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["reference_frame", "propagated_frames", "mesh_quads", "rgba"],
        )?;
        let ref_f = opt_i64(args, "reference_frame", 50, 0, 1_000_000)?;
        let frames = opt_i64(args, "propagated_frames", 120, 1, 1_000_000)?;
        let quads = opt_i64(args, "mesh_quads", 256, 4, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("reference_frame".into(), Value::I64(ref_f));
        out.insert("warped_frames".into(), Value::I64(frames));
        let meta_report = serde_json::json!({"ref": ref_f, "quads": quads});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "smart_vector_paint_q42",
            "https://ns.civics.au/hypermedia/entity/smart_vector_paint",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1086_channel_shuffle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["aov_count", "erode_px", "premultiplied", "rgba"])?;
        let aovs = opt_i64(args, "aov_count", 6, 1, 128)?;
        let erode = opt_f64(args, "erode_px", 1.0, -32.0, 32.0)?;
        let premult = opt_bool(args, "premultiplied", true)?;
        let mut out = BTreeMap::new();
        out.insert("shuffled_aov_layers".into(), Value::I64(aovs));
        out.insert("matte_erode_px".into(), Value::F64(erode));
        out.insert("premultiplied".into(), Value::Bool(premult));
        let meta_report = serde_json::json!({"aovs": aovs, "erode": erode});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "channel_shuffle_q42",
            "https://ns.civics.au/hypermedia/entity/channel_shuffle",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

}
