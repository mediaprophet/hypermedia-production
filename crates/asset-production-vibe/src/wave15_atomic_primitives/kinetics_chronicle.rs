//! Wave 15 Atomic Kinetics & Chronicle Primitives (20 morphisms, `#1,245–#1,264`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::{wb_hls_m3u8_manifest, wb_timeline_otio_or_edl},
    manifold::wb_bvh_mocap_text,
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_kinetics_chronicle(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.kinetics.export_bvh_mocap" => Some(self.w15_bvh(args)),
            "hypermedia.kinetics.solve_spring_damper" => Some(self.w15_spring(args)),
            "hypermedia.kinetics.evaluate_ease_bezier" => Some(self.w15_ease(args)),
            "hypermedia.kinetics.compute_two_bone_angle" => Some(self.w15_ik_angle(args)),
            "hypermedia.kinetics.blend_pose_slerp" => Some(self.w15_pose_blend(args)),
            "hypermedia.kinetics.step_ballistic_trajectory" => Some(self.w15_ballistic(args)),
            "hypermedia.kinetics.compute_centripetal_acc" => Some(self.w15_centripetal(args)),
            "hypermedia.kinetics.solve_pendulum_period" => Some(self.w15_pendulum(args)),
            "hypermedia.kinetics.compute_cpm_slack" => Some(self.w15_cpm_slack(args)),
            "hypermedia.kinetics.evaluate_evm_spi" => Some(self.w15_evm_spi(args)),
            "hypermedia.chronicle.export_otio_timeline" => Some(self.w15_timeline(args, false)),
            "hypermedia.chronicle.export_cmx3600_edl" => Some(self.w15_timeline(args, true)),
            "hypermedia.chronicle.emit_hls_abr_playlist" => Some(self.w15_hls(args)),
            "hypermedia.chronicle.format_smpte_timecode" => Some(self.w15_smpte(args)),
            "hypermedia.chronicle.compute_frame_flicks" => Some(self.w15_flicks(args)),
            "hypermedia.chronicle.evaluate_cdl_slope" => Some(self.w15_cdl(args)),
            "hypermedia.chronicle.compute_letterbox_rect" => Some(self.w15_letterbox(args)),
            "hypermedia.chronicle.compute_shutter_angle" => Some(self.w15_shutter(args)),
            "hypermedia.chronicle.evaluate_pq_eotf" => Some(self.w15_pq_eotf(args)),
            "hypermedia.chronicle.format_webvtt_cue" => Some(self.w15_webvtt(args)),
            _ => None,
        }
    }

    fn w15_bvh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["joints", "frames", "fps"])?;
        let j = opt_i64(args, "joints", 16, 2, 128)? as usize;
        let f = opt_i64(args, "frames", 60, 2, 3_600)? as usize;
        let fps = opt_f64(args, "fps", 60.0, 12.0, 240.0)?;
        let txt = wb_bvh_mocap_text(j, f, fps);
        let mut out = BTreeMap::new();
        out.insert("joints".into(), Value::I64(j as i64));
        out.insert("frames".into(), Value::I64(f as i64));
        let (h, d) = self.wb_store_binary("w15_bvh", "bvh", "bvh", txt.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_spring(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stiffness", "damping", "mass_kg", "dt_s"])?;
        let k = opt_f64(args, "stiffness", 120.0, 0.1, 1.0e6)?;
        let c = opt_f64(args, "damping", 14.0, 0.0, 1.0e5)?;
        let m = opt_f64(args, "mass_kg", 1.0, 0.01, 1.0e4)?;
        let dt = opt_f64(args, "dt_s", 1.0 / 60.0, 1e-4, 0.5)?;
        let zeta = c / (2.0 * (k * m).sqrt());
        let mut x = 1.0_f64;
        let mut v = 0.0_f64;
        for _ in 0..16 {
            let a = (-k * x - c * v) / m;
            v += a * dt;
            x += v * dt;
        }
        let (h, d) = self.wb_commit_cborld_q42("w15_spring", "https://ns.civics.au/hypermedia/kinetics/spring", &[("zeta", serde_json::json!(zeta)), ("x_end", serde_json::json!(x))])?;
        let mut out = BTreeMap::new();
        out.insert("damping_ratio".into(), Value::F64(zeta));
        out.insert("position_m".into(), Value::F64(x));
        finish(out, h, d)
    }

    fn w15_ease(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["t", "y1", "y2"])?;
        let t = opt_f64(args, "t", 0.5, 0.0, 1.0)?;
        let y1 = opt_f64(args, "y1", 0.1, -2.0, 2.0)?;
        let y2 = opt_f64(args, "y2", 0.9, -2.0, 2.0)?;
        let u = 1.0 - t;
        let val = 3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t;
        let (h, d) = self.wb_commit_cborld_q42("w15_ease", "https://ns.civics.au/hypermedia/kinetics/ease", &[("value", serde_json::json!(val))])?;
        let mut out = BTreeMap::new();
        out.insert("value".into(), Value::F64(val));
        finish(out, h, d)
    }

    fn w15_ik_angle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["len_a_m", "len_b_m", "dist_m"])?;
        let a = opt_f64(args, "len_a_m", 0.4, 0.01, 50.0)?;
        let b = opt_f64(args, "len_b_m", 0.4, 0.01, 50.0)?;
        let dist = opt_f64(args, "dist_m", 0.6, 0.01, 100.0)?.clamp((a - b).abs() + 1e-6, a + b - 1e-6);
        let cos_knee = ((a * a + b * b - dist * dist) / (2.0 * a * b)).clamp(-1.0, 1.0);
        let deg = cos_knee.acos().to_degrees();
        let (h, d) = self.wb_commit_cborld_q42("w15_ik", "https://ns.civics.au/hypermedia/kinetics/ik_angle", &[("knee_deg", serde_json::json!(deg))])?;
        let mut out = BTreeMap::new();
        out.insert("interior_angle_deg".into(), Value::F64(deg));
        finish(out, h, d)
    }

    fn w15_pose_blend(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["angle_a_deg", "angle_b_deg", "weight"])?;
        let a = opt_f64(args, "angle_a_deg", 0.0, -360.0, 360.0)?;
        let b = opt_f64(args, "angle_b_deg", 90.0, -360.0, 360.0)?;
        let w = opt_f64(args, "weight", 0.5, 0.0, 1.0)?;
        let out_deg = a + (b - a) * w;
        let (h, d) = self.wb_commit_cborld_q42("w15_blend", "https://ns.civics.au/hypermedia/kinetics/pose_blend", &[("angle_deg", serde_json::json!(out_deg))])?;
        let mut out = BTreeMap::new();
        out.insert("blended_angle_deg".into(), Value::F64(out_deg));
        finish(out, h, d)
    }

    fn w15_ballistic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["speed_m_s", "angle_deg", "gravity_m_s2"])?;
        let v = opt_f64(args, "speed_m_s", 12.0, 0.0, 10_000.0)?;
        let th = opt_f64(args, "angle_deg", 45.0, 0.0, 90.0)?.to_radians();
        let g = opt_f64(args, "gravity_m_s2", 9.80665, 0.1, 100.0)?;
        let range = v * v * (2.0 * th).sin() / g;
        let apex = (v * th.sin()).powi(2) / (2.0 * g);
        let (h, d) = self.wb_commit_cborld_q42("w15_ballistic", "https://ns.civics.au/hypermedia/kinetics/ballistic", &[("range_m", serde_json::json!(range))])?;
        let mut out = BTreeMap::new();
        out.insert("range_m".into(), Value::F64(range));
        out.insert("apex_m".into(), Value::F64(apex));
        finish(out, h, d)
    }

    fn w15_centripetal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["speed_m_s", "radius_m"])?;
        let v = opt_f64(args, "speed_m_s", 15.0, 0.0, 1000.0)?;
        let r = opt_f64(args, "radius_m", 25.0, 0.1, 10_000.0)?;
        let acc = v * v / r;
        let (h, d) = self.wb_commit_cborld_q42("w15_cent", "https://ns.civics.au/hypermedia/kinetics/centripetal", &[("acc_m_s2", serde_json::json!(acc))])?;
        let mut out = BTreeMap::new();
        out.insert("acceleration_m_s2".into(), Value::F64(acc));
        finish(out, h, d)
    }

    fn w15_pendulum(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["length_m", "gravity_m_s2"])?;
        let l = opt_f64(args, "length_m", 1.0, 0.01, 1000.0)?;
        let g = opt_f64(args, "gravity_m_s2", 9.80665, 0.1, 100.0)?;
        let period = 2.0 * PI * (l / g).sqrt();
        let (h, d) = self.wb_commit_cborld_q42("w15_pend", "https://ns.civics.au/hypermedia/kinetics/pendulum", &[("period_s", serde_json::json!(period))])?;
        let mut out = BTreeMap::new();
        out.insert("period_s".into(), Value::F64(period));
        finish(out, h, d)
    }

    fn w15_cpm_slack(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["early_start_s", "late_start_s"])?;
        let es = opt_f64(args, "early_start_s", 10.0, 0.0, 1.0e9)?;
        let ls = opt_f64(args, "late_start_s", 14.0, 0.0, 1.0e9)?;
        let slack = ls - es;
        let (h, d) = self.wb_commit_cborld_q42("w15_cpm", "https://ns.civics.au/hypermedia/kinetics/cpm_slack", &[("slack_s", serde_json::json!(slack))])?;
        let mut out = BTreeMap::new();
        out.insert("total_slack_s".into(), Value::F64(slack));
        out.insert("on_critical_path".into(), Value::Bool(slack.abs() <= 1e-6));
        finish(out, h, d)
    }

    fn w15_evm_spi(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["earned_value", "planned_value", "actual_cost"])?;
        let ev = opt_f64(args, "earned_value", 80.0, 0.0, 1.0e12)?;
        let pv = opt_f64(args, "planned_value", 100.0, 1e-6, 1.0e12)?;
        let ac = opt_f64(args, "actual_cost", 90.0, 1e-6, 1.0e12)?;
        let spi = ev / pv;
        let cpi = ev / ac;
        let (h, d) = self.wb_commit_cborld_q42("w15_evm", "https://ns.civics.au/hypermedia/kinetics/evm", &[("spi", serde_json::json!(spi)), ("cpi", serde_json::json!(cpi))])?;
        let mut out = BTreeMap::new();
        out.insert("spi".into(), Value::F64(spi));
        out.insert("cpi".into(), Value::F64(cpi));
        finish(out, h, d)
    }

    fn w15_timeline(&mut self, args: &Args, edl: bool) -> Result<Value, String> {
        check_fields(args, &["name"])?;
        let name = opt_str(args, "name", "Webizen_Reel_01")?;
        let body = wb_timeline_otio_or_edl(&name, edl);
        let ext = if edl { "edl" } else { "otio" };
        let mut out = BTreeMap::new();
        out.insert("format".into(), Value::String(ext.into()));
        let (h, d) = self.wb_store_binary("w15_tl", ext, ext, body.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_hls(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rungs", "peak_kbps"])?;
        let rungs = opt_i64(args, "rungs", 4, 1, 8)?;
        let kbps = opt_i64(args, "peak_kbps", 8000, 300, 100_000)?;
        let m3u8 = wb_hls_m3u8_manifest(rungs, kbps);
        let mut out = BTreeMap::new();
        out.insert("rung_count".into(), Value::I64(rungs));
        let (h, d) = self.wb_store_binary("w15_hls", "m3u8", "m3u8", m3u8.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_smpte(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frame_index", "fps", "drop_frame"])?;
        let fi = opt_i64(args, "frame_index", 3600, 0, 10_000_000)? as u64;
        let fps = opt_i64(args, "fps", 24, 1, 120)? as u64;
        let df = opt_bool(args, "drop_frame", false)?;
        let hh = fi / (fps * 3600);
        let mm = (fi / (fps * 60)) % 60;
        let ss = (fi / fps) % 60;
        let ff = fi % fps;
        let sep = if df { ';' } else { ':' };
        let tc = format!("{hh:02}:{mm:02}:{ss:02}{sep}{ff:02}");
        let (h, d) = self.wb_commit_cborld_q42("w15_tc", "https://ns.civics.au/hypermedia/chronicle/timecode", &[("timecode", serde_json::json!(tc))])?;
        let mut out = BTreeMap::new();
        out.insert("timecode".into(), Value::String(tc));
        finish(out, h, d)
    }

    fn w15_flicks(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fps_num", "fps_den"])?;
        let num = opt_i64(args, "fps_num", 24000, 1, 1_000_000)? as i128;
        let den = opt_i64(args, "fps_den", 1001, 1, 1_000_000)? as i128;
        let flicks = (705_600_000i128 * den) / num;
        let (h, d) = self.wb_commit_cborld_q42("w15_flicks", "https://ns.civics.au/hypermedia/chronicle/flicks", &[("flicks_per_frame", serde_json::json!(flicks as i64))])?;
        let mut out = BTreeMap::new();
        out.insert("flicks_per_frame".into(), Value::I64(flicks as i64));
        finish(out, h, d)
    }

    fn w15_cdl(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["x", "slope", "offset", "power"])?;
        let x = opt_f64(args, "x", 0.5, 0.0, 100.0)?;
        let s = opt_f64(args, "slope", 1.1, 0.0, 10.0)?;
        let o = opt_f64(args, "offset", 0.02, -10.0, 10.0)?;
        let p = opt_f64(args, "power", 1.0, 0.05, 10.0)?;
        let y = (x * s + o).max(0.0).powf(p);
        let (h, d) = self.wb_commit_cborld_q42("w15_cdl", "https://ns.civics.au/hypermedia/chronicle/cdl", &[("out", serde_json::json!(y))])?;
        let mut out = BTreeMap::new();
        out.insert("graded_value".into(), Value::F64(y));
        finish(out, h, d)
    }

    fn w15_letterbox(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["frame_w", "frame_h", "aspect"])?;
        let fw = opt_f64(args, "frame_w", 1920.0, 16.0, 16_384.0)?;
        let fh = opt_f64(args, "frame_h", 1080.0, 16.0, 16_384.0)?;
        let ar = opt_f64(args, "aspect", 2.39, 0.5, 5.0)?;
        let active_h = (fw / ar).min(fh);
        let bar_px = (fh - active_h) * 0.5;
        let (h, d) = self.wb_commit_cborld_q42("w15_lbox", "https://ns.civics.au/hypermedia/chronicle/letterbox", &[("active_h", serde_json::json!(active_h))])?;
        let mut out = BTreeMap::new();
        out.insert("active_height_px".into(), Value::F64(active_h));
        out.insert("bar_px_each".into(), Value::F64(bar_px));
        finish(out, h, d)
    }

    fn w15_shutter(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["fps", "exposure_s"])?;
        let fps = opt_f64(args, "fps", 24.0, 1.0, 240.0)?;
        let exp = opt_f64(args, "exposure_s", 1.0 / 48.0, 1e-6, 1.0)?;
        let angle = (exp * fps * 360.0).clamp(0.0, 360.0);
        let (h, d) = self.wb_commit_cborld_q42("w15_shutter", "https://ns.civics.au/hypermedia/chronicle/shutter", &[("angle_deg", serde_json::json!(angle))])?;
        let mut out = BTreeMap::new();
        out.insert("shutter_angle_deg".into(), Value::F64(angle));
        finish(out, h, d)
    }

    fn w15_pq_eotf(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["signal_pq"])?;
        let v = opt_f64(args, "signal_pq", 0.5, 0.0, 1.0)?;
        let m1 = 2610.0 / 16384.0;
        let m2 = 2523.0 / 4096.0 * 128.0;
        let c1 = 3424.0 / 4096.0;
        let c2 = 2413.0 / 4096.0 * 32.0;
        let c3 = 2392.0 / 4096.0 * 32.0;
        let vp = v.powf(1.0 / m2);
        let num = (vp - c1).max(0.0);
        let den = (c2 - c3 * vp).max(1e-9);
        let nits = 10_000.0 * (num / den).powf(1.0 / m1);
        let (h, d) = self.wb_commit_cborld_q42("w15_pq", "https://ns.civics.au/hypermedia/chronicle/pq_eotf", &[("nits", serde_json::json!(nits))])?;
        let mut out = BTreeMap::new();
        out.insert("luminance_nits".into(), Value::F64(nits));
        finish(out, h, d)
    }

    fn w15_webvtt(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text", "start_s", "end_s"])?;
        let text = opt_str(args, "text", "Hello from Webizen.")?;
        let s = opt_f64(args, "start_s", 0.0, 0.0, 86_400.0)?;
        let e = opt_f64(args, "end_s", 2.5, s, 86_400.0)?;
        let fmt_t = |sec: f64| {
            let ms = (sec * 1000.0).round() as u64;
            format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000)
        };
        let vtt = format!("WEBVTT\n\n{} --> {}\n{text}\n", fmt_t(s), fmt_t(e));
        let mut out = BTreeMap::new();
        out.insert("vtt_bytes".into(), Value::I64(vtt.len() as i64));
        let (h, d) = self.wb_store_binary("w15_vtt", "vtt", "vtt", vtt.into_bytes())?;
        finish(out, h, d)
    }
}
