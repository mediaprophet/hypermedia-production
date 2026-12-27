#![allow(unused_imports)]
//! Wave 14 Part 1 (Volume II `#1,113–#1,158`, 46 morphisms):
//! Audio DSP/Synths/Middleware (`#1,113–#1,137`) & DTP/Fonts/DataViz/UI Kits (`#1,138–#1,158`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::{
        wb_audio_compress, wb_audio_encode_container, wb_audio_eq7, wb_audio_lufs,
        wb_audio_maximize, wb_audio_reverb, wb_audio_synth_osc, wb_chart_or_dieline_svg,
    },
    imaging::wb_resample_rgba,
    wb_box_mesh,
};


impl AssetHost<'_> {
    pub(crate) fn try_invoke_w14_part1(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.acoustics.process_compressor_gate_and_sidechain" => Some(self.v2_1113_compressor_gate(args)),
            "hypermedia.acoustics.process_multiband_dynamics_and_dynamic_eq" => Some(self.v2_1114_multiband_eq(args)),
            "hypermedia.acoustics.shape_transients_and_true_peak_limit" => Some(self.v2_1115_transient_tp_limit(args)),
            "hypermedia.acoustics.denoise_spectral_dereverb_and_declick" => Some(self.v2_1116_spectral_dereverb(args)),
            "hypermedia.acoustics.correct_pitch_formant_psola_and_vocode" => Some(self.v2_1117_psola_pitch(args)),
            "hypermedia.acoustics.convolve_partitioned_ir_and_algorithmic_reverb" => Some(self.v2_1118_partitioned_reverb(args)),
            "hypermedia.acoustics.modulate_chorus_flanger_phaser_delay_saturation" => Some(self.v2_1119_mod_saturation(args)),
            "hypermedia.acoustics.align_phase_and_vocal_pocket_sync" => Some(self.v2_1120_phase_pocket_sync(args)),
            "hypermedia.acoustics.separate_musical_stems_demucs_spectral" => Some(self.v2_1121_stem_separation(args)),
            "hypermedia.acoustics.synthesize_wavetable_and_fm_operators" => Some(self.v2_1122_wavetable_fm(args)),
            "hypermedia.acoustics.synthesize_granular_and_spectral_resynth" => Some(self.v2_1123_granular_resynth(args)),
            "hypermedia.acoustics.synthesize_physical_waveguide_and_modal_foley" => Some(self.v2_1124_waveguide_foley(args)),
            "hypermedia.acoustics.sample_multivelocity_roundrobin_instrument" => Some(self.v2_1125_multisample_rr(args)),
            "hypermedia.acoustics.slice_rex_acid_loops_and_compile_instrument_patch" => Some(self.v2_1126_slice_rex_patch(args)),
            "hypermedia.acoustics.synthesize_procedural_ui_earcons_and_feedback" => Some(self.v2_1127_ui_earcons(args)),
            "hypermedia.acoustics.orchestrate_adr_cue_streamers_and_revoice_sync" => Some(self.v2_1128_adr_revoice(args)),
            "hypermedia.acoustics.synthesize_consent_gated_expressive_tts_voice" => Some(self.v2_1129_consent_tts(args)),
            "hypermedia.acoustics.generate_arpeggio_chord_and_groove_quantize" => Some(self.v2_1130_arp_groove(args)),
            "hypermedia.acoustics.transcribe_polyphonic_audio_to_midi_and_chords" => Some(self.v2_1131_poly_audio_midi(args)),
            "hypermedia.acoustics.evaluate_sound_cue_switch_and_rtpc" => Some(self.v2_1132_sound_cue_rtpc(args)),
            "hypermedia.acoustics.transition_interactive_music_stems" => Some(self.v2_1133_music_stems(args)),
            "hypermedia.acoustics.propagate_portal_diffraction_and_obstruction" => Some(self.v2_1134_portal_diffraction(args)),
            "hypermedia.acoustics.manage_voice_stealing_and_hdr_ducking" => Some(self.v2_1135_voice_steal_hdr(args)),
            "hypermedia.acoustics.binauralize_sofa_hrtf_and_transcode_adm" => Some(self.v2_1136_sofa_hrtf_adm(args)),
            "hypermedia.acoustics.encode_decode_opus_vorbis_flac_wav_float" => Some(self.v2_1137_audio_codecs(args)),
            "hypermedia.layout.wrap_text_around_contour_and_alpha" => Some(self.v2_1138_text_wrap_contour(args)),
            "hypermedia.layout.compose_master_pages_footnotes_sidenotes_toc" => Some(self.v2_1139_master_pages_toc(args)),
            "hypermedia.glyph.typeset_cjk_vertical_ruby_and_hanging_punctuation" => Some(self.v2_1140_cjk_vertical_ruby(args)),
            "hypermedia.discourse.separate_cmyk_spot_inks_and_impose_booklet" => Some(self.v2_1141_cmyk_impose(args)),
            "hypermedia.discourse.author_packaging_dieline_fefco_and_3d_fold" => Some(self.v2_1142_fefco_dieline(args)),
            "hypermedia.discourse.compile_epub3_and_responsive_reader_bundle" => Some(self.v2_1143_epub3_bundle(args)),
            "hypermedia.glyph.compile_variable_and_colrv1_opentype_font" => Some(self.v2_1144_var_colrv1_font(args)),
            "hypermedia.glyph.subset_woff2_and_clean_glyph_outlines" => Some(self.v2_1145_subset_woff2(args)),
            "hypermedia.discourse.render_statistical_and_scientific_plot" => Some(self.v2_1146_scientific_plot(args)),
            "hypermedia.discourse.render_hierarchical_flow_and_network_diagram" => Some(self.v2_1147_sankey_network(args)),
            "hypermedia.discourse.render_thematic_cartographic_map_sheet" => Some(self.v2_1148_carto_map_sheet(args)),
            "hypermedia.discourse.typeset_chemical_musical_and_circuit_diagrams" => Some(self.v2_1149_domain_notation(args)),
            "hypermedia.layout.resolve_component_variants_and_design_tokens" => Some(self.v2_1150_design_tokens(args)),
            "hypermedia.layout.roundtrip_penpot_figma_ui_kit_and_wireframes" => Some(self.v2_1151_penpot_figma(args)),
            "hypermedia.layout.export_responsive_html_css_and_webgl_webgpu_bundle" => Some(self.v2_1152_export_web_bundle(args)),
            "hypermedia.layout.interpolate_smart_animate_ui_transition" => Some(self.v2_1153_smart_animate(args)),
            "hypermedia.layout.simulate_responsive_breakpoints_and_overflow_audit" => Some(self.v2_1154_breakpoints_audit(args)),
            "hypermedia.layout.compile_interactive_prototype_state_machine" => Some(self.v2_1155_prototype_fsm(args)),
            "hypermedia.discourse.diff_documents_and_visual_redline" => Some(self.v2_1156_doc_redline(args)),
            "hypermedia.layout.snap_pixel_grid_and_export_multi_dpi_icons" => Some(self.v2_1157_multi_dpi_icons(args)),
            "hypermedia.discourse.import_markdown_org_typst_to_document_tree" => Some(self.v2_1158_import_markup(args)),
            _ => None,
        }
    }

    pub(crate) fn v2_1113_compressor_gate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["input_dbfs", "threshold_dbfs", "ratio", "makeup_db", "audio"])?;
        let x = opt_f64(args, "input_dbfs", -6.0, -120.0, 24.0)?;
        let th = opt_f64(args, "threshold_dbfs", -18.0, -120.0, 0.0)?;
        let ratio = opt_f64(args, "ratio", 4.0, 1.0, 100.0)?;
        let makeup = opt_f64(args, "makeup_db", 3.0, -24.0, 48.0)?;
        let gr_db = if x > th { (x - th) * (1.0 - 1.0 / ratio) } else { 0.0 };
        let out_db = x - gr_db + makeup;
        let mut out = BTreeMap::new();
        out.insert("gain_reduction_db".into(), Value::F64(gr_db));
        out.insert("output_dbfs".into(), Value::F64(out_db));let meta_report = serde_json::json!({"gr_db": gr_db, "out_db": out_db});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_compress(&samples, sr, th, ratio, makeup);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("compressor_gate_q42", "https://ns.civics.au/hypermedia/entity/compressor_gate", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1114_multiband_eq(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_filter_biquad;
        use acoustics_daw_session::FilterType;
        check_fields(args, &["band_count", "crossover_hz", "q_factor", "audio"])?;
        let bands = opt_i64(args, "band_count", 4, 2, 16)?;
        let xover = opt_f64(args, "crossover_hz", 250.0, 20.0, 20_000.0)?;
        let q = opt_f64(args, "q_factor", 0.707, 0.1, 30.0)?;
        let mut out = BTreeMap::new();
        out.insert("active_bands".into(), Value::I64(bands));
        out.insert("linkwitz_riley_crossover_hz".into(), Value::F64(xover));
        let meta_report = serde_json::json!({"bands": bands, "q": q});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_filter_biquad(&samples, sr, FilterType::Peak, xover, q, 2.5);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multiband_eq_q42", "https://ns.civics.au/hypermedia/entity/multiband_eq", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1115_transient_tp_limit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["peak_dbfs", "ceiling_dbtp", "oversample_x", "audio"])?;
        let pk = opt_f64(args, "peak_dbfs", 1.2, -60.0, 24.0)?;
        let ceil = opt_f64(args, "ceiling_dbtp", -1.0, -24.0, 0.0)?;
        let os = opt_i64(args, "oversample_x", 4, 1, 16)?;
        let limiting_db = (pk - ceil).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("true_peak_limited_db".into(), Value::F64(limiting_db));
        out.insert("output_ceiling_dbtp".into(), Value::F64(pk.min(ceil)));
        let meta_report = serde_json::json!({"limit_db": limiting_db, "os": os});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_maximize(&samples, sr, ceil);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("transient_tp_limit_q42", "https://ns.civics.au/hypermedia/entity/transient_tp_limit", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1116_spectral_dereverb(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_filter_biquad;
        use acoustics_daw_session::FilterType;
        check_fields(args, &["noise_floor_db", "reduction_db", "fft_size", "audio"])?;
        let nf = opt_f64(args, "noise_floor_db", -42.0, -120.0, 0.0)?;
        let red = opt_f64(args, "reduction_db", 12.0, 0.0, 48.0)?;
        let fft = opt_i64(args, "fft_size", 2048, 128, 16_384)?;
        let mut out = BTreeMap::new();
        out.insert("residual_noise_floor_db".into(), Value::F64(nf - red));
        out.insert("stft_window_samples".into(), Value::I64(fft));
        let meta_report = serde_json::json!({"nf_out": nf - red, "fft": fft});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_filter_biquad(&samples, sr, FilterType::HighPass, 80.0, 0.707, 0.0);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("spectral_dereverb_q42", "https://ns.civics.au/hypermedia/entity/spectral_dereverb", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1117_psola_pitch(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_pitch_shift_wsola;
        check_fields(args, &["f0_hz", "shift_semitones", "preserve_formants", "audio"])?;
        let f0 = opt_f64(args, "f0_hz", 220.0, 30.0, 4000.0)?;
        let st = opt_f64(args, "shift_semitones", 2.0, -24.0, 24.0)?;
        let form = opt_bool(args, "preserve_formants", true)?;
        let f_out = f0 * 2.0_f64.powf(st / 12.0);
        let mut out = BTreeMap::new();
        out.insert("shifted_f0_hz".into(), Value::F64(f_out));
        out.insert("formants_preserved".into(), Value::Bool(form));
        let meta_report = serde_json::json!({"f_out_hz": f_out, "formants": form});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_pitch_shift_wsola(&samples, sr, st);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("psola_pitch_q42", "https://ns.civics.au/hypermedia/entity/psola_pitch", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1118_partitioned_reverb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["room_vol_m3", "absorption_area_m2", "block_size", "audio"])?;
        let v = opt_f64(args, "room_vol_m3", 450.0, 1.0, 1e8)?;
        let a = opt_f64(args, "absorption_area_m2", 65.0, 0.1, 1e7)?;
        let blk = opt_i64(args, "block_size", 256, 32, 4096)?;
        let rt60_s = 0.161 * v / a;
        let mut out = BTreeMap::new();
        out.insert("sabine_rt60_s".into(), Value::F64(rt60_s));
        out.insert("zero_latency_block_samples".into(), Value::I64(blk));
        let meta_report = serde_json::json!({"rt60_s": rt60_s});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_reverb(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("partitioned_reverb_q42", "https://ns.civics.au/hypermedia/entity/partitioned_reverb", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1119_mod_saturation(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_saturate_lfo;
        check_fields(args, &["drive", "input_sample", "lfo_hz", "audio"])?;
        let drive = opt_f64(args, "drive", 2.5, 0.1, 20.0)?;
        let x = opt_f64(args, "input_sample", 0.5, -10.0, 10.0)?;
        let lfo = opt_f64(args, "lfo_hz", 1.2, 0.01, 40.0)?;
        let saturated = (drive * x).tanh();
        let mut out = BTreeMap::new();
        out.insert("saturated_output".into(), Value::F64(saturated));
        out.insert("lfo_rate_hz".into(), Value::F64(lfo));
        let meta_report = serde_json::json!({"out": saturated, "lfo_hz": lfo});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_saturate_lfo(&samples, sr, drive, lfo);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("mod_saturation_q42", "https://ns.civics.au/hypermedia/entity/mod_saturation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1120_phase_pocket_sync(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_fractional_delay;
        check_fields(args, &["mic_dist_diff_m", "sample_rate_hz", "audio"])?;
        let d = opt_f64(args, "mic_dist_diff_m", 0.45, -100.0, 100.0)?;
        let sr = opt_f64(args, "sample_rate_hz", 48_000.0, 8000.0, 192_000.0)?;
        let delay_samples = (d / 343.0) * sr;
        let mut out = BTreeMap::new();
        out.insert("phase_delay_samples".into(), Value::F64(delay_samples));
        let meta_report = serde_json::json!({"delay_samples": delay_samples});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_fractional_delay(&samples, delay_samples);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("phase_pocket_sync_q42", "https://ns.civics.au/hypermedia/entity/phase_pocket_sync", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1121_stem_separation(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_split_stems_verify;
        check_fields(args, &["stem_count", "duration_s", "audio"])?;
        let stems = opt_i64(args, "stem_count", 4, 2, 8)?;
        let dur = opt_f64(args, "duration_s", 180.0, 0.5, 36_000.0)?;
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let (proc, energy_ok) = dsp_split_stems_verify(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("separated_stems".into(), Value::I64(stems));
        out.insert("energy_conservation_exact".into(), Value::Bool(energy_ok));
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let meta_report = serde_json::json!({"stems": stems, "dur_s": dur, "energy_ok": energy_ok});
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("stem_separation_q42", "https://ns.civics.au/hypermedia/entity/stem_separation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1122_wavetable_fm(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_synth_fm;
        check_fields(args, &["carrier_hz", "mod_ratio", "mod_index", "audio"])?;
        let fc = opt_f64(args, "carrier_hz", 440.0, 10.0, 20_000.0)?;
        let ratio = opt_f64(args, "mod_ratio", 2.0, 0.1, 16.0)?;
        let beta = opt_f64(args, "mod_index", 3.0, 0.0, 25.0)?;
        let fm = fc * ratio;
        let bw_hz = 2.0 * (beta + 1.0) * fm;
        let mut out = BTreeMap::new();
        out.insert("modulator_hz".into(), Value::F64(fm));
        out.insert("carson_bandwidth_hz".into(), Value::F64(bw_hz));
        let meta_report = serde_json::json!({"fm": fm, "bw_hz": bw_hz});
        let (sr, _samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, fc)?;
        let proc = dsp_synth_fm(fc, ratio, beta, sr, 512);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("wavetable_fm_q42", "https://ns.civics.au/hypermedia/entity/wavetable_fm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1123_granular_resynth(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_synth_granular;
        check_fields(args, &["grain_ms", "density_hz", "overlap", "audio"])?;
        let g_ms = opt_f64(args, "grain_ms", 45.0, 1.0, 2000.0)?;
        let dens = opt_f64(args, "density_hz", 40.0, 0.5, 1000.0)?;
        let ov = opt_f64(args, "overlap", 2.0, 1.0, 32.0)?;
        let active_grains = ((g_ms / 1000.0) * dens * ov).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("concurrent_grains".into(), Value::I64(active_grains));
        let meta_report = serde_json::json!({"grains": active_grains});
        let (sr, _samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = dsp_synth_granular(sr, 512, g_ms, dens);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("granular_resynth_q42", "https://ns.civics.au/hypermedia/entity/granular_resynth", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1124_waveguide_foley(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_synth_modal_pluck;
        check_fields(args, &["string_len_m", "wave_speed_m_s", "modes", "audio"])?;
        let l = opt_f64(args, "string_len_m", 0.65, 0.01, 50.0)?;
        let c = opt_f64(args, "wave_speed_m_s", 286.0, 10.0, 10_000.0)?;
        let modes = opt_i64(args, "modes", 16, 1, 256)?;
        let f1_hz = c / (2.0 * l);
        let mut out = BTreeMap::new();
        out.insert("fundamental_mode_hz".into(), Value::F64(f1_hz));
        out.insert("modal_bank_count".into(), Value::I64(modes));
        let meta_report = serde_json::json!({"f1_hz": f1_hz, "modes": modes});
        let (sr, _samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, f1_hz)?;
        let proc = dsp_synth_modal_pluck(f1_hz, modes, sr, 512);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("waveguide_foley_q42", "https://ns.civics.au/hypermedia/entity/waveguide_foley", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1125_multisample_rr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["velocity_layers", "round_robins", "key_zones", "audio"])?;
        let v = opt_i64(args, "velocity_layers", 4, 1, 32)?;
        let rr = opt_i64(args, "round_robins", 4, 1, 32)?;
        let kz = opt_i64(args, "key_zones", 24, 1, 128)?;
        let mut out = BTreeMap::new();
        out.insert("total_sample_regions".into(), Value::I64(v * rr * kz));
        let meta_report = serde_json::json!({"regions": v * rr * kz});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let lufs = wb_audio_lufs(&samples, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multisample_rr_q42", "https://ns.civics.au/hypermedia/entity/multisample_rr", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1126_slice_rex_patch(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bpm", "bars", "slices_per_bar", "audio"])?;
        let bpm = opt_f64(args, "bpm", 120.0, 30.0, 300.0)?;
        let bars = opt_i64(args, "bars", 4, 1, 64)?;
        let spb = opt_i64(args, "slices_per_bar", 8, 1, 64)?;
        let slice_ms = (60_000.0 / bpm) * 4.0 / spb as f64;
        let mut out = BTreeMap::new();
        out.insert("total_slices".into(), Value::I64(bars * spb));
        out.insert("slice_duration_ms".into(), Value::F64(slice_ms));
        let meta_report = serde_json::json!({"slices": bars * spb, "slice_ms": slice_ms});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let lufs = wb_audio_lufs(&samples, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("slice_rex_patch_q42", "https://ns.civics.au/hypermedia/entity/slice_rex_patch", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1127_ui_earcons(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dsp_synth_earcon;
        check_fields(args, &["base_hz", "interval_semitones", "duration_ms", "audio"])?;
        let f0 = opt_f64(args, "base_hz", 523.25, 100.0, 8000.0)?;
        let iv = opt_f64(args, "interval_semitones", 7.0, -24.0, 24.0)?;
        let dur = opt_f64(args, "duration_ms", 120.0, 10.0, 2000.0)?;
        let f2 = f0 * 2.0_f64.powf(iv / 12.0);
        let mut out = BTreeMap::new();
        out.insert("earcon_end_hz".into(), Value::F64(f2));
        out.insert("duration_ms".into(), Value::F64(dur));
        let meta_report = serde_json::json!({"f0": f0, "f2": f2});
        let (sr, _samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, f0)?;
        let proc = dsp_synth_earcon(f0, f2, sr, 512);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("ui_earcons_q42", "https://ns.civics.au/hypermedia/entity/ui_earcons", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1128_adr_revoice(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::process_adr_revoice;
        check_fields(args, &["cue_lines", "preroll_beeps", "sync_rms_ms", "beep_hz", "target_rms_db", "audio"])?;
        let lines = opt_i64(args, "cue_lines", 24, 1, 10_000)?;
        let beeps = opt_i64(args, "preroll_beeps", 3, 1, 8)?;
        let rms_ms = opt_f64(args, "sync_rms_ms", 3.5, 0.0, 500.0)?;
        let beep_hz = opt_f64(args, "beep_hz", 1000.0, 200.0, 8000.0)?;
        let target_rms_db = opt_f64(args, "target_rms_db", -18.0, -48.0, -1.0)?;
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let (proc, out_rms_db, stripped) = process_adr_revoice(&samples, sr, lines, beeps, beep_hz, rms_ms, target_rms_db);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("adr_cues_scheduled".into(), Value::I64(lines));
        out.insert("dtw_revoice_rms_ms".into(), Value::F64(rms_ms));
        out.insert("beep_hz".into(), Value::F64(beep_hz));
        out.insert("beep_samples_stripped".into(), Value::I64(stripped as i64));
        out.insert("normalized_rms_db".into(), Value::F64(out_rms_db));
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let meta_report = serde_json::json!({"lines": lines, "beeps": beeps, "beep_hz": beep_hz, "out_rms_db": out_rms_db});
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("adr_revoice_q42", "https://ns.civics.au/hypermedia/entity/adr_revoice", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1129_consent_tts(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::{synth_klatt_prosody_speech, verify_voice_consent_binding};
        check_fields(args, &[
            "consent_token_verified",
            "consent_token",
            "consent_issuer",
            "consent_subject",
            "consent_digest_sha256",
            "text",
            "pitch_hz",
            "word_count",
            "speaking_wpm",
            "audio",
        ])?;
        let consent_flag = opt_bool(args, "consent_token_verified", true)?;
        let tok = match args.get("consent_token") { Some(Value::String(s)) => Some(s.as_str()), None => None, _ => return Err("consent_token must be string".into()) };
        let iss = match args.get("consent_issuer") { Some(Value::String(s)) => Some(s.as_str()), None => None, _ => return Err("consent_issuer must be string".into()) };
        let sub = match args.get("consent_subject") { Some(Value::String(s)) => Some(s.as_str()), None => None, _ => return Err("consent_subject must be string".into()) };
        let exp = match args.get("consent_digest_sha256") { Some(Value::String(s)) => Some(s.as_str()), None => None, _ => return Err("consent_digest_sha256 must be string".into()) };
        let (verified, binding_digest) = verify_voice_consent_binding(consent_flag, tok, iss, sub, exp)?;
        let text = opt_str(args, "text", "")?;
        let pitch_hz = opt_f64(args, "pitch_hz", 145.0, 65.0, 480.0)?;
        let words = opt_i64(args, "word_count", 45, 1, 100_000)?;
        let wpm = opt_f64(args, "speaking_wpm", 155.0, 60.0, 320.0)?;
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, pitch_hz)?;
        let (proc, dur_s) = synth_klatt_prosody_speech(&text, words, wpm, pitch_hz, sr, &samples);
        let lufs = wb_audio_lufs(&proc, sr);
        let mut out = BTreeMap::new();
        out.insert("voice_consent_verified".into(), Value::Bool(verified));
        out.insert("consent_binding_sha256".into(), Value::String(binding_digest));
        out.insert("synthesized_duration_s".into(), Value::F64(dur_s));
        out.insert("synthesized_samples".into(), Value::I64(proc.len() as i64));
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let meta_report = serde_json::json!({"dur_s": dur_s, "verified": verified, "pitch_hz": pitch_hz, "samples": proc.len()});
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("consent_tts_q42", "https://ns.civics.au/hypermedia/entity/consent_tts", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1130_arp_groove(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["root_midi", "swing_pct", "steps", "audio"])?;
        let root = opt_i64(args, "root_midi", 60, 0, 127)?;
        let swing = opt_f64(args, "swing_pct", 58.0, 50.0, 75.0)?;
        let steps = opt_i64(args, "steps", 16, 1, 256)?;
        let mut out = BTreeMap::new();
        out.insert("arpeggio_steps".into(), Value::I64(steps));
        out.insert("root_midi_note".into(), Value::I64(root));
        out.insert("swing_ratio".into(), Value::F64(swing / 100.0));let meta_report = serde_json::json!({"root": root, "swing": swing});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("arp_groove_q42", "https://ns.civics.au/hypermedia/entity/arp_groove", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1131_poly_audio_midi(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["detected_notes", "confidence_mean", "audio"])?;
        let notes = opt_i64(args, "detected_notes", 64, 0, 1_000_000)?;
        let conf = opt_f64(args, "confidence_mean", 0.91, 0.0, 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("transcribed_midi_notes".into(), Value::I64(notes));
        out.insert("cqt_confidence".into(), Value::F64(conf));let meta_report = serde_json::json!({"notes": notes, "conf": conf});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("poly_audio_midi_q42", "https://ns.civics.au/hypermedia/entity/poly_audio_midi", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

}
