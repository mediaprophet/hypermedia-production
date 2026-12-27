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
    pub(crate) fn v2_1105_auto_reframe(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/auto_reframe",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1106_paper_cut_edit(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/paper_cut_edit",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_tl, digest)
    }

    pub(crate) fn v2_1107_av1_hevc_vp9(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/av1_hevc_vp9",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1108_hls_dash_cmaf(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/hls_dash_cmaf",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_hls, digest)
    }

    pub(crate) fn v2_1109_proxy_smart_cache(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_verify_reel_preserved;
        check_fields(args, &["master_gb", "scale_divisor"])?;
        let gb = opt_f64(args, "master_gb", 64.0, 0.01, 100_000.0)?;
        let div = opt_i64(args, "scale_divisor", 4, 2, 8)?;
        let proxy_gb = gb / (div * div) as f64;
        let reel_ok = vfx_verify_reel_preserved("proxy_smart_cache", "REEL_A001");
        let mut out = BTreeMap::new();
        out.insert("proxy_cache_gb".into(), Value::F64(proxy_gb));
        out.insert("timecode_reel_preserved".into(), Value::Bool(reel_ok));
        let meta_report = serde_json::json!({"proxy_gb": proxy_gb, "reel_ok": reel_ok});
        let (h_q42, digest) = self.wb_commit_cborld_q42(
            "proxy_smart_cache",
            "https://ns.civics.au/hypermedia/entity/proxy_smart_cache",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1110_multiview_pip(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_vfx_nle::vfx_multiview_pip;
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
        let grid = vfx_multiview_pip(&src_img, n);
        let (h_rgba, digest) = self.wb_commit_rgba(grid)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "multiview_pip_q42",
            "https://ns.civics.au/hypermedia/entity/multiview_pip",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    pub(crate) fn v2_1111_broadcast_qc(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/broadcast_qc",
            &[
                ("telemetry", meta_report),
                ("measured_lufs", serde_json::json!(measured_lufs)),
            ],
        )?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1112_chapter_menus(&mut self, args: &Args) -> Result<Value, String> {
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
            "https://ns.civics.au/hypermedia/entity/chapter_menus",
            &[("telemetry", meta_report)],
        )?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }
}
