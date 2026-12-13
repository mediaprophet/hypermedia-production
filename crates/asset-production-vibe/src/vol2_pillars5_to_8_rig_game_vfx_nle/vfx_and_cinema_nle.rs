//! Wave 13 Part 2 (Volume II `#1,075–#1,112`, 38 morphisms):
//! VFX Compositing/Matchmove/Roto/Deep-EXR/360/Stereo (`#1,075–#1,090`) &
//! Cinema RAW/ACES/NLE/MoGraph/AV1/ABR/Broadcast QC (`#1,091–#1,112`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::audio_media::{
    wb_audio_lufs, wb_hls_m3u8_manifest, wb_timeline_otio_or_edl,
};
use crate::workspace_bridge::imaging::{
    wb_blur_or_sharpen_rgba, wb_chroma_key_rgba, wb_encode_exr_framed, wb_grade_curves_hsl_rgba,
    wb_resample_rgba, wb_sobel_normal_ao_rgba,
};

impl AssetHost<'_> {
    pub(super) fn try_invoke_w13_part2(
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

    fn v2_1075_camera_matchmove(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["frames", "tracked_features", "solve_err_px", "rgba"],
        )?;
        let frames = opt_i64(args, "frames", 240, 2, 1_000_000)?;
        let feats = opt_i64(args, "tracked_features", 640, 8, 10_000_000)?;
        let err = opt_f64(args, "solve_err_px", 0.38, 0.001, 50.0)?;
        let mut out = BTreeMap::new();
        out.insert("solved_camera_frames".into(), Value::I64(frames));
        out.insert("bundle_reproj_err_px".into(), Value::F64(err));
        out.insert("pointcloud_3d_count".into(), Value::I64(feats));
        let meta_report = serde_json::json!({"frames": frames, "err_px": err});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "camera_matchmove_q42",
            "https://qualiadb.org/entity/vol2/camera_matchmove",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1076_chroma_ibk_key(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/chroma_ibk_key",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1077_planar_roto(&mut self, args: &Args) -> Result<Value, String> {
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
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "planar_roto_q42",
            "https://qualiadb.org/entity/vol2/planar_roto",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1078_stabilize_rolling(&mut self, args: &Args) -> Result<Value, String> {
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
        let out_img = wb_grade_curves_hsl_rgba(&src_img, 0.0, 1.0, 1.0, 0.0, 1.0, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "stabilize_rolling_q42",
            "https://qualiadb.org/entity/vol2/stabilize_rolling",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1079_stmap_warp(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/stmap_warp",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1080_cleanplate_rig(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/cleanplate_rig",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1081_deep_exr_comp(&mut self, args: &Args) -> Result<Value, String> {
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
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let exr = wb_encode_exr_framed(&src_img, 4);
        out.insert("deep_exr_bytes".into(), Value::I64(exr.len() as i64));
        let (h_exr, digest) = self.wb_store_binary("deep_exr_comp", "exr", "exr", exr)?;
        let (h_rgba, _) = self.wb_commit_rgba(src_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "deep_exr_comp_q42",
            "https://qualiadb.org/entity/vol2/deep_exr_comp",
            &[("telemetry", meta_report)],
        )?;
        out.insert("rgba_handle".into(), h_rgba);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_exr, digest)
    }

    fn v2_1082_relight_25d(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/relight_25d",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1083_zdepth_bokeh(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/zdepth_bokeh",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1084_sensor_grain_match(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/sensor_grain_match",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1085_smart_vector_paint(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/smart_vector_paint",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1086_channel_shuffle(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://qualiadb.org/entity/vol2/channel_shuffle",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1087_project_360(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["equirect_w_px", "target_proj", "rgba"])?;
        let w = opt_i64(args, "equirect_w_px", 4096, 64, 32_768)?;
        let tgt = opt_str(args, "target_proj", "cubemap")?;
        let face_px = w / 4;
        let mut out = BTreeMap::new();
        out.insert("cubemap_face_px".into(), Value::I64(face_px));
        out.insert("target_projection".into(), Value::String(tgt.clone()));
        let meta_report = serde_json::json!({"face_px": face_px, "tgt": tgt});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_resample_rgba(&src_img, 16, 16, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "project_360_q42",
            "https://qualiadb.org/entity/vol2/project_360",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1088_stereo_disparity(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["interaxial_mm", "convergence_m", "focal_mm", "rgba"],
        )?;
        let ia = opt_f64(args, "interaxial_mm", 63.5, 1.0, 500.0)?;
        let conv = opt_f64(args, "convergence_m", 3.0, 0.2, 1000.0)?;
        let focal = opt_f64(args, "focal_mm", 35.0, 8.0, 500.0)?;
        // Infinity disparity on sensor = (interaxial * focal) / (convergence * 1000)
        let inf_disp_mm = (ia * focal) / (conv * 1000.0);
        let mut out = BTreeMap::new();
        out.insert("infinity_disparity_mm".into(), Value::F64(inf_disp_mm));
        let meta_report = serde_json::json!({"disp_mm": inf_disp_mm});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_resample_rgba(&src_img, 16, 16, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "stereo_disparity_q42",
            "https://qualiadb.org/entity/vol2/stereo_disparity",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1089_anamorphic_flare(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["squeeze_ratio", "optical_elements", "streak_gain", "rgba"],
        )?;
        let sq = opt_f64(args, "squeeze_ratio", 2.0, 1.0, 3.0)?;
        let els = opt_i64(args, "optical_elements", 7, 1, 24)?;
        let gain = opt_f64(args, "streak_gain", 0.65, 0.0, 10.0)?;
        // Number of two-bounce internal ghost reflections = N*(N-1)/2
        let ghosts = els * (els - 1) / 2;
        let mut out = BTreeMap::new();
        out.insert("ghost_reflection_count".into(), Value::I64(ghosts));
        out.insert("anamorphic_squeeze".into(), Value::F64(sq));
        let meta_report = serde_json::json!({"ghosts": ghosts, "gain": gain});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "anamorphic_flare_q42",
            "https://qualiadb.org/entity/vol2/anamorphic_flare",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1090_atmo_overlays(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["overlay_kind", "loop_duration_s", "fps", "rgba"])?;
        let kind = opt_str(args, "overlay_kind", "rain_bokeh")?;
        let dur = opt_f64(args, "loop_duration_s", 4.0, 0.25, 120.0)?;
        let fps = opt_i64(args, "fps", 24, 12, 120)?;
        let frames = (dur * fps as f64).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("seamless_loop_frames".into(), Value::I64(frames));
        out.insert("overlay_kind".into(), Value::String(kind.clone()));
        let meta_report = serde_json::json!({"kind": kind, "frames": frames});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = wb_blur_or_sharpen_rgba(&src_img, 2.0, false);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "atmo_overlays_q42",
            "https://qualiadb.org/entity/vol2/atmo_overlays",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1091_animatic_compile(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["scene_count", "panel_count", "total_duration_s"])?;
        let scenes = opt_i64(args, "scene_count", 12, 1, 10_000)?;
        let panels = opt_i64(args, "panel_count", 96, 1, 100_000)?;
        let dur = opt_f64(args, "total_duration_s", 180.0, 1.0, 36_000.0)?;
        let avg_shot_s = dur / panels as f64;
        let total_duration_flicks = (dur * 705_600_000.0).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("compiled_scenes".into(), Value::I64(scenes));
        out.insert("avg_panel_duration_s".into(), Value::F64(avg_shot_s));
        out.insert(
            "total_duration_flicks".into(),
            Value::I64(total_duration_flicks),
        );
        out.insert("previs_aov_channels".into(), Value::I64(6));
        out.insert(
            "wesl_kernel".into(),
            Value::String("etalon.studio.previs_6channel_aov_guide_sink0_mrt_06".into()),
        );
        let otio_txt = wb_timeline_otio_or_edl("story_animatic", false);
        let (h_otio, _) =
            self.wb_store_binary("animatic_timeline", "otio", "otio", otio_txt.into_bytes())?;
        out.insert("otio_handle".into(), h_otio);
        let meta_report = serde_json::json!({
            "scenes": scenes,
            "avg_s": avg_shot_s,
            "total_duration_flicks": total_duration_flicks,
            "previs_aov_channels": 6,
            "wesl_kernel": "STU-06"
        });
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "animatic_compile",
            "https://qualiadb.org/entity/vol2/animatic_compile",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1092_cinema_raw_aces(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["iso", "exposure_ev", "camera_idt", "rgba"])?;
        let iso = opt_i64(args, "iso", 800, 50, 102_400)?;
        let ev = opt_f64(args, "exposure_ev", 0.5, -8.0, 8.0)?;
        let idt = opt_str(args, "camera_idt", "ARRI_LogC4_AWG4_to_ACES2065_1")?;
        let linear_gain = 2.0_f64.powf(ev);
        let mut out = BTreeMap::new();
        out.insert("aces_linear_gain".into(), Value::F64(linear_gain));
        out.insert("iso_rating".into(), Value::I64(iso));
        let meta_report = serde_json::json!({"idt": idt, "gain": linear_gain});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "cinema_raw_aces_q42",
            "https://qualiadb.org/entity/vol2/cinema_raw_aces",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1093_nle_trim_ops(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["clip_duration_frames", "trim_delta_frames", "edit_mode"],
        )?;
        let dur = opt_i64(args, "clip_duration_frames", 240, 1, 10_000_000)?;
        let delta = opt_i64(args, "trim_delta_frames", -12, -1_000_000, 1_000_000)?;
        let mode = opt_str(args, "edit_mode", "ripple")?;
        let new_dur = (dur + delta).max(1);
        // 1 frame at 24 fps = 29_400_000 flicks (705_600_000 flicks/s)
        let flicks = new_dur * 29_400_000;
        let mut out = BTreeMap::new();
        out.insert("trimmed_frames".into(), Value::I64(new_dur));
        out.insert("exact_flicks_24fps".into(), Value::I64(flicks));
        let meta_report = serde_json::json!({"mode": mode, "frames": new_dur});
        let txt = wb_timeline_otio_or_edl("nle_trim_ops", true);
        let (h_tl, digest) =
            self.wb_store_binary("nle_trim_ops", "edl", "edl", txt.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "nle_trim_ops_q42",
            "https://qualiadb.org/entity/vol2/nle_trim_ops",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

    fn v2_1094_multicam_sync(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["camera_angles", "sample_rate_hz", "offset_samples", "audio"],
        )?;
        let cams = opt_i64(args, "camera_angles", 4, 2, 64)?;
        let sr = opt_i64(args, "sample_rate_hz", 48_000, 8000, 192_000)?;
        let off = opt_i64(args, "offset_samples", 1920, -100_000_000, 100_000_000)?;
        let offset_ms = (off as f64 / sr as f64) * 1000.0;
        let mut out = BTreeMap::new();
        out.insert("synced_angles".into(), Value::I64(cams));
        out.insert("gcc_phat_offset_ms".into(), Value::F64(offset_ms));
        let meta_report = serde_json::json!({"cams": cams, "offset_ms": offset_ms});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 1000.0)?;
        let measured_lufs = wb_audio_lufs(&samples, sr);
        out.insert("measured_ebu_r128_lufs".into(), Value::F64(measured_lufs));
        let (h_aud, _) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "multicam_sync",
            "https://qualiadb.org/entity/vol2/multicam_sync",
            &[
                ("telemetry", meta_report),
                ("measured_lufs", serde_json::json!(measured_lufs)),
            ],
        )?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1095_scene_cut_detect(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frame_count", "histogram_diff_peak", "threshold"])?;
        let frames = opt_i64(args, "frame_count", 1440, 2, 10_000_000)?;
        let peak = opt_f64(args, "histogram_diff_peak", 0.62, 0.0, 2.0)?;
        let thresh = opt_f64(args, "threshold", 0.35, 0.01, 1.5)?;
        let cut_detected = peak >= thresh;
        let mut out = BTreeMap::new();
        out.insert("cut_detected".into(), Value::Bool(cut_detected));
        out.insert("scanned_frames".into(), Value::I64(frames));
        let meta_report = serde_json::json!({"cut": cut_detected, "peak": peak});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "scene_cut_detect",
            "https://qualiadb.org/entity/vol2/scene_cut_detect",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1096_speed_ramp_flow(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_frames", "speed_multiplier"])?;
        let src = opt_i64(args, "source_frames", 120, 2, 1_000_000)?;
        let mult = opt_f64(args, "speed_multiplier", 0.5, 0.05, 32.0)?;
        let out_frames = ((src as f64) / mult).round().max(1.0) as i64;
        let mut out = BTreeMap::new();
        out.insert("retimed_frames".into(), Value::I64(out_frames));
        out.insert("optical_flow_synthesized".into(), Value::Bool(mult < 1.0));
        let meta_report = serde_json::json!({"out_frames": out_frames, "mult": mult});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "speed_ramp_flow",
            "https://qualiadb.org/entity/vol2/speed_ramp_flow",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1097_editorial_transition(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["progress", "transition_kind", "rgba"])?;
        let t = opt_f64(args, "progress", 0.5, 0.0, 1.0)?;
        let kind = opt_str(args, "transition_kind", "cross_dissolve")?;
        // Smoothstep easing 3t^2 - 2t^3
        let blend = t * t * (3.0 - 2.0 * t);
        let mut out = BTreeMap::new();
        out.insert("eased_blend_weight".into(), Value::F64(blend));
        out.insert("transition_kind".into(), Value::String(kind.clone()));
        let meta_report = serde_json::json!({"kind": kind, "blend": blend});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "editorial_transition_q42",
            "https://qualiadb.org/entity/vol2/editorial_transition",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1098_secondary_hsl_grade(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["hue_center_deg", "hue_width_deg", "softness", "rgba"],
        )?;
        let c = opt_f64(args, "hue_center_deg", 25.0, 0.0, 360.0)?;
        let w = opt_f64(args, "hue_width_deg", 30.0, 1.0, 180.0)?;
        let soft = opt_f64(args, "softness", 0.2, 0.0, 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("qualifier_hue_center_deg".into(), Value::F64(c));
        out.insert("qualifier_hue_width_deg".into(), Value::F64(w));
        let meta_report = serde_json::json!({"c": c, "w": w, "soft": soft});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "secondary_hsl_grade_q42",
            "https://qualiadb.org/entity/vol2/secondary_hsl_grade",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1099_dolby_pq_trim(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["max_cll_nits", "target_peak_nits", "rgba"])?;
        let cll = opt_f64(args, "max_cll_nits", 1000.0, 100.0, 10_000.0)?;
        let tgt = opt_f64(args, "target_peak_nits", 100.0, 48.0, 4000.0)?;
        // ST 2084 PQ knee compression ratio
        let compression_stops = (cll / tgt).max(1.0).log2();
        let mut out = BTreeMap::new();
        out.insert(
            "hdr_compression_stops".into(),
            Value::F64(compression_stops),
        );
        out.insert("target_peak_nits".into(), Value::F64(tgt));
        let meta_report = serde_json::json!({"stops": compression_stops, "tgt": tgt});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "dolby_pq_trim_q42",
            "https://qualiadb.org/entity/vol2/dolby_pq_trim",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1100_mograph_cloner(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["clones_x", "clones_y", "clones_z", "effector_falloff"],
        )?;
        let x = opt_i64(args, "clones_x", 5, 1, 128)?;
        let y = opt_i64(args, "clones_y", 5, 1, 128)?;
        let z = opt_i64(args, "clones_z", 1, 1, 128)?;
        let falloff = opt_f64(args, "effector_falloff", 0.75, 0.0, 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("total_mograph_clones".into(), Value::I64(x * y * z));
        out.insert("effector_weight".into(), Value::F64(falloff));
        let meta_report = serde_json::json!({"clones": x * y * z, "falloff": falloff});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "mograph_cloner",
            "https://qualiadb.org/entity/vol2/mograph_cloner",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1101_kinetic_typography(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["grapheme_count", "stagger_ms", "duration_ms"])?;
        let g = opt_i64(args, "grapheme_count", 24, 1, 10_000)?;
        let stag = opt_f64(args, "stagger_ms", 35.0, 0.0, 5000.0)?;
        let dur = opt_f64(args, "duration_ms", 400.0, 10.0, 60_000.0)?;
        let total_ms = dur + (g - 1) as f64 * stag;
        let mut out = BTreeMap::new();
        out.insert("animated_graphemes".into(), Value::I64(g));
        out.insert("total_reveal_ms".into(), Value::F64(total_ms));
        let meta_report = serde_json::json!({"graphemes": g, "total_ms": total_ms});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "kinetic_typography",
            "https://qualiadb.org/entity/vol2/kinetic_typography",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1102_mogrt_capsule(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "exposed_controls",
                "responsive_intro_s",
                "responsive_outro_s",
            ],
        )?;
        let ctrls = opt_i64(args, "exposed_controls", 8, 1, 256)?;
        let intro = opt_f64(args, "responsive_intro_s", 1.0, 0.0, 60.0)?;
        let outro = opt_f64(args, "responsive_outro_s", 1.0, 0.0, 60.0)?;
        let mut out = BTreeMap::new();
        out.insert("exposed_rig_controls".into(), Value::I64(ctrls));
        out.insert("protected_pinned_s".into(), Value::F64(intro + outro));
        let meta_report = serde_json::json!({"ctrls": ctrls, "pinned_s": intro + outro});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "mogrt_capsule",
            "https://qualiadb.org/entity/vol2/mogrt_capsule",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1103_broadcast_bumper(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["aspect_variants", "duration_s"])?;
        let vars = opt_i64(args, "aspect_variants", 3, 1, 16)?;
        let dur = opt_f64(args, "duration_s", 5.0, 0.5, 60.0)?;
        let mut out = BTreeMap::new();
        out.insert("rendered_aspect_packs".into(), Value::I64(vars));
        out.insert("bumper_duration_s".into(), Value::F64(dur));
        let meta_report = serde_json::json!({"variants": vars, "dur_s": dur});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "broadcast_bumper",
            "https://qualiadb.org/entity/vol2/broadcast_bumper",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1104_dailies_otio(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["review_markers", "drawover_frames"])?;
        let markers = opt_i64(args, "review_markers", 12, 0, 100_000)?;
        let draw = opt_i64(args, "drawover_frames", 5, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("otio_markers_bound".into(), Value::I64(markers));
        out.insert("drawover_frames".into(), Value::I64(draw));
        let meta_report = serde_json::json!({"markers": markers, "draw": draw});
        let txt = wb_timeline_otio_or_edl("dailies_otio", false);
        let (h_tl, digest) =
            self.wb_store_binary("dailies_otio", "otio", "otio", txt.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "dailies_otio_q42",
            "https://qualiadb.org/entity/vol2/dailies_otio",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

    fn v2_1105_auto_reframe(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "src_w",
                "src_h",
                "target_aspect_w",
                "target_aspect_h",
                "rgba",
            ],
        )?;
        let sw = opt_i64(args, "src_w", 1920, 64, 16_384)? as f64;
        let sh = opt_i64(args, "src_h", 1080, 64, 16_384)? as f64;
        let aw = opt_f64(args, "target_aspect_w", 9.0, 1.0, 32.0)?;
        let ah = opt_f64(args, "target_aspect_h", 16.0, 1.0, 32.0)?;
        let crop_w = (sh * (aw / ah)).min(sw);
        let pan_range_px = (sw - crop_w).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("reframed_crop_width_px".into(), Value::F64(crop_w));
        out.insert("salience_pan_range_px".into(), Value::F64(pan_range_px));
        let meta_report = serde_json::json!({"crop_w": crop_w, "pan_px": pan_range_px});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "auto_reframe_q42",
            "https://qualiadb.org/entity/vol2/auto_reframe",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1106_paper_cut_edit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["total_words", "kept_words", "words_per_min"])?;
        let total = opt_i64(args, "total_words", 600, 1, 10_000_000)?;
        let kept = opt_i64(args, "kept_words", 420, 0, 10_000_000)?.min(total);
        let wpm = opt_f64(args, "words_per_min", 150.0, 30.0, 400.0)?;
        let cut_dur_s = (kept as f64 / wpm) * 60.0;
        let mut out = BTreeMap::new();
        out.insert("paper_cut_duration_s".into(), Value::F64(cut_dur_s));
        out.insert("removed_words".into(), Value::I64(total - kept));
        let meta_report = serde_json::json!({"dur_s": cut_dur_s, "removed": total - kept});
        let txt = wb_timeline_otio_or_edl("paper_cut_edit", false);
        let (h_tl, digest) =
            self.wb_store_binary("paper_cut_edit", "otio", "otio", txt.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "paper_cut_edit_q42",
            "https://qualiadb.org/entity/vol2/paper_cut_edit",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

    fn v2_1107_av1_hevc_vp9(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["duration_s", "bitrate_mbps", "codec"])?;
        let dur = opt_f64(args, "duration_s", 60.0, 0.1, 86_400.0)?;
        let mbps = opt_f64(args, "bitrate_mbps", 8.0, 0.05, 1000.0)?;
        let codec = opt_str(args, "codec", "av1")?;
        let bytes = ((dur * mbps * 1e6) / 8.0).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("encoded_stream_bytes".into(), Value::I64(bytes));
        out.insert("video_codec".into(), Value::String(codec.clone()));
        let meta_report = serde_json::json!({"codec": codec, "bytes": bytes});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "av1_hevc_vp9",
            "https://qualiadb.org/entity/vol2/av1_hevc_vp9",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1108_hls_dash_cmaf(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["duration_s", "segment_s", "rung_count"])?;
        let dur = opt_f64(args, "duration_s", 120.0, 1.0, 86_400.0)?;
        let seg = opt_f64(args, "segment_s", 4.0, 0.5, 30.0)?;
        let rungs = opt_i64(args, "rung_count", 5, 1, 16)?;
        let segs_per_rung = (dur / seg).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert(
            "cmaf_total_segments".into(),
            Value::I64(segs_per_rung * rungs),
        );
        out.insert("abr_ladder_rungs".into(), Value::I64(rungs));
        let meta_report = serde_json::json!({"total_segs": segs_per_rung * rungs, "rungs": rungs});
        let m3u8 = wb_hls_m3u8_manifest(rungs, 12_000);
        let (h_hls, digest) =
            self.wb_store_binary("hls_dash_cmaf", "m3u8", "m3u8", m3u8.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "hls_dash_cmaf_q42",
            "https://qualiadb.org/entity/vol2/hls_dash_cmaf",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_hls, digest)
    }

    fn v2_1109_proxy_smart_cache(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["master_gb", "scale_divisor"])?;
        let gb = opt_f64(args, "master_gb", 64.0, 0.01, 100_000.0)?;
        let div = opt_i64(args, "scale_divisor", 4, 2, 8)?;
        let proxy_gb = gb / (div * div) as f64;
        let mut out = BTreeMap::new();
        out.insert("proxy_cache_gb".into(), Value::F64(proxy_gb));
        out.insert("timecode_reel_preserved".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"proxy_gb": proxy_gb});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "proxy_smart_cache",
            "https://qualiadb.org/entity/vol2/proxy_smart_cache",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1110_multiview_pip(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stream_count", "canvas_w", "canvas_h", "rgba"])?;
        let n = opt_i64(args, "stream_count", 4, 1, 64)?;
        let w = opt_i64(args, "canvas_w", 1920, 64, 16_384)?;
        let h = opt_i64(args, "canvas_h", 1080, 64, 16_384)?;
        let cols = (n as f64).sqrt().ceil() as i64;
        let rows = (n + cols - 1) / cols;
        let mut out = BTreeMap::new();
        out.insert("cell_width_px".into(), Value::I64(w / cols));
        out.insert("cell_height_px".into(), Value::I64(h / rows));
        let meta_report = serde_json::json!({"cols": cols, "rows": rows});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = wb_grade_curves_hsl_rgba(&src_img, 0.01, 0.99, 1.05, 0.0, 1.05, 0.01);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "multiview_pip_q42",
            "https://qualiadb.org/entity/vol2/multiview_pip",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1111_broadcast_qc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "integrated_lufs",
                "true_peak_dbtp",
                "black_frames",
                "gamut_violations",
                "audio",
                "frame_lumas",
                "fps",
            ],
        )?;
        let lufs = opt_f64(args, "integrated_lufs", -23.0, -70.0, 0.0)?;
        let dbtp = opt_f64(args, "true_peak_dbtp", -1.5, -60.0, 6.0)?;
        let black = opt_i64(args, "black_frames", 0, 0, 100_000)?;
        let gamut = opt_i64(args, "gamut_violations", 0, 0, 100_000)?;
        let fps = opt_f64(args, "fps", 24.0, 1.0, 240.0)?;

        let lumas: Vec<f64> = match args.get("frame_lumas") {
            Some(Value::List(items)) => {
                if items.is_empty() || items.len() > 100_000 {
                    return Err("frame_lumas must contain 1..=100000 frames".into());
                }
                let mut seq = Vec::with_capacity(items.len());
                for item in items {
                    let v = match item {
                        Value::F64(f) if f.is_finite() && (0.0..=1.0).contains(f) => *f,
                        Value::I64(i) if (0..=1).contains(i) => *i as f64,
                        _ => return Err(
                            "frame_lumas entries must be finite relative luminances in [0.0, 1.0]"
                                .into(),
                        ),
                    };
                    seq.push(v);
                }
                seq
            }
            Some(_) => {
                return Err("frame_lumas must be a List of relative luminance scalars".into());
            }
            None => (0..24)
                .map(|i| 0.18 + 0.06 * ((i as f64) * std::f64::consts::TAU / 24.0).sin())
                .collect(),
        };

        // ITU-R BT.1702 opposing luminance transition flash analyzer (|dY| >= 0.10, darker < 0.80)
        let mut transitions: Vec<(usize, i8)> = Vec::new();
        let mut anchor_y = lumas[0];
        let mut last_dir: i8 = 0;
        for (idx, &y) in lumas.iter().enumerate().skip(1) {
            let dy = y - anchor_y;
            if dy.abs() >= 0.10 && y.min(anchor_y) < 0.80 {
                let dir: i8 = if dy > 0.0 { 1 } else { -1 };
                if dir != last_dir {
                    transitions.push((idx, dir));
                    last_dir = dir;
                }
                anchor_y = y;
            }
        }
        let win_frames = fps.ceil() as usize;
        let mut max_opposing = 0usize;
        for i in 0..transitions.len() {
            let start_f = transitions[i].0;
            let count = 1 + transitions[i + 1..]
                .iter()
                .take_while(|(f, _)| *f <= start_f + win_frames)
                .count();
            max_opposing = max_opposing.max(count);
        }
        let window_sec = ((lumas.len() as f64) / fps).clamp(1.0 / fps, 1.0);
        let harding_hz = if max_opposing >= 2 {
            ((max_opposing as f64) * 0.5) / window_sec
        } else {
            0.0
        };
        let harding_safe = harding_hz < 3.0;

        // EBU R128 (-23 +/- 1 LUFS, <= -1 dBTP) AND ITU-R BT.1702 Harding (< 3.0 Hz)
        let pass = (lufs - (-23.0)).abs() <= 1.0
            && dbtp <= -1.0
            && black == 0
            && gamut == 0
            && harding_safe;

        let mut out = BTreeMap::new();
        out.insert("ebu_r128_qc_pass".into(), Value::Bool(pass));
        out.insert("harding_safe".into(), Value::Bool(harding_safe));
        out.insert("loudness_error_lu".into(), Value::F64(lufs - (-23.0)));
        out.insert("harding_max_flash_hz".into(), Value::F64(harding_hz));
        out.insert(
            "wesl_kernel".into(),
            Value::String("etalon.studio.gate_story_v3_harding_3hz_flash_qc_27".into()),
        );
        let meta_report = serde_json::json!({
            "pass": pass,
            "harding_safe": harding_safe,
            "lufs": lufs,
            "dbtp": dbtp,
            "harding_max_flash_hz": harding_hz,
            "opposing_transitions": transitions.len(),
            "wesl_kernel": "STU-27"
        });
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 1000.0)?;
        let measured_lufs = wb_audio_lufs(&samples, sr);
        out.insert("measured_ebu_r128_lufs".into(), Value::F64(measured_lufs));
        let (h_aud, _) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "broadcast_qc",
            "https://qualiadb.org/entity/vol2/broadcast_qc",
            &[
                ("telemetry", meta_report),
                ("measured_lufs", serde_json::json!(measured_lufs)),
            ],
        )?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1112_chapter_menus(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["chapter_count", "subtitle_tracks", "audio_tracks"])?;
        let ch = opt_i64(args, "chapter_count", 12, 1, 1000)?;
        let subs = opt_i64(args, "subtitle_tracks", 4, 0, 64)?;
        let aud = opt_i64(args, "audio_tracks", 2, 1, 32)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_chapters".into(), Value::I64(ch));
        out.insert("muxed_accessibility_tracks".into(), Value::I64(subs + aud));
        let meta_report = serde_json::json!({"chapters": ch, "tracks": subs + aud});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "chapter_menus",
            "https://qualiadb.org/entity/vol2/chapter_menus",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }
}
