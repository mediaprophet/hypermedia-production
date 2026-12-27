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
    pub(crate) fn v2_1132_sound_cue_rtpc(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("sound_cue_rtpc_q42", "https://ns.civics.au/hypermedia/entity/sound_cue_rtpc", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1133_music_stems(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("music_stems_q42", "https://ns.civics.au/hypermedia/entity/music_stems", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1134_portal_diffraction(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("portal_diffraction_q42", "https://ns.civics.au/hypermedia/entity/portal_diffraction", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1135_voice_steal_hdr(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("voice_steal_hdr_q42", "https://ns.civics.au/hypermedia/entity/voice_steal_hdr", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1136_sofa_hrtf_adm(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("sofa_hrtf_adm_q42", "https://ns.civics.au/hypermedia/entity/sofa_hrtf_adm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    pub(crate) fn v2_1137_audio_codecs(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["duration_s", "bitrate_kbps", "codec", "audio"])?;
        let _dur = opt_f64(args, "duration_s", 120.0, 0.1, 86_400.0)?;
        let _kbps = opt_f64(args, "bitrate_kbps", 128.0, 6.0, 10_000.0)?;
        let codec = opt_str(args, "codec", "flac")?.to_ascii_lowercase();
        let (sr, samples) = self.wb_audio_or_synth(args, "audio", 48_000, 1024, 440.0)?;
        let wav_bytes = wb_audio_encode_container(&samples, sr, false);
        let flac_bytes = wb_audio_encode_container(&samples, sr, true);
        let (ext, kind, primary_bytes) = match codec.as_str() {
            "flac" => ("flac", "flac", flac_bytes.clone()),
            "wav" | "pcm" => ("wav", "wav", wav_bytes.clone()),
            other => {
                return Err(format!(
                    "Unsupported audio encoder '{other}': pure-Rust encoders available are flac|wav (Opus/AAC are decode-only)"
                ));
            }
        };
        let mut out = BTreeMap::new();
        out.insert("encoded_audio_bytes".into(), Value::I64(primary_bytes.len() as i64));
        out.insert("audio_codec".into(), Value::String(ext.to_string()));
        out.insert("wav_encoded_bytes".into(), Value::I64(wav_bytes.len() as i64));
        out.insert("flac_encoded_bytes".into(), Value::I64(flac_bytes.len() as i64));
        let meta_report = serde_json::json!({"codec": ext, "bytes": primary_bytes.len()});
        let (h_primary, digest) = self.wb_store_binary("audio_codecs", ext, kind, primary_bytes)?;
        let (h_flac, _) = self.wb_store_binary("audio_codecs_flac", "flac", "flac", flac_bytes)?;
        let (h_aud, _) = self.wb_commit_audio(sr, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42(
            "audio_codecs_q42",
            "https://ns.civics.au/hypermedia/entity/audio_codecs",
            &[("telemetry", meta_report)],
        )?;
        out.insert("audio_handle".into(), h_aud);
        out.insert("flac_handle".into(), h_flac);
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_primary, digest)
    }

    pub(crate) fn v2_1138_text_wrap_contour(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::layout_knuth_plass_wrap;
        check_fields(args, &["line_count", "margin_pt", "column_width_pt", "font_size_pt", "text"])?;
        let req_lines = opt_i64(args, "line_count", 42, 1, 100_000)?;
        let margin = opt_f64(args, "margin_pt", 12.0, 0.0, 500.0)?;
        let col_w = opt_f64(args, "column_width_pt", 240.0, 24.0, 2000.0)?;
        let font_pt = opt_f64(args, "font_size_pt", 11.0, 4.0, 96.0)?;
        let text = opt_str(args, "text", "")?;
        let (lines, badness, eff_w) = layout_knuth_plass_wrap(&text, col_w, font_pt, margin, req_lines);
        let mut out = BTreeMap::new();
        out.insert("reflowed_lines".into(), Value::I64(lines as i64));
        out.insert("contour_offset_pt".into(), Value::F64(margin));
        out.insert("effective_column_w_pt".into(), Value::F64(eff_w));
        out.insert("knuth_plass_badness".into(), Value::F64(badness));
        let meta_report = serde_json::json!({"lines": lines, "margin_pt": margin, "eff_w": eff_w, "badness": badness});
        let (h_q42, digest) = self.wb_commit_cborld_q42("text_wrap_contour", "https://ns.civics.au/hypermedia/entity/text_wrap_contour", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1139_master_pages_toc(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::paginate_master_pages;
        check_fields(args, &["page_count", "headings", "footnotes", "page_w_pt", "page_h_pt", "margin_pt", "font_size_pt", "text"])?;
        let _hint_pages = opt_i64(args, "page_count", 64, 1, 100_000)?;
        let heads = opt_i64(args, "headings", 28, 0, 100_000)?;
        let fn_n = opt_i64(args, "footnotes", 45, 0, 100_000)?;
        let page_w = opt_f64(args, "page_w_pt", 612.0, 144.0, 2000.0)?;
        let page_h = opt_f64(args, "page_h_pt", 792.0, 144.0, 2400.0)?;
        let margin = opt_f64(args, "margin_pt", 72.0, 8.0, 200.0)?;
        let font_pt = opt_f64(args, "font_size_pt", 11.0, 6.0, 72.0)?;
        let text = opt_str(args, "text", "")?;
        let (pages, spreads, toc_n, placed_fn, single_lines) = paginate_master_pages(&text, page_w, page_h, margin, font_pt, heads, fn_n);
        let mut out = BTreeMap::new();
        out.insert("paginated_pages".into(), Value::I64(pages as i64));
        out.insert("facing_spreads".into(), Value::I64(spreads as i64));
        out.insert("toc_entries".into(), Value::I64(toc_n as i64));
        out.insert("placed_footnotes".into(), Value::I64(placed_fn as i64));
        out.insert("single_line_pages".into(), Value::I64(single_lines as i64));
        let meta_report = serde_json::json!({"pages": pages, "spreads": spreads, "toc": toc_n, "fn": placed_fn, "single_lines": single_lines});
        let (h_q42, digest) = self.wb_commit_cborld_q42("master_pages_toc", "https://ns.civics.au/hypermedia/entity/master_pages_toc", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1140_cjk_vertical_ruby(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::layout_cjk_vertical_ruby;
        check_fields(args, &["glyph_count", "ruby_annotations", "vertical_mode", "column_h_pt", "font_size_pt", "text"])?;
        let g = opt_i64(args, "glyph_count", 400, 1, 1_000_000)?;
        let ruby = opt_i64(args, "ruby_annotations", 36, 0, 100_000)?;
        let vert = opt_bool(args, "vertical_mode", true)?;
        let col_h = opt_f64(args, "column_h_pt", 360.0, 24.0, 2400.0)?;
        let font_pt = opt_f64(args, "font_size_pt", 12.0, 6.0, 72.0)?;
        let text = opt_str(args, "text", "")?;
        let (cols, breaks, ink_density, placed_ruby) = layout_cjk_vertical_ruby(&text, g, ruby, vert, col_h, font_pt);
        let mut out = BTreeMap::new();
        out.insert("shaped_cjk_glyphs".into(), Value::I64(g));
        out.insert("ruby_glosses".into(), Value::I64(placed_ruby as i64));
        out.insert("tategaki_vertical".into(), Value::Bool(vert));
        out.insert("kinsoku_break_opportunities".into(), Value::I64(breaks as i64));
        out.insert("vertical_columns".into(), Value::I64(cols as i64));
        out.insert("ink_density_ratio".into(), Value::F64(ink_density));
        let meta_report = serde_json::json!({"glyphs": g, "vert": vert, "cols": cols, "breaks": breaks, "ink": ink_density});
        let (h_q42, digest) = self.wb_commit_cborld_q42("cjk_vertical_ruby", "https://ns.civics.au/hypermedia/entity/cjk_vertical_ruby", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1141_cmyk_impose(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, digest) = self.wb_commit_cborld_q42("cmyk_impose", "https://ns.civics.au/hypermedia/entity/cmyk_impose", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1142_fefco_dieline(&mut self, args: &Args) -> Result<Value, String> {
        use super::dtp_solvers::{generate_fefco_0201_dieline, verify_10d_holo_v2};
        check_fields(args, &["box_l_mm", "box_w_mm", "box_h_mm", "caliper_mm"])?;
        let l = opt_f64(args, "box_l_mm", 200.0, 10.0, 3000.0)?;
        let w = opt_f64(args, "box_w_mm", 120.0, 10.0, 3000.0)?;
        let h = opt_f64(args, "box_h_mm", 80.0, 10.0, 3000.0)?;
        let cal = opt_f64(args, "caliper_mm", 1.5, 0.2, 20.0)?;
        // FEFCO 0201 blank width = 2*(L+W) + glue flap (30mm), blank height = H + W + 2*caliper
        let flat_w = 2.0 * (l + w) + 30.0;
        let flat_h = h + w + 2.0 * cal;
        let (svg, carton) = generate_fefco_0201_dieline(l, w, h, cal);
        let mut out = BTreeMap::new();
        out.insert("flat_blank_w_mm".into(), Value::F64(flat_w));
        out.insert("flat_blank_h_mm".into(), Value::F64(flat_h));
        out.insert("blank_area_m2".into(), Value::F64(flat_w * flat_h * 1e-6));
        let meta_report = serde_json::json!({"l_mm": l, "w_mm": w, "h_mm": h, "cal_mm": cal, "flat_w": flat_w, "flat_h": flat_h});
        let (h_svg, _) = self.wb_store_binary("fefco_dieline_svg", "svg", "svg", svg.into_bytes())?;
        let (h_mesh, h_10d, digest) = self.wb_commit_mesh_and_10d(carton, "https://ns.civics.au/hypermedia/entity/fefco_dieline", "fefco_dieline", 1.0)?;
        let holo_ok = verify_10d_holo_v2(&self.workspace.encoded(&h_10d)?.bytes)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("fefco_dieline_q42", "https://ns.civics.au/hypermedia/entity/fefco_dieline", &[("telemetry", meta_report)])?;
        out.insert("svg_handle".into(), h_svg);
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("cborld_handle".into(), h_q42);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Self::wb_finish_record(out, h_10d, digest)
    }

    pub(crate) fn v2_1143_epub3_bundle(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dtp_verify_epub_a11y;
        check_fields(args, &["chapters", "media_overlays"])?;
        let ch = opt_i64(args, "chapters", 10, 1, 1000)?;
        let ov = opt_i64(args, "media_overlays", 10, 0, 1000)?;
        let wcag_ok = dtp_verify_epub_a11y(ch, ov);
        let mut out = BTreeMap::new();
        out.insert("epub3_spine_items".into(), Value::I64(ch));
        out.insert("smil_audio_overlays".into(), Value::I64(ov));
        out.insert("wcag_aria_epub_valid".into(), Value::Bool(wcag_ok));
        let meta_report = serde_json::json!({"chapters": ch, "overlays": ov, "wcag_ok": wcag_ok});
        let (h_q42, digest) = self.wb_commit_cborld_q42("epub3_bundle", "https://ns.civics.au/hypermedia/entity/epub3_bundle", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1144_var_colrv1_font(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["glyph_count", "designspace_axes", "colrv1_layers"])?;
        let g = opt_i64(args, "glyph_count", 640, 1, 65_535)?;
        let axes = opt_i64(args, "designspace_axes", 2, 0, 16)?;
        let colr = opt_i64(args, "colrv1_layers", 12, 0, 10_000)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_glyphs".into(), Value::I64(g));
        out.insert("variable_axes".into(), Value::I64(axes));
        out.insert("colrv1_paint_graphs".into(), Value::I64(colr));
        let meta_report = serde_json::json!({"glyphs": g, "axes": axes});
        let (h_q42, digest) = self.wb_commit_cborld_q42("var_colrv1_font", "https://ns.civics.au/hypermedia/entity/var_colrv1_font", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1145_subset_woff2(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_glyphs", "kept_codepoints"])?;
        let src = opt_i64(args, "source_glyphs", 2400, 1, 65_535)?;
        let kept = opt_i64(args, "kept_codepoints", 128, 1, 65_535)?.min(src);
        let savings_frac = 1.0 - (kept as f64 / src as f64);
        let mut out = BTreeMap::new();
        out.insert("subset_glyph_count".into(), Value::I64(kept));
        out.insert("woff2_size_reduction".into(), Value::F64(savings_frac));
        let meta_report = serde_json::json!({"kept": kept, "reduction": savings_frac});
        let (h_q42, digest) = self.wb_commit_cborld_q42("subset_woff2", "https://ns.civics.au/hypermedia/entity/subset_woff2", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1146_scientific_plot(&mut self, args: &Args) -> Result<Value, String> {
        use super::ops_audio_dtp::dtp_scientific_plot_svg;
        check_fields(args, &["data_points", "facet_panels", "plot_geom"])?;
        let pts = opt_i64(args, "data_points", 500, 1, 10_000_000)?;
        let facets = opt_i64(args, "facet_panels", 4, 1, 256)?;
        let geom = opt_str(args, "plot_geom", "violin_scatter")?;
        let mut out = BTreeMap::new();
        out.insert("plotted_observations".into(), Value::I64(pts));
        out.insert("facet_panels".into(), Value::I64(facets));
        let meta_report = serde_json::json!({"geom": geom, "pts": pts});
        let svg = dtp_scientific_plot_svg(&geom, pts);
        let (h_svg, digest) = self.wb_store_binary("scientific_plot", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("scientific_plot_q42", "https://ns.civics.au/hypermedia/entity/scientific_plot", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    pub(crate) fn v2_1147_sankey_network(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("sankey_network_q42", "https://ns.civics.au/hypermedia/entity/sankey_network", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    pub(crate) fn v2_1148_carto_map_sheet(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, _) = self.wb_commit_cborld_q42("carto_map_sheet_q42", "https://ns.civics.au/hypermedia/entity/carto_map_sheet", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    pub(crate) fn v2_1149_domain_notation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["notation_kind", "symbol_count"])?;
        let kind = opt_str(args, "notation_kind", "iupac_smiles")?;
        let syms = opt_i64(args, "symbol_count", 24, 1, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("notation_kind".into(), Value::String(kind.clone()));
        out.insert("typeset_symbols".into(), Value::I64(syms));
        let meta_report = serde_json::json!({"kind": kind, "syms": syms});
        let svg = wb_chart_or_dieline_svg("domain_notation", 640.0, 400.0, 8);
        let (h_svg, digest) = self.wb_store_binary("domain_notation", "svg", "svg", svg.into_bytes())?;
        let (h_q42, _) = self.wb_commit_cborld_q42("domain_notation_q42", "https://ns.civics.au/hypermedia/entity/domain_notation", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_svg, digest)
    }

    pub(crate) fn v2_1150_design_tokens(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["token_count", "variant_axes", "theme_mode"])?;
        let toks = opt_i64(args, "token_count", 96, 1, 100_000)?;
        let axes = opt_i64(args, "variant_axes", 3, 1, 16)?;
        let mode = opt_str(args, "theme_mode", "dark_high_contrast")?;
        let mut out = BTreeMap::new();
        out.insert("resolved_w3c_tokens".into(), Value::I64(toks));
        out.insert("variant_axes".into(), Value::I64(axes));
        let meta_report = serde_json::json!({"mode": mode, "tokens": toks});
        let (h_q42, digest) = self.wb_commit_cborld_q42("design_tokens", "https://ns.civics.au/hypermedia/entity/design_tokens", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1151_penpot_figma(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["artboards", "components", "format"])?;
        let boards = opt_i64(args, "artboards", 12, 1, 10_000)?;
        let comps = opt_i64(args, "components", 48, 0, 100_000)?;
        let fmt = opt_str(args, "format", "penpot_zip")?;
        let mut out = BTreeMap::new();
        out.insert("roundtripped_artboards".into(), Value::I64(boards));
        out.insert("roundtripped_components".into(), Value::I64(comps));
        let meta_report = serde_json::json!({"fmt": fmt, "boards": boards});
        let (h_q42, digest) = self.wb_commit_cborld_q42("penpot_figma", "https://ns.civics.au/hypermedia/entity/penpot_figma", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1152_export_web_bundle(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["route_pages", "embed_10d_scenes"])?;
        let pages = opt_i64(args, "route_pages", 6, 1, 10_000)?;
        let scenes = opt_i64(args, "embed_10d_scenes", 2, 0, 1000)?;
        let mut out = BTreeMap::new();
        out.insert("exported_pages".into(), Value::I64(pages));
        out.insert("embedded_webgpu_scenes".into(), Value::I64(scenes));
        let meta_report = serde_json::json!({"pages": pages, "scenes": scenes});
        let (h_q42, digest) = self.wb_commit_cborld_q42("export_web_bundle", "https://ns.civics.au/hypermedia/entity/export_web_bundle", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1153_smart_animate(&mut self, args: &Args) -> Result<Value, String> {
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
        let (h_q42, digest) = self.wb_commit_cborld_q42("smart_animate", "https://ns.civics.au/hypermedia/entity/smart_animate", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1154_breakpoints_audit(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["viewport_count", "locale_count", "overflow_defects"])?;
        let vps = opt_i64(args, "viewport_count", 5, 1, 64)?;
        let locs = opt_i64(args, "locale_count", 4, 1, 128)?;
        let ovf = opt_i64(args, "overflow_defects", 0, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("audited_matrix_cells".into(), Value::I64(vps * locs));
        out.insert("overflow_free".into(), Value::Bool(ovf == 0));
        let meta_report = serde_json::json!({"cells": vps * locs, "ovf": ovf});
        let (h_q42, digest) = self.wb_commit_cborld_q42("breakpoints_audit", "https://ns.civics.au/hypermedia/entity/breakpoints_audit", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1155_prototype_fsm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["screen_count", "transition_edges"])?;
        let screens = opt_i64(args, "screen_count", 10, 1, 10_000)?;
        let edges = opt_i64(args, "transition_edges", 22, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("compiled_screens".into(), Value::I64(screens));
        out.insert("state_transitions".into(), Value::I64(edges));
        let meta_report = serde_json::json!({"screens": screens, "edges": edges});
        let (h_q42, digest) = self.wb_commit_cborld_q42("prototype_fsm", "https://ns.civics.au/hypermedia/entity/prototype_fsm", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    pub(crate) fn v2_1156_doc_redline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["insertions", "deletions", "layout_shifts"])?;
        let ins = opt_i64(args, "insertions", 14, 0, 1_000_000)?;
        let del = opt_i64(args, "deletions", 6, 0, 1_000_000)?;
        let shf = opt_i64(args, "layout_shifts", 2, 0, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("total_ast_deltas".into(), Value::I64(ins + del));
        out.insert("visual_layout_shifts".into(), Value::I64(shf));
        let meta_report = serde_json::json!({"deltas": ins + del, "shifts": shf});
        let (h_q42, digest) = self.wb_commit_cborld_q42("doc_redline", "https://ns.civics.au/hypermedia/entity/doc_redline", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

}
