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
    pub(crate) fn v2_1087_project_360(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_project_360;
        check_fields(args, &["equirect_w_px", "target_proj", "rgba"])?;
        let w = opt_i64(args, "equirect_w_px", 4096, 64, 32_768)?;
        let tgt = opt_str(args, "target_proj", "cubemap")?;
        let face_px = w / 4;
        let mut out = BTreeMap::new();
        out.insert("cubemap_face_px".into(), Value::I64(face_px));
        out.insert("target_projection".into(), Value::String(tgt.clone()));
        let meta_report = serde_json::json!({"face_px": face_px, "tgt": tgt});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = vfx_project_360(&src_img, &tgt);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "project_360_q42",
            "https://ns.civics.au/hypermedia/entity/project_360",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1088_stereo_disparity(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_stereo_shift;
        check_fields(
            args,
            &["interaxial_mm", "convergence_m", "focal_mm", "rgba"],
        )?;
        let ia = opt_f64(args, "interaxial_mm", 63.5, 1.0, 500.0)?;
        let conv = opt_f64(args, "convergence_m", 3.0, 0.2, 1000.0)?;
        let focal = opt_f64(args, "focal_mm", 35.0, 8.0, 500.0)?;
        let inf_disp_mm = (ia * focal) / (conv * 1000.0);
        let mut out = BTreeMap::new();
        out.insert("infinity_disparity_mm".into(), Value::F64(inf_disp_mm));
        let meta_report = serde_json::json!({"disp_mm": inf_disp_mm});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = vfx_stereo_shift(&src_img, inf_disp_mm);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "stereo_disparity_q42",
            "https://ns.civics.au/hypermedia/entity/stereo_disparity",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1089_anamorphic_flare(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_anamorphic_flare;
        check_fields(
            args,
            &["squeeze_ratio", "optical_elements", "streak_gain", "rgba"],
        )?;
        let sq = opt_f64(args, "squeeze_ratio", 2.0, 1.0, 3.0)?;
        let els = opt_i64(args, "optical_elements", 7, 1, 24)?;
        let gain = opt_f64(args, "streak_gain", 0.65, 0.0, 10.0)?;
        let ghosts = els * (els - 1) / 2;
        let mut out = BTreeMap::new();
        out.insert("ghost_reflection_count".into(), Value::I64(ghosts));
        out.insert("anamorphic_squeeze".into(), Value::F64(sq));
        let meta_report = serde_json::json!({"ghosts": ghosts, "gain": gain});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let out_img = vfx_anamorphic_flare(&src_img, gain);
        let (h_rgba, digest) = self.wb_commit_rgba(out_img)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "anamorphic_flare_q42",
            "https://ns.civics.au/hypermedia/entity/anamorphic_flare",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1090_atmo_overlays(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/atmo_overlays",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1091_animatic_compile(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/animatic_compile",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1092_cinema_raw_aces(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_aces_cdl_grade;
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
        let graded = vfx_aces_cdl_grade(&src_img, ev, 1.05);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "cinema_raw_aces_q42",
            "https://ns.civics.au/hypermedia/entity/cinema_raw_aces",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1093_nle_trim_ops(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(
            args,
            &["clip_duration_frames", "trim_delta_frames", "edit_mode"],
        )?;
        let dur = opt_i64(args, "clip_duration_frames", 240, 1, 10_000_000)?;
        let delta = opt_i64(args, "trim_delta_frames", -12, -1_000_000, 1_000_000)?;
        let mode = opt_str(args, "edit_mode", "ripple")?;
        let new_dur = (dur + delta).max(1);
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
            "https://ns.civics.au/hypermedia/entity/nle_trim_ops",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

    pub(crate) fn v2_1094_multicam_sync(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/multicam_sync",
            &[
                ("telemetry", meta_report),
                ("measured_lufs", serde_json::json!(measured_lufs)),
            ],
        )?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1095_scene_cut_detect(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/scene_cut_detect",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1096_speed_ramp_flow(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/speed_ramp_flow",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1097_editorial_transition(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_aces_cdl_grade;
        check_fields(args, &["progress", "transition_kind", "rgba"])?;
        let t = opt_f64(args, "progress", 0.5, 0.0, 1.0)?;
        let kind = opt_str(args, "transition_kind", "cross_dissolve")?;
        let blend = t * t * (3.0 - 2.0 * t);
        let mut out = BTreeMap::new();
        out.insert("eased_blend_weight".into(), Value::F64(blend));
        out.insert("transition_kind".into(), Value::String(kind.clone()));
        let meta_report = serde_json::json!({"kind": kind, "blend": blend});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = vfx_aces_cdl_grade(&src_img, (blend - 0.5) * 0.5, 1.0);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "editorial_transition_q42",
            "https://ns.civics.au/hypermedia/entity/editorial_transition",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1098_secondary_hsl_grade(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_secondary_hsl_qualify;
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
        let graded = vfx_secondary_hsl_qualify(&src_img, c, w);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "secondary_hsl_grade_q42",
            "https://ns.civics.au/hypermedia/entity/secondary_hsl_grade",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1099_dolby_pq_trim(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_pq_trim_grade;
        check_fields(args, &["max_cll_nits", "target_peak_nits", "rgba"])?;
        let cll = opt_f64(args, "max_cll_nits", 1000.0, 100.0, 10_000.0)?;
        let tgt = opt_f64(args, "target_peak_nits", 100.0, 48.0, 4000.0)?;
        let compression_stops = (cll / tgt).max(1.0).log2();
        let mut out = BTreeMap::new();
        out.insert(
            "hdr_compression_stops".into(),
            Value::F64(compression_stops),
        );
        out.insert("target_peak_nits".into(), Value::F64(tgt));
        let meta_report = serde_json::json!({"stops": compression_stops, "tgt": tgt});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let graded = vfx_pq_trim_grade(&src_img, cll, tgt);
        let (h_rgba, digest) = self.wb_commit_rgba(graded)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "dolby_pq_trim_q42",
            "https://ns.civics.au/hypermedia/entity/dolby_pq_trim",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1100_mograph_cloner(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/mograph_cloner",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1101_kinetic_typography(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_kinetic_text_eval;
        check_fields(args, &["grapheme_count", "stagger_ms", "duration_ms", "progress"])?;
        let g = opt_i64(args, "grapheme_count", 24, 1, 10_000)?;
        let stag = opt_f64(args, "stagger_ms", 35.0, 0.0, 5000.0)?;
        let dur = opt_f64(args, "duration_ms", 400.0, 10.0, 60_000.0)?;
        let prog = opt_f64(args, "progress", 0.5, 0.0, 1.0)?;
        let total_ms = dur + (g - 1) as f64 * stag;
        let evaluated = vfx_kinetic_text_eval(g, prog) as i64;
        let mut out = BTreeMap::new();
        out.insert("animated_graphemes".into(), Value::I64(g));
        out.insert("evaluated_graphemes".into(), Value::I64(evaluated));
        out.insert("animator_progress".into(), Value::F64(prog));
        out.insert("total_reveal_ms".into(), Value::F64(total_ms));
        let meta_report = serde_json::json!({
            "graphemes": g,
            "evaluated": evaluated,
            "progress": prog,
            "total_ms": total_ms
        });
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "kinetic_typography",
            "https://ns.civics.au/hypermedia/entity/kinetic_typography",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1102_mogrt_capsule(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/mogrt_capsule",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1103_broadcast_bumper(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["aspect_variants", "duration_s"])?;
        let vars = opt_i64(args, "aspect_variants", 3, 1, 16)?;
        let dur = opt_f64(args, "duration_s", 5.0, 0.5, 60.0)?;
        let mut out = BTreeMap::new();
        out.insert("rendered_aspect_packs".into(), Value::I64(vars));
        out.insert("bumper_duration_s".into(), Value::F64(dur));
        let meta_report = serde_json::json!({"variants": vars, "dur_s": dur});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "broadcast_bumper",
            "https://ns.civics.au/hypermedia/entity/broadcast_bumper",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1104_dailies_otio(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/dailies_otio",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

}
