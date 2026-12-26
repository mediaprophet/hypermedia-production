//! Wave 15 Atomic Acoustics & Audio Primitives (14 morphisms, `#1,265–#1,278`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::audio_media::{
    wb_audio_compress, wb_audio_encode_container, wb_audio_eq7, wb_audio_lufs,
    wb_audio_maximize, wb_audio_reverb, wb_audio_synth_osc,
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_acoustics_audio(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.acoustics.compress_dynamics" => Some(self.w15_compress(args)),
            "hypermedia.acoustics.filter_eq7" => Some(self.w15_eq7(args)),
            "hypermedia.acoustics.limit_true_peak" => Some(self.w15_limit(args)),
            "hypermedia.acoustics.convolve_fdn_reverb" => Some(self.w15_reverb(args)),
            "hypermedia.acoustics.synthesize_oscillator" => Some(self.w15_osc(args)),
            "hypermedia.acoustics.measure_ebu_lufs" => Some(self.w15_lufs(args)),
            "hypermedia.acoustics.encode_wav_pcm16" => Some(self.w15_encode_audio(args, false)),
            "hypermedia.acoustics.encode_flac_lossless" => Some(self.w15_encode_audio(args, true)),
            "hypermedia.acoustics.encode_wav_float32" => Some(self.w15_encode_wav_f32(args)),
            "hypermedia.acoustics.compute_vbap_gains" => Some(self.w15_vbap(args)),
            "hypermedia.acoustics.compute_db_from_linear" => Some(self.w15_db_convert(args)),
            "hypermedia.acoustics.compute_maekawa_attenuation" => Some(self.w15_maekawa(args)),
            "hypermedia.acoustics.compute_hz_to_midi" => Some(self.w15_hz_midi(args)),
            "hypermedia.acoustics.compute_rt60_sabine" => Some(self.w15_sabine(args)),
            _ => None,
        }
    }

    fn w15_compress(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio", "threshold_db", "ratio", "makeup_db"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let th = opt_f64(args, "threshold_db", -18.0, -96.0, 0.0)?;
        let r = opt_f64(args, "ratio", 4.0, 1.0, 100.0)?;
        let mk = opt_f64(args, "makeup_db", 2.0, -24.0, 48.0)?;
        let proc = wb_audio_compress(&s, sr, th, r, mk);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("lufs".into(), Value::F64(lufs));
        let (h, d) = self.wb_commit_audio(sr, proc)?;
        finish(out, h, d)
    }

    fn w15_eq7(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let proc = wb_audio_eq7(&s, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("lufs".into(), Value::F64(lufs));
        let (h, d) = self.wb_commit_audio(sr, proc)?;
        finish(out, h, d)
    }

    fn w15_limit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio", "ceiling_db"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let ceil = opt_f64(args, "ceiling_db", -1.0, -36.0, 0.0)?;
        let proc = wb_audio_maximize(&s, sr, ceil);
        let peak = proc.iter().fold(0.0_f32, |m, &x| m.max(x.abs())) as f64;
        let mut out = BTreeMap::new();
        out.insert("peak_linear".into(), Value::F64(peak));
        let (h, d) = self.wb_commit_audio(sr, proc)?;
        finish(out, h, d)
    }

    fn w15_reverb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let proc = wb_audio_reverb(&s, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("lufs".into(), Value::F64(lufs));
        let (h, d) = self.wb_commit_audio(sr, proc)?;
        finish(out, h, d)
    }

    fn w15_osc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["freq_hz", "sample_rate_hz", "frames", "sawtooth"])?;
        let f = opt_f64(args, "freq_hz", 440.0, 20.0, 20_000.0)?;
        let sr = opt_i64(args, "sample_rate_hz", 48_000, 8_000, 192_000)? as u32;
        let n = opt_i64(args, "frames", 2048, 64, 192_000)? as usize;
        let saw = opt_bool(args, "sawtooth", false)?;
        let s = wb_audio_synth_osc(f, sr, n, saw);
        let mut out = BTreeMap::new();
        out.insert("frame_count".into(), Value::I64(s.len() as i64));
        let (h, d) = self.wb_commit_audio(sr, s)?;
        finish(out, h, d)
    }

    fn w15_lufs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 2048, 1000.0)?;
        let lufs = wb_audio_lufs(&s, sr);
        let (h, d) = self.wb_commit_cborld_q42("w15_lufs", "https://ns.civics.au/hypermedia/acoustics/lufs", &[("integrated_lufs", serde_json::json!(lufs))])?;
        let mut out = BTreeMap::new();
        out.insert("integrated_lufs".into(), Value::F64(lufs));
        finish(out, h, d)
    }

    fn w15_encode_audio(&mut self, args: &Args, flac: bool) -> Result<Value, String> {
        check_fields(args, &["audio"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let bytes = wb_audio_encode_container(&s, sr, flac);
        let ext = if flac { "flac" } else { "wav" };
        let mut out = BTreeMap::new();
        out.insert("bytes".into(), Value::I64(bytes.len() as i64));
        out.insert("sample_rate_hz".into(), Value::I64(sr as i64));
        let (h, d) = self.wb_store_binary("w15_aud", ext, ext, bytes)?;
        finish(out, h, d)
    }

    fn w15_encode_wav_f32(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["audio"])?;
        let (sr, s) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let data_bytes = (s.len() * 4) as u32;
        let mut wav = Vec::with_capacity(44 + data_bytes as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
        wav.extend_from_slice(&3u16.to_le_bytes()); // IEEE_FLOAT = 3
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&sr.to_le_bytes());
        wav.extend_from_slice(&(sr * 4).to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes()); // block align
        wav.extend_from_slice(&32u16.to_le_bytes()); // bits per sample
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_bytes.to_le_bytes());
        for sample in &s {
            wav.extend_from_slice(&sample.to_le_bytes());
        }
        let mut out = BTreeMap::new();
        out.insert("bytes".into(), Value::I64(wav.len() as i64));
        out.insert("format_tag".into(), Value::I64(3));
        let (h, d) = self.wb_store_binary("w15_wavf32", "wav", "wav", wav)?;
        finish(out, h, d)
    }

    fn w15_vbap(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["azimuth_deg"])?;
        let az = opt_f64(args, "azimuth_deg", 0.0, -180.0, 180.0)?;
        let rad = (az.clamp(-30.0, 30.0) + 30.0) * (PI / 120.0);
        let l = rad.cos();
        let r = rad.sin();
        let (h, d) = self.wb_commit_cborld_q42("w15_vbap", "https://ns.civics.au/hypermedia/acoustics/vbap", &[("left", serde_json::json!(l)), ("right", serde_json::json!(r))])?;
        let mut out = BTreeMap::new();
        out.insert("gain_left".into(), Value::F64(l));
        out.insert("gain_right".into(), Value::F64(r));
        finish(out, h, d)
    }

    fn w15_db_convert(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["amplitude"])?;
        let a = opt_f64(args, "amplitude", 0.5, 1e-9, 1.0e6)?;
        let db = 20.0 * a.log10();
        let (h, d) = self.wb_commit_cborld_q42("w15_db", "https://ns.civics.au/hypermedia/acoustics/db", &[("dbfs", serde_json::json!(db))])?;
        let mut out = BTreeMap::new();
        out.insert("dbfs".into(), Value::F64(db));
        finish(out, h, d)
    }

    fn w15_maekawa(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["path_diff_m", "freq_hz"])?;
        let delta = opt_f64(args, "path_diff_m", 0.8, 0.0, 1000.0)?;
        let freq = opt_f64(args, "freq_hz", 1000.0, 20.0, 20_000.0)?;
        let n = 2.0 * delta / (343.0 / freq);
        let atten = 10.0 * (3.0 + 20.0 * n).log10();
        let (h, d) = self.wb_commit_cborld_q42("w15_maek", "https://ns.civics.au/hypermedia/acoustics/maekawa", &[("atten_db", serde_json::json!(atten))])?;
        let mut out = BTreeMap::new();
        out.insert("fresnel_number".into(), Value::F64(n));
        out.insert("attenuation_db".into(), Value::F64(atten));
        finish(out, h, d)
    }

    fn w15_hz_midi(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["freq_hz", "label"])?;
        let f = opt_f64(args, "freq_hz", 440.0, 8.0, 20_000.0)?;
        let _lbl = opt_str(args, "label", "A4")?;
        let midi = 69.0 + 12.0 * (f / 440.0).log2();
        let (h, d) = self.wb_commit_cborld_q42("w15_midi", "https://ns.civics.au/hypermedia/acoustics/midi", &[("midi_note", serde_json::json!(midi))])?;
        let mut out = BTreeMap::new();
        out.insert("midi_note".into(), Value::F64(midi));
        finish(out, h, d)
    }

    fn w15_sabine(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["volume_m3", "surface_area_m2", "absorption"])?;
        let v = opt_f64(args, "volume_m3", 250.0, 1.0, 1.0e7)?;
        let s = opt_f64(args, "surface_area_m2", 240.0, 1.0, 1.0e6)?;
        let alpha = opt_f64(args, "absorption", 0.25, 0.01, 1.0)?;
        let rt60 = 0.161 * v / (s * alpha);
        let (h, d) = self.wb_commit_cborld_q42("w15_rt60", "https://ns.civics.au/hypermedia/acoustics/rt60", &[("rt60_s", serde_json::json!(rt60))])?;
        let mut out = BTreeMap::new();
        out.insert("rt60_s".into(), Value::F64(rt60));
        finish(out, h, d)
    }
}
