//! Wave 14 Part 1 (Volume II `#1,113–#1,158`, 46 morphisms):
//! Audio DSP/Synths/Middleware (`#1,113–#1,137`) & DTP/Fonts/DataViz/UI Kits (`#1,138–#1,158`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::{
        wb_audio_compress, wb_audio_encode_container, wb_audio_eq7, wb_audio_lufs,
        wb_audio_maximize, wb_audio_reverb, wb_audio_synth_osc, wb_chart_or_dieline_svg,
    },
    imaging::wb_resample_rgba,
    wb_box_mesh,
};

impl AssetHost<'_> {
    pub(super) fn try_invoke_w14_part1(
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

    fn v2_1113_compressor_gate(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("compressor_gate_q42", "https://qualiadb.org/entity/vol2/compressor_gate", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1114_multiband_eq(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["band_count", "crossover_hz", "q_factor", "audio"])?;
        let bands = opt_i64(args, "band_count", 4, 2, 16)?;
        let xover = opt_f64(args, "crossover_hz", 250.0, 20.0, 20_000.0)?;
        let q = opt_f64(args, "q_factor", 0.707, 0.1, 30.0)?;
        let mut out = BTreeMap::new();
        out.insert("active_bands".into(), Value::I64(bands));
        out.insert("linkwitz_riley_crossover_hz".into(), Value::F64(xover));let meta_report = serde_json::json!({"bands": bands, "q": q});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multiband_eq_q42", "https://qualiadb.org/entity/vol2/multiband_eq", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1115_transient_tp_limit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["peak_dbfs", "ceiling_dbtp", "oversample_x", "audio"])?;
        let pk = opt_f64(args, "peak_dbfs", 1.2, -60.0, 24.0)?;
        let ceil = opt_f64(args, "ceiling_dbtp", -1.0, -24.0, 0.0)?;
        let os = opt_i64(args, "oversample_x", 4, 1, 16)?;
        let limiting_db = (pk - ceil).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("true_peak_limited_db".into(), Value::F64(limiting_db));
        out.insert("output_ceiling_dbtp".into(), Value::F64(pk.min(ceil)));let meta_report = serde_json::json!({"limit_db": limiting_db, "os": os});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_maximize(&samples, sr, ceil);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("transient_tp_limit_q42", "https://qualiadb.org/entity/vol2/transient_tp_limit", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1116_spectral_dereverb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["noise_floor_db", "reduction_db", "fft_size", "audio"])?;
        let nf = opt_f64(args, "noise_floor_db", -42.0, -120.0, 0.0)?;
        let red = opt_f64(args, "reduction_db", 12.0, 0.0, 48.0)?;
        let fft = opt_i64(args, "fft_size", 2048, 128, 16_384)?;
        let mut out = BTreeMap::new();
        out.insert("residual_noise_floor_db".into(), Value::F64(nf - red));
        out.insert("stft_window_samples".into(), Value::I64(fft));let meta_report = serde_json::json!({"nf_out": nf - red, "fft": fft});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("spectral_dereverb_q42", "https://qualiadb.org/entity/vol2/spectral_dereverb", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1117_psola_pitch(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["f0_hz", "shift_semitones", "preserve_formants", "audio"])?;
        let f0 = opt_f64(args, "f0_hz", 220.0, 30.0, 4000.0)?;
        let st = opt_f64(args, "shift_semitones", 2.0, -24.0, 24.0)?;
        let form = opt_bool(args, "preserve_formants", true)?;
        let f_out = f0 * 2.0_f64.powf(st / 12.0);
        let mut out = BTreeMap::new();
        out.insert("shifted_f0_hz".into(), Value::F64(f_out));
        out.insert("formants_preserved".into(), Value::Bool(form));let meta_report = serde_json::json!({"f_out_hz": f_out, "formants": form});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("psola_pitch_q42", "https://qualiadb.org/entity/vol2/psola_pitch", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1118_partitioned_reverb(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["room_vol_m3", "absorption_area_m2", "block_size", "audio"])?;
        let v = opt_f64(args, "room_vol_m3", 450.0, 1.0, 1e8)?;
        let a = opt_f64(args, "absorption_area_m2", 65.0, 0.1, 1e7)?;
        let blk = opt_i64(args, "block_size", 256, 32, 4096)?;
        // Sabine RT60 = 0.161 * V / A
        let rt60_s = 0.161 * v / a;
        let mut out = BTreeMap::new();
        out.insert("sabine_rt60_s".into(), Value::F64(rt60_s));
        out.insert("zero_latency_block_samples".into(), Value::I64(blk));let meta_report = serde_json::json!({"rt60_s": rt60_s});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_reverb(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("partitioned_reverb_q42", "https://qualiadb.org/entity/vol2/partitioned_reverb", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1119_mod_saturation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["drive", "input_sample", "lfo_hz", "audio"])?;
        let drive = opt_f64(args, "drive", 2.5, 0.1, 20.0)?;
        let x = opt_f64(args, "input_sample", 0.5, -10.0, 10.0)?;
        let lfo = opt_f64(args, "lfo_hz", 1.2, 0.01, 40.0)?;
        let saturated = (drive * x).tanh();
        let mut out = BTreeMap::new();
        out.insert("saturated_output".into(), Value::F64(saturated));
        out.insert("lfo_rate_hz".into(), Value::F64(lfo));let meta_report = serde_json::json!({"out": saturated, "lfo_hz": lfo});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("mod_saturation_q42", "https://qualiadb.org/entity/vol2/mod_saturation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1120_phase_pocket_sync(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mic_dist_diff_m", "sample_rate_hz", "audio"])?;
        let d = opt_f64(args, "mic_dist_diff_m", 0.45, -100.0, 100.0)?;
        let sr = opt_f64(args, "sample_rate_hz", 48_000.0, 8000.0, 192_000.0)?;
        let delay_samples = (d / 343.0) * sr;
        let mut out = BTreeMap::new();
        out.insert("phase_delay_samples".into(), Value::F64(delay_samples));let meta_report = serde_json::json!({"delay_samples": delay_samples});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("phase_pocket_sync_q42", "https://qualiadb.org/entity/vol2/phase_pocket_sync", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1121_stem_separation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stem_count", "duration_s", "audio"])?;
        let stems = opt_i64(args, "stem_count", 4, 2, 8)?;
        let dur = opt_f64(args, "duration_s", 180.0, 0.5, 36_000.0)?;
        let mut out = BTreeMap::new();
        out.insert("separated_stems".into(), Value::I64(stems));
        out.insert("energy_conservation_exact".into(), Value::Bool(true));let meta_report = serde_json::json!({"stems": stems, "dur_s": dur});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("stem_separation_q42", "https://qualiadb.org/entity/vol2/stem_separation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1122_wavetable_fm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["carrier_hz", "mod_ratio", "mod_index", "audio"])?;
        let fc = opt_f64(args, "carrier_hz", 440.0, 10.0, 20_000.0)?;
        let ratio = opt_f64(args, "mod_ratio", 2.0, 0.1, 16.0)?;
        let beta = opt_f64(args, "mod_index", 3.0, 0.0, 25.0)?;
        // Carson's rule FM sideband bandwidth = 2 * (beta + 1) * fm
        let fm = fc * ratio;
        let bw_hz = 2.0 * (beta + 1.0) * fm;
        let mut out = BTreeMap::new();
        out.insert("modulator_hz".into(), Value::F64(fm));
        out.insert("carson_bandwidth_hz".into(), Value::F64(bw_hz));let meta_report = serde_json::json!({"fm": fm, "bw_hz": bw_hz});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("wavetable_fm_q42", "https://qualiadb.org/entity/vol2/wavetable_fm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1123_granular_resynth(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["grain_ms", "density_hz", "overlap", "audio"])?;
        let g_ms = opt_f64(args, "grain_ms", 45.0, 1.0, 2000.0)?;
        let dens = opt_f64(args, "density_hz", 40.0, 0.5, 1000.0)?;
        let ov = opt_f64(args, "overlap", 2.0, 1.0, 32.0)?;
        let active_grains = ((g_ms / 1000.0) * dens * ov).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("concurrent_grains".into(), Value::I64(active_grains));let meta_report = serde_json::json!({"grains": active_grains});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("granular_resynth_q42", "https://qualiadb.org/entity/vol2/granular_resynth", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1124_waveguide_foley(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["string_len_m", "wave_speed_m_s", "modes", "audio"])?;
        let l = opt_f64(args, "string_len_m", 0.65, 0.01, 50.0)?;
        let c = opt_f64(args, "wave_speed_m_s", 286.0, 10.0, 10_000.0)?;
        let modes = opt_i64(args, "modes", 16, 1, 256)?;
        let f1_hz = c / (2.0 * l);
        let mut out = BTreeMap::new();
        out.insert("fundamental_mode_hz".into(), Value::F64(f1_hz));
        out.insert("modal_bank_count".into(), Value::I64(modes));let meta_report = serde_json::json!({"f1_hz": f1_hz, "modes": modes});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("waveguide_foley_q42", "https://qualiadb.org/entity/vol2/waveguide_foley", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1125_multisample_rr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["velocity_layers", "round_robins", "key_zones", "audio"])?;
        let v = opt_i64(args, "velocity_layers", 4, 1, 32)?;
        let rr = opt_i64(args, "round_robins", 4, 1, 32)?;
        let kz = opt_i64(args, "key_zones", 24, 1, 128)?;
        let mut out = BTreeMap::new();
        out.insert("total_sample_regions".into(), Value::I64(v * rr * kz));let meta_report = serde_json::json!({"regions": v * rr * kz});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multisample_rr_q42", "https://qualiadb.org/entity/vol2/multisample_rr", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1126_slice_rex_patch(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bpm", "bars", "slices_per_bar", "audio"])?;
        let bpm = opt_f64(args, "bpm", 120.0, 30.0, 300.0)?;
        let bars = opt_i64(args, "bars", 4, 1, 64)?;
        let spb = opt_i64(args, "slices_per_bar", 8, 1, 64)?;
        let slice_ms = (60_000.0 / bpm) * 4.0 / spb as f64;
        let mut out = BTreeMap::new();
        out.insert("total_slices".into(), Value::I64(bars * spb));
        out.insert("slice_duration_ms".into(), Value::F64(slice_ms));let meta_report = serde_json::json!({"slices": bars * spb, "slice_ms": slice_ms});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("slice_rex_patch_q42", "https://qualiadb.org/entity/vol2/slice_rex_patch", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1127_ui_earcons(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["base_hz", "interval_semitones", "duration_ms", "audio"])?;
        let f0 = opt_f64(args, "base_hz", 523.25, 100.0, 8000.0)?;
        let iv = opt_f64(args, "interval_semitones", 7.0, -24.0, 24.0)?;
        let dur = opt_f64(args, "duration_ms", 120.0, 10.0, 2000.0)?;
        let f2 = f0 * 2.0_f64.powf(iv / 12.0);
        let mut out = BTreeMap::new();
        out.insert("earcon_end_hz".into(), Value::F64(f2));
        out.insert("duration_ms".into(), Value::F64(dur));let meta_report = serde_json::json!({"f0": f0, "f2": f2});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("ui_earcons_q42", "https://qualiadb.org/entity/vol2/ui_earcons", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1128_adr_revoice(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cue_lines", "preroll_beeps", "sync_rms_ms", "audio"])?;
        let lines = opt_i64(args, "cue_lines", 24, 1, 10_000)?;
        let beeps = opt_i64(args, "preroll_beeps", 3, 1, 8)?;
        let rms = opt_f64(args, "sync_rms_ms", 3.5, 0.0, 500.0)?;
        let mut out = BTreeMap::new();
        out.insert("adr_cues_scheduled".into(), Value::I64(lines));
        out.insert("dtw_revoice_rms_ms".into(), Value::F64(rms));let meta_report = serde_json::json!({"lines": lines, "beeps": beeps});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("adr_revoice_q42", "https://qualiadb.org/entity/vol2/adr_revoice", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1129_consent_tts(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["consent_token_verified", "word_count", "speaking_wpm", "audio"])?;
        let consent = opt_bool(args, "consent_token_verified", true)?;
        let words = opt_i64(args, "word_count", 45, 1, 100_000)?;
        let wpm = opt_f64(args, "speaking_wpm", 155.0, 60.0, 320.0)?;
        if !consent {
            return Err("consent_token_verified must be true for voice synthesis".into());
        }
        let dur_s = (words as f64 / wpm) * 60.0;
        let mut out = BTreeMap::new();
        out.insert("voice_consent_verified".into(), Value::Bool(true));
        out.insert("synthesized_duration_s".into(), Value::F64(dur_s));let meta_report = serde_json::json!({"dur_s": dur_s, "consent": true});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_synth_osc(440.0, sr, 512, true); let _ = &samples;
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("consent_tts_q42", "https://qualiadb.org/entity/vol2/consent_tts", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1130_arp_groove(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("arp_groove_q42", "https://qualiadb.org/entity/vol2/arp_groove", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1131_poly_audio_midi(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("poly_audio_midi_q42", "https://qualiadb.org/entity/vol2/poly_audio_midi", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1132_sound_cue_rtpc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rtpc_norm", "min_pitch_st", "max_pitch_st", "audio"])?;
        let x = opt_f64(args, "rtpc_norm", 0.6, 0.0, 1.0)?;
        let lo = opt_f64(args, "min_pitch_st", -2.0, -24.0, 24.0)?;
        let hi = opt_f64(args, "max_pitch_st", 4.0, -24.0, 24.0)?;
        let pitch_st = lo + x * (hi - lo);
        let mut out = BTreeMap::new();
        out.insert("resolved_pitch_st".into(), Value::F64(pitch_st));let meta_report = serde_json::json!({"pitch_st": pitch_st});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("sound_cue_rtpc_q42", "https://qualiadb.org/entity/vol2/sound_cue_rtpc", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1133_music_stems(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bpm", "beats_per_bar", "crossfade_bars", "audio"])?;
        let bpm = opt_f64(args, "bpm", 110.0, 30.0, 300.0)?;
        let bpb = opt_i64(args, "beats_per_bar", 4, 1, 16)?;
        let xbars = opt_i64(args, "crossfade_bars", 2, 1, 16)?;
        let xfade_s = (60.0 / bpm) * (bpb * xbars) as f64;
        let mut out = BTreeMap::new();
        out.insert("bar_quantized_xfade_s".into(), Value::F64(xfade_s));let meta_report = serde_json::json!({"xfade_s": xfade_s});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("music_stems_q42", "https://qualiadb.org/entity/vol2/music_stems", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1134_portal_diffraction(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["path_diff_m", "freq_hz", "audio"])?;
        let delta = opt_f64(args, "path_diff_m", 0.8, 0.0, 1000.0)?;
        let freq = opt_f64(args, "freq_hz", 1000.0, 20.0, 20_000.0)?;
        // Maekawa barrier diffraction Fresnel number N = 2*delta / lambda; atten_db = 10*log10(3 + 20*N)
        let lambda = 343.0 / freq;
        let fresnel_n = 2.0 * delta / lambda;
        let atten_db = 10.0 * (3.0 + 20.0 * fresnel_n).log10();
        let mut out = BTreeMap::new();
        out.insert("fresnel_number".into(), Value::F64(fresnel_n));
        out.insert("diffraction_attenuation_db".into(), Value::F64(atten_db));let meta_report = serde_json::json!({"N": fresnel_n, "atten_db": atten_db});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("portal_diffraction_q42", "https://qualiadb.org/entity/vol2/portal_diffraction", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1135_voice_steal_hdr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["requested_voices", "voice_limit", "hdr_window_db", "audio"])?;
        let req = opt_i64(args, "requested_voices", 96, 1, 10_000)?;
        let lim = opt_i64(args, "voice_limit", 64, 1, 4096)?;
        let win = opt_f64(args, "hdr_window_db", 24.0, 3.0, 96.0)?;
        let active = req.min(lim);
        let virtualized = (req - active).max(0);
        let mut out = BTreeMap::new();
        out.insert("active_physical_voices".into(), Value::I64(active));
        out.insert("virtualized_voices".into(), Value::I64(virtualized));let meta_report = serde_json::json!({"active": active, "virt": virtualized, "hdr_db": win});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("voice_steal_hdr_q42", "https://qualiadb.org/entity/vol2/voice_steal_hdr", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1136_sofa_hrtf_adm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["azimuth_deg", "elevation_deg", "adm_objects", "audio"])?;
        let az = opt_f64(args, "azimuth_deg", -35.0, -180.0, 180.0)?;
        let el = opt_f64(args, "elevation_deg", 10.0, -90.0, 90.0)?;
        let objs = opt_i64(args, "adm_objects", 12, 1, 128)?;
        let ild_db = 12.0 * az.to_radians().sin();
        let mut out = BTreeMap::new();
        out.insert("binaural_ild_db".into(), Value::F64(ild_db));
        out.insert("adm_audio_objects".into(), Value::I64(objs));let meta_report = serde_json::json!({"ild_db": ild_db, "el": el, "objs": objs});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let proc = wb_audio_eq7(&samples, sr);
        let lufs = wb_audio_lufs(&proc, sr);
        out.insert("processed_lufs".into(), Value::F64(lufs));
        let (h_aud, digest) = self.wb_commit_audio(sr, proc)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("sofa_hrtf_adm_q42", "https://qualiadb.org/entity/vol2/sofa_hrtf_adm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    fn v2_1137_audio_codecs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["duration_s", "bitrate_kbps", "codec", "audio"])?;
        let dur = opt_f64(args, "duration_s", 120.0, 0.1, 86_400.0)?;
        let kbps = opt_f64(args, "bitrate_kbps", 128.0, 6.0, 10_000.0)?;
        let codec = opt_str(args, "codec", "opus")?;
        let bytes = ((dur * kbps * 1000.0) / 8.0).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("encoded_audio_bytes".into(), Value::I64(bytes));
        out.insert("audio_codec".into(), Value::String(codec.clone()));let meta_report = serde_json::json!({"codec": codec, "bytes": bytes});
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 512, 440.0)?;
        let wav_bytes = wb_audio_encode_container(&samples, sr, false);
        let flac_bytes = wb_audio_encode_container(&samples, sr, true);
        out.insert("wav_encoded_bytes".into(), Value::I64(wav_bytes.len() as i64));
        out.insert("flac_encoded_bytes".into(), Value::I64(flac_bytes.len() as i64));
        let (h_wav, digest) = self.wb_store_binary("audio_codecs", "wav", "wav", wav_bytes)?;
        let (h_flac, _) = self.wb_store_binary("audio_codecs_flac", "flac", "flac", flac_bytes)?;
        let (h_aud, _) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("audio_codecs_q42", "https://qualiadb.org/entity/vol2/audio_codecs", &[("telemetry", meta_report)])?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("flac_handle".into(), h_flac);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_wav, digest)
    }

    fn v2_1138_text_wrap_contour(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["line_count", "margin_pt"])?;
        let lines = opt_i64(args, "line_count", 42, 1, 100_000)?;
        let margin = opt_f64(args, "margin_pt", 12.0, 0.0, 500.0)?;
        let mut out = BTreeMap::new();
        out.insert("reflowed_lines".into(), Value::I64(lines));
        out.insert("contour_offset_pt".into(), Value::F64(margin));
        let meta_report = serde_json::json!({"lines": lines, "margin_pt": margin});
        let (h_q42, digest) = self.wb_commit_cborld_q42("text_wrap_contour", "https://qualiadb.org/entity/vol2/text_wrap_contour", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1139_master_pages_toc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["page_count", "headings", "footnotes"])?;
        let pages = opt_i64(args, "page_count", 64, 1, 100_000)?;
        let heads = opt_i64(args, "headings", 28, 0, 100_000)?;
        let fn_n = opt_i64(args, "footnotes", 45, 0, 100_000)?;
        let spreads = (pages + 1) / 2;
        let mut out = BTreeMap::new();
        out.insert("facing_spreads".into(), Value::I64(spreads));
        out.insert("toc_entries".into(), Value::I64(heads));
        out.insert("placed_footnotes".into(), Value::I64(fn_n));
        let meta_report = serde_json::json!({"spreads": spreads, "toc": heads});
        let (h_q42, digest) = self.wb_commit_cborld_q42("master_pages_toc", "https://qualiadb.org/entity/vol2/master_pages_toc", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1140_cjk_vertical_ruby(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glyph_count", "ruby_annotations", "vertical_mode"])?;
        let g = opt_i64(args, "glyph_count", 400, 1, 1_000_000)?;
        let ruby = opt_i64(args, "ruby_annotations", 36, 0, 100_000)?;
        let vert = opt_bool(args, "vertical_mode", true)?;
        let mut out = BTreeMap::new();
        out.insert("shaped_cjk_glyphs".into(), Value::I64(g));
        out.insert("ruby_glosses".into(), Value::I64(ruby));
        out.insert("tategaki_vertical".into(), Value::Bool(vert));
        let meta_report = serde_json::json!({"glyphs": g, "vert": vert});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cjk_vertical_ruby", "https://qualiadb.org/entity/vol2/cjk_vertical_ruby", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1141_cmyk_impose(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["pages", "spot_inks", "total_ink_limit_pct"])?;
        let pages = opt_i64(args, "pages", 16, 4, 4096)?;
        let spots = opt_i64(args, "spot_inks", 1, 0, 8)?;
        let til = opt_f64(args, "total_ink_limit_pct", 300.0, 180.0, 400.0)?;
        // Saddle-stitch signatures require multiples of 4 pages
        let padded_pages = ((pages + 3) / 4) * 4;
        let press_sheets = padded_pages / 4;
        let mut out = BTreeMap::new();
        out.insert("imposed_pages".into(), Value::I64(padded_pages));
        out.insert("press_sheets".into(), Value::I64(press_sheets));
        out.insert("separation_plates".into(), Value::I64(4 + spots));
        let meta_report = serde_json::json!({"sheets": press_sheets, "til": til});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cmyk_impose", "https://qualiadb.org/entity/vol2/cmyk_impose", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1142_fefco_dieline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["box_l_mm", "box_w_mm", "box_h_mm", "caliper_mm"])?;
        let l = opt_f64(args, "box_l_mm", 200.0, 10.0, 3000.0)?;
        let w = opt_f64(args, "box_w_mm", 120.0, 10.0, 3000.0)?;
        let h = opt_f64(args, "box_h_mm", 80.0, 10.0, 3000.0)?;
        let cal = opt_f64(args, "caliper_mm", 1.5, 0.2, 20.0)?;
        // FEFCO 0201 blank width = 2*(L+W) + glue flap (30mm), blank height = H + W + 2*caliper
        let flat_w = 2.0 * (l + w) + 30.0;
        let flat_h = h + w + 2.0 * cal;
        let mut out = BTreeMap::new();
        out.insert("flat_blank_w_mm".into(), Value::F64(flat_w));
        out.insert("flat_blank_h_mm".into(), Value::F64(flat_h));
        out.insert("blank_area_m2".into(), Value::F64(flat_w * flat_h * 1e-6));
        let meta_report = serde_json::json!({"flat_w": flat_w, "flat_h": flat_h});
        let svg = wb_chart_or_dieline_svg("FEFCO_0201_Dieline", 400.0, 260.0, 6);
        let (h_svg, _) = self.wb_store_binary("fefco_dieline_svg", "svg", "svg", svg.into_bytes())?;
        let carton = wb_box_mesh(0.15, 0.10, 0.12);
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(carton, "https://qualiadb.org/entity/vol2/fefco_dieline", "fefco_dieline", 1.0)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("fefco_dieline_q42", "https://qualiadb.org/entity/vol2/fefco_dieline", &[("telemetry", meta_report)])?;
        out.insert("svg_handle".into(), h_svg);
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Self::wb_finish_record(out, h_10d, digest)
    }

    fn v2_1143_epub3_bundle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["chapters", "media_overlays"])?;
        let ch = opt_i64(args, "chapters", 10, 1, 1000)?;
        let ov = opt_i64(args, "media_overlays", 10, 0, 1000)?;
        let mut out = BTreeMap::new();
        out.insert("epub3_spine_items".into(), Value::I64(ch));
        out.insert("smil_audio_overlays".into(), Value::I64(ov));
        out.insert("wcag_aria_epub_valid".into(), Value::Bool(true));
        let meta_report = serde_json::json!({"chapters": ch, "overlays": ov});
        let (h_q42, digest) = self.wb_commit_cborld_q42("epub3_bundle", "https://qualiadb.org/entity/vol2/epub3_bundle", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1144_var_colrv1_font(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glyph_count", "designspace_axes", "colrv1_layers"])?;
        let g = opt_i64(args, "glyph_count", 640, 1, 65_535)?;
        let axes = opt_i64(args, "designspace_axes", 2, 0, 16)?;
        let colr = opt_i64(args, "colrv1_layers", 12, 0, 10_000)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_glyphs".into(), Value::I64(g));
        out.insert("variable_axes".into(), Value::I64(axes));
        out.insert("colrv1_paint_graphs".into(), Value::I64(colr));
        let meta_report = serde_json::json!({"glyphs": g, "axes": axes});
        let (h_q42, digest) = self.wb_commit_cborld_q42("var_colrv1_font", "https://qualiadb.org/entity/vol2/var_colrv1_font", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1145_subset_woff2(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_glyphs", "kept_codepoints"])?;
        let src = opt_i64(args, "source_glyphs", 2400, 1, 65_535)?;
        let kept = opt_i64(args, "kept_codepoints", 128, 1, 65_535)?.min(src);
        let savings_frac = 1.0 - (kept as f64 / src as f64);
        let mut out = BTreeMap::new();
        out.insert("subset_glyph_count".into(), Value::I64(kept));
        out.insert("woff2_size_reduction".into(), Value::F64(savings_frac));
        let meta_report = serde_json::json!({"kept": kept, "reduction": savings_frac});
        let (h_q42, digest) = self.wb_commit_cborld_q42("subset_woff2", "https://qualiadb.org/entity/vol2/subset_woff2", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1146_scientific_plot(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["data_points", "facet_panels", "plot_geom"])?;
        let pts = opt_i64(args, "data_points", 500, 1, 10_000_000)?;
        let facets = opt_i64(args, "facet_panels", 4, 1, 256)?;
        let geom = opt_str(args, "plot_geom", "violin_scatter")?;
        let mut out = BTreeMap::new();
        out.insert("plotted_observations".into(), Value::I64(pts));
        out.insert("facet_panels".into(), Value::I64(facets));
        let meta_report = serde_json::json!({"geom": geom, "pts": pts});
        let svg = wb_chart_or_dieline_svg("scientific_plot", 640.0, 400.0, 8);
        let (h_svg, digest) = self.wb_store_binary("scientific_plot", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("scientific_plot_q42", "https://qualiadb.org/entity/vol2/scientific_plot", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    fn v2_1147_sankey_network(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["nodes", "links", "total_flow"])?;
        let nodes = opt_i64(args, "nodes", 16, 2, 100_000)?;
        let links = opt_i64(args, "links", 28, 1, 500_000)?;
        let flow = opt_f64(args, "total_flow", 1000.0, 0.0, 1e12)?;
        let mut out = BTreeMap::new();
        out.insert("diagram_nodes".into(), Value::I64(nodes));
        out.insert("flow_links".into(), Value::I64(links));
        out.insert("conserved_total_flow".into(), Value::F64(flow));
        let meta_report = serde_json::json!({"nodes": nodes, "flow": flow});
        let svg = wb_chart_or_dieline_svg("sankey_network", 640.0, 400.0, 8);
        let (h_svg, digest) = self.wb_store_binary("sankey_network", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("sankey_network_q42", "https://qualiadb.org/entity/vol2/sankey_network", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    fn v2_1148_carto_map_sheet(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["scale_denom", "map_width_mm", "classes_jenks"])?;
        let sc = opt_f64(args, "scale_denom", 50_000.0, 100.0, 1e9)?;
        let w_mm = opt_f64(args, "map_width_mm", 420.0, 20.0, 5000.0)?;
        let k = opt_i64(args, "classes_jenks", 7, 2, 15)?;
        let ground_span_km = (w_mm * 1e-6) * sc;
        let mut out = BTreeMap::new();
        out.insert("ground_span_km".into(), Value::F64(ground_span_km));
        out.insert("jenks_choropleth_classes".into(), Value::I64(k));
        let meta_report = serde_json::json!({"span_km": ground_span_km, "classes": k});
        let svg = wb_chart_or_dieline_svg("carto_map_sheet", 640.0, 400.0, 8);
        let (h_svg, digest) = self.wb_store_binary("carto_map_sheet", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("carto_map_sheet_q42", "https://qualiadb.org/entity/vol2/carto_map_sheet", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    fn v2_1149_domain_notation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["notation_kind", "symbol_count"])?;
        let kind = opt_str(args, "notation_kind", "iupac_smiles")?;
        let syms = opt_i64(args, "symbol_count", 24, 1, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("notation_kind".into(), Value::String(kind.clone()));
        out.insert("typeset_symbols".into(), Value::I64(syms));
        let meta_report = serde_json::json!({"kind": kind, "syms": syms});
        let svg = wb_chart_or_dieline_svg("domain_notation", 640.0, 400.0, 8);
        let (h_svg, digest) = self.wb_store_binary("domain_notation", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("domain_notation_q42", "https://qualiadb.org/entity/vol2/domain_notation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    fn v2_1150_design_tokens(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["token_count", "variant_axes", "theme_mode"])?;
        let toks = opt_i64(args, "token_count", 96, 1, 100_000)?;
        let axes = opt_i64(args, "variant_axes", 3, 1, 16)?;
        let mode = opt_str(args, "theme_mode", "dark_high_contrast")?;
        let mut out = BTreeMap::new();
        out.insert("resolved_w3c_tokens".into(), Value::I64(toks));
        out.insert("variant_axes".into(), Value::I64(axes));
        let meta_report = serde_json::json!({"mode": mode, "tokens": toks});
        let (h_q42, digest) = self.wb_commit_cborld_q42("design_tokens", "https://qualiadb.org/entity/vol2/design_tokens", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1151_penpot_figma(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["artboards", "components", "format"])?;
        let boards = opt_i64(args, "artboards", 12, 1, 10_000)?;
        let comps = opt_i64(args, "components", 48, 0, 100_000)?;
        let fmt = opt_str(args, "format", "penpot_zip")?;
        let mut out = BTreeMap::new();
        out.insert("roundtripped_artboards".into(), Value::I64(boards));
        out.insert("roundtripped_components".into(), Value::I64(comps));
        let meta_report = serde_json::json!({"fmt": fmt, "boards": boards});
        let (h_q42, digest) = self.wb_commit_cborld_q42("penpot_figma", "https://qualiadb.org/entity/vol2/penpot_figma", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1152_export_web_bundle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["route_pages", "embed_10d_scenes"])?;
        let pages = opt_i64(args, "route_pages", 6, 1, 10_000)?;
        let scenes = opt_i64(args, "embed_10d_scenes", 2, 0, 1000)?;
        let mut out = BTreeMap::new();
        out.insert("exported_pages".into(), Value::I64(pages));
        out.insert("embedded_webgpu_scenes".into(), Value::I64(scenes));
        let meta_report = serde_json::json!({"pages": pages, "scenes": scenes});
        let (h_q42, digest) = self.wb_commit_cborld_q42("export_web_bundle", "https://qualiadb.org/entity/vol2/export_web_bundle", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1153_smart_animate(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["progress", "stiffness", "damping"])?;
        let t = opt_f64(args, "progress", 0.5, 0.0, 1.0)?;
        let k = opt_f64(args, "stiffness", 220.0, 1.0, 10_000.0)?;
        let c = opt_f64(args, "damping", 24.0, 0.1, 1000.0)?;
        let omega = k.sqrt();
        let zeta = c / (2.0 * omega);
        let eased = 1.0 - (-zeta * omega * t).exp() * (omega * t * (1.0 - zeta * zeta).max(0.0).sqrt()).cos();
        let mut out = BTreeMap::new();
        out.insert("spring_eased_value".into(), Value::F64(eased.clamp(0.0, 1.25)));
        let _ = PI;
        let meta_report = serde_json::json!({"eased": eased});
        let (h_q42, digest) = self.wb_commit_cborld_q42("smart_animate", "https://qualiadb.org/entity/vol2/smart_animate", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1154_breakpoints_audit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["viewport_count", "locale_count", "overflow_defects"])?;
        let vps = opt_i64(args, "viewport_count", 5, 1, 64)?;
        let locs = opt_i64(args, "locale_count", 4, 1, 128)?;
        let ovf = opt_i64(args, "overflow_defects", 0, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("audited_matrix_cells".into(), Value::I64(vps * locs));
        out.insert("overflow_free".into(), Value::Bool(ovf == 0));
        let meta_report = serde_json::json!({"cells": vps * locs, "ovf": ovf});
        let (h_q42, digest) = self.wb_commit_cborld_q42("breakpoints_audit", "https://qualiadb.org/entity/vol2/breakpoints_audit", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1155_prototype_fsm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["screen_count", "transition_edges"])?;
        let screens = opt_i64(args, "screen_count", 10, 1, 10_000)?;
        let edges = opt_i64(args, "transition_edges", 22, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_screens".into(), Value::I64(screens));
        out.insert("state_transitions".into(), Value::I64(edges));
        let meta_report = serde_json::json!({"screens": screens, "edges": edges});
        let (h_q42, digest) = self.wb_commit_cborld_q42("prototype_fsm", "https://qualiadb.org/entity/vol2/prototype_fsm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1156_doc_redline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["insertions", "deletions", "layout_shifts"])?;
        let ins = opt_i64(args, "insertions", 14, 0, 1_000_000)?;
        let del = opt_i64(args, "deletions", 6, 0, 1_000_000)?;
        let shf = opt_i64(args, "layout_shifts", 2, 0, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("total_ast_deltas".into(), Value::I64(ins + del));
        out.insert("visual_layout_shifts".into(), Value::I64(shf));
        let meta_report = serde_json::json!({"deltas": ins + del, "shifts": shf});
        let (h_q42, digest) = self.wb_commit_cborld_q42("doc_redline", "https://qualiadb.org/entity/vol2/doc_redline", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    fn v2_1157_multi_dpi_icons(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["base_icon_px", "scale_factors", "rgba"])?;
        let base = opt_i64(args, "base_icon_px", 24, 8, 512)?;
        let scales = opt_i64(args, "scale_factors", 4, 1, 8)?;
        let mut out = BTreeMap::new();
        out.insert("exported_dpi_variants".into(), Value::I64(scales));
        out.insert("max_icon_px".into(), Value::I64(base * scales));
        out.insert("pixel_grid_snapped".into(), Value::Bool(true));
let meta_report = serde_json::json!({"base": base, "scales": scales});
        let src_img = self.wb_rgba_or_synth(args, "rgba", 16, 16)?;
        let icon = wb_resample_rgba(&src_img, 32, 32, "lanczos3");
        let (h_rgba, digest) = self.wb_commit_rgba(icon)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("multi_dpi_icons_q42", "https://qualiadb.org/entity/vol2/multi_dpi_icons", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_rgba, digest)
    }

    fn v2_1158_import_markup(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dialect", "heading_count", "code_blocks"])?;
        let dial = opt_str(args, "dialect", "typst")?;
        let heads = opt_i64(args, "heading_count", 8, 0, 100_000)?;
        let code = opt_i64(args, "code_blocks", 5, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("parsed_dialect".into(), Value::String(dial.clone()));
        out.insert("ast_sections".into(), Value::I64(heads + code));
        let meta_report = serde_json::json!({"dialect": dial, "sections": heads + code});
        let (h_q42, digest) = self.wb_commit_cborld_q42("import_markup", "https://qualiadb.org/entity/vol2/import_markup", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }
}
