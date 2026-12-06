//! Wave 4B PDF Compliance, Academic TeX/Bib, Presentation Deck Morph/Timeline,
//! PDC DAW/VBAP/AIFF & RF CSI DensePose/Fall morphisms (#484–#488):
//! - #484 `hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign`
//! - #485 `hypermedia.discourse.audit_bibliography_and_tex_review_proposals`
//! - #486 `hypermedia.layout.animate_deck_morph_and_show_timeline`
//! - #487 `hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff`
//! - #488 `hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    opt_bool, opt_f32, opt_f64, opt_str, opt_usize, rec, sha256_hex, store_audio, store_encoded,
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #484 `hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign`
    pub(crate) fn process_pdf_acroform_xfdf_and_pades_sign(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "profile",
                "xfdf_xml",
                "flatten",
                "signer_name",
                "reason",
                "pdf_payload_text",
                "is_encrypted",
                "unembedded_font_count",
            ],
        )?;
        let profile_name = opt_str(a, "profile", "pdfa2b")?;
        let flatten = opt_bool(a, "flatten", false)?;
        let signer_name = opt_str(a, "signer_name", "Qualia Authoring Steward")?;
        let reason = opt_str(a, "reason", "Moral rights & integrity attestation")?;
        let is_encrypted = opt_bool(a, "is_encrypted", false)?;
        let unembedded_font_count = opt_usize(a, "unembedded_font_count", 0, 0, 1024)?;

        self.charge(256, 0)?;

        use discourse_pdf_compliance::{
            AcroForm, AcroFormField, ByteRange, PreflightSnapshot, StandardProfile,
            evaluate_preflight, export_xfdf, flatten_form, hex_encode, import_xfdf, sha256_slices,
            verify_pades_byte_range,
        };

        let std_profile = match profile_name {
            "pdfa1b" => StandardProfile::PdfA1b,
            "pdfa2b" => StandardProfile::PdfA2b,
            "pdfa3b" => StandardProfile::PdfA3b,
            "pdfx1a" => StandardProfile::PdfX1a,
            "pdfx3" => StandardProfile::PdfX3,
            "pdfx4" => StandardProfile::PdfX4,
            other => {
                return Err(format!(
                    "unknown profile '{other}'; expected pdfa1b|pdfa2b|pdfa3b|pdfx1a|pdfx3|pdfx4"
                ));
            }
        };

        let mut form = AcroForm {
            fields: vec![
                AcroFormField::new_text("author_name", 0, [72.0, 700.0, 320.0, 720.0]),
                AcroFormField::new_text("license_uri", 0, [72.0, 670.0, 420.0, 690.0]),
                AcroFormField::new_checkbox("rights_attested", 0, [72.0, 640.0, 88.0, 656.0], true),
            ],
            calc_order: Vec::new(),
            need_appearances: true,
        };
        if let Some(f) = form.field_mut("author_name") {
            f.value = signer_name.to_string();
        }
        if let Some(f) = form.field_mut("license_uri") {
            f.value = "https://creativecommons.org/licenses/by-nc-nd/4.0/".to_string();
        }

        let default_xfdf = export_xfdf(&form);
        let xfdf_in = opt_str(a, "xfdf_xml", &default_xfdf)?;
        let imported_fields = import_xfdf(&mut form, xfdf_in)?;
        let exported_xfdf = export_xfdf(&form);

        let flattened_count = if flatten {
            flatten_form(&mut form).flattened_count
        } else {
            0
        };

        let snapshot = PreflightSnapshot {
            pdfa_part: match std_profile {
                StandardProfile::PdfA1b => Some(1),
                StandardProfile::PdfA2b => Some(2),
                StandardProfile::PdfA3b => Some(3),
                _ => None,
            },
            pdfa_conformance: match std_profile {
                StandardProfile::PdfA1b | StandardProfile::PdfA2b | StandardProfile::PdfA3b => {
                    Some("B".to_string())
                }
                _ => None,
            },
            pdfx_version: match std_profile {
                StandardProfile::PdfX1a => Some("PDF/X-1a:2001".to_string()),
                StandardProfile::PdfX3 => Some("PDF/X-3:2002".to_string()),
                StandardProfile::PdfX4 => Some("PDF/X-4".to_string()),
                _ => None,
            },
            is_encrypted,
            uses_lzw: false,
            unembedded_font_count,
            output_intent_identifier: Some("sRGB IEC61966-2.1".to_string()),
            forbidden_actions_found: Vec::new(),
            forbidden_annotations_found: Vec::new(),
            has_rgb_content: !matches!(std_profile, StandardProfile::PdfX1a),
            has_trim_box: true,
            has_bleed_box: true,
            trapped_key_present: true,
            has_unattached_embedded_files: false,
        };
        let preflight = evaluate_preflight(&snapshot, std_profile);

        // Construct deterministic PAdES B-B byte-range PDF container & verify SHA-256 imprint
        let payload_text = opt_str(
            a,
            "pdf_payload_text",
            "%PDF-1.7\n%QualiaDB PAdES B-B Signed Artifact\n",
        )?;
        let part1 = format!("{payload_text}<< /Filter /Adobe.PPKLite /SubFilter /ETSI.CAdES.detached /Name ({signer_name}) /Reason ({reason}) /Contents <");
        let gap_placeholder = "0".repeat(64);
        let part2 = "> >>\n%%EOF\n";
        let mut pdf_bytes = Vec::with_capacity(part1.len() + gap_placeholder.len() + part2.len());
        pdf_bytes.extend_from_slice(part1.as_bytes());
        let gap_start = pdf_bytes.len();
        pdf_bytes.extend_from_slice(gap_placeholder.as_bytes());
        let part2_start = pdf_bytes.len();
        pdf_bytes.extend_from_slice(part2.as_bytes());

        let byte_range = ByteRange::new(0, gap_start, part2_start, part2.len());
        let expected_digest =
            sha256_slices(&[&pdf_bytes[..gap_start], &pdf_bytes[part2_start..]]);
        let pades_res = verify_pades_byte_range(&pdf_bytes, &byte_range, Some(&expected_digest));
        let pades_digest_hex = hex_encode(&pades_res.computed_sha256);

        let xfdf_handle = store_encoded(
            self,
            "acroform_export.xfdf".to_string(),
            "xfdf",
            exported_xfdf.into_bytes(),
        )?;
        let pdf_handle = store_encoded(
            self,
            "pades_signed_envelope.pdf".to_string(),
            "pdf",
            pdf_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("xfdf".into(), xfdf_handle);
        out.insert("signed_pdf".into(), pdf_handle);
        out.insert("profile_label".into(), Value::String(std_profile.label().to_string()));
        out.insert("preflight_compliant".into(), Value::Bool(preflight.compliant));
        out.insert(
            "preflight_issue_count".into(),
            Value::I64(preflight.issues.len() as i64),
        );
        out.insert("acroform_field_count".into(), Value::I64(form.fields.len() as i64));
        out.insert("xfdf_imported_fields".into(), Value::I64(imported_fields as i64));
        out.insert("flattened_fields".into(), Value::I64(flattened_count as i64));
        out.insert("pades_byte_range".into(), Value::String(byte_range.to_pdf_string()));
        out.insert(
            "pades_verified".into(),
            Value::Bool(pades_res.byte_range_valid && pades_res.digest_matches),
        );
        out.insert("pades_sha256".into(), Value::String(pades_digest_hex));
        Ok(rec(out))
    }

    /// #485 `hypermedia.discourse.audit_bibliography_and_tex_review_proposals`
    pub(crate) fn audit_bibliography_and_tex_review_proposals(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "bib_source",
                "tex_source",
                "suggestion_exact",
                "suggestion_replace",
                "log_message",
                "snippet_trigger",
            ],
        )?;
        let default_bib = "@article{holborn2026qualia,\n  author = {Timothy Charles Holborn},\n  title = {Human-Centric Hypermedia Production},\n  year = {2026},\n  doi = {10.0000/qualia.2026}\n}\n@inproceedings{incomplete2026,\n  title = {Draft Without Author}\n}\n";
        let bib_src = opt_str(a, "bib_source", default_bib)?;
        let default_tex = "\\documentclass{article}\n\\begin{document}\n\\section{Introduction}\nQualia hypermedia uses deterministic math $E=mc^2$.\n\\end{document}\n";
        let tex_src = opt_str(a, "tex_source", default_tex)?;
        let exact = opt_str(a, "suggestion_exact", "deterministic math")?;
        let replace = opt_str(a, "suggestion_replace", "verified deterministic math")?;
        let log_msg = opt_str(a, "log_message", "File `siunitx.sty' not found.")?;
        let snippet_trigger = opt_str(a, "snippet_trigger", "eq")?;

        self.charge(256, 0)?;

        use discourse_academic_tex::{
            Suggestion, TeXDiagnostic, apply_suggestion, audit_bib_file, catalog,
            enrich_diagnostics, expand_snippet, parse_bib, parse_structure, sniff_format,
        };

        let bib_format = sniff_format(bib_src);
        let bib_file = parse_bib(bib_src);
        let audit = audit_bib_file(&bib_file);
        let structure = parse_structure(tex_src);
        let ctan_catalog = catalog();

        let suggestion = Suggestion {
            id: "rev-001".to_string(),
            exact: exact.to_string(),
            prefix: String::new(),
            suffix: String::new(),
            replace: Some(replace.to_string()),
            comment: Some("Clarify deterministic verification property".to_string()),
        };
        let (revised_tex, suggestion_applied) = match apply_suggestion(tex_src, &suggestion) {
            Ok(patched) => (patched, true),
            Err(_) => (tex_src.to_string(), false),
        };

        let mut diags = vec![TeXDiagnostic::new(log_msg)];
        let mut warnings = Vec::new();
        enrich_diagnostics(&mut diags, &mut warnings);
        let diag_rule = diags
            .first()
            .and_then(|d| d.rule)
            .unwrap_or("none")
            .to_string();
        let (expanded_snippet, _cursor_off) = expand_snippet(snippet_trigger);

        let digest = sha256_hex(revised_tex.as_bytes());
        let revised_handle = store_encoded(
            self,
            "reviewed_manuscript.tex".to_string(),
            "tex",
            revised_tex.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("revised_tex".into(), revised_handle);
        out.insert("detected_bib_format".into(), Value::String(format!("{bib_format:?}")));
        out.insert("bib_total_entries".into(), Value::I64(audit.total_entries as i64));
        out.insert("bib_finding_count".into(), Value::I64(audit.findings.len() as i64));
        out.insert(
            "bib_duplicate_count".into(),
            Value::I64(audit.duplicates.len() as i64),
        );
        out.insert("tex_env_count".into(), Value::I64(structure.envs.len() as i64));
        out.insert(
            "tex_structure_issues".into(),
            Value::I64(structure.issues.len() as i64),
        );
        out.insert(
            "ctan_catalog_commands".into(),
            Value::I64(ctan_catalog.len() as i64),
        );
        out.insert("suggestion_applied".into(), Value::Bool(suggestion_applied));
        out.insert("enriched_diagnostic_rule".into(), Value::String(diag_rule));
        out.insert("expanded_snippet_len".into(), Value::I64(expanded_snippet.len() as i64));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #486 `hypermedia.layout.animate_deck_morph_and_show_timeline`
    pub(crate) fn animate_deck_morph_and_show_timeline(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "frame_count",
                "slide_width",
                "slide_height",
                "motion_path",
                "progress_t",
                "link_url",
            ],
        )?;
        let frame_count = opt_usize(a, "frame_count", 5, 2, 60)?;
        let slide_w = opt_f64(a, "slide_width", 1280.0, 160.0, 7680.0)?;
        let slide_h = opt_f64(a, "slide_height", 720.0, 90.0, 4320.0)?;
        let motion_path_str = opt_str(a, "motion_path", "M 0 0 C 0.3 0.1 0.7 0.9 1 1")?;
        let progress_t = opt_f64(a, "progress_t", 0.5, 0.0, 1.0)?;
        let link_url = opt_str(a, "link_url", "https://webizen.org/qualia")?;

        self.charge(256 + frame_count * 16, 0)?;

        use layout_presentation_deck::{
            Layout, LayoutId, Master, MasterId, MotionPath, Presentation, Shape, ShapeId,
            ShowState, Size, Slide, SlideId, Timeline, Xfrm, build_morph_frame, morph_pairs,
            safe_url, show_order,
        };

        let mut pres = Presentation {
            size: Size {
                w: slide_w,
                h: slide_h,
            },
            ..Presentation::default()
        };
        let master_id = MasterId(1);
        let layout_id = LayoutId(1);
        pres.masters.push(Master::new(master_id, "Qualia Master"));
        pres.layouts
            .push(Layout::new(layout_id, "Hero Morph Layout", master_id));

        let mut s0 = Slide::new(SlideId(1), layout_id);
        s0.shapes
            .push(Shape::new(ShapeId(1), "!!title_badge", Xfrm::new(80.0, 80.0, 320.0, 80.0)));
        s0.shapes
            .push(Shape::new(ShapeId(2), "!!data_card", Xfrm::new(80.0, 220.0, 400.0, 240.0)));

        let mut s1 = Slide::new(SlideId(2), layout_id);
        s1.shapes
            .push(Shape::new(ShapeId(11), "!!title_badge", Xfrm::new(480.0, 60.0, 420.0, 90.0)));
        s1.shapes
            .push(Shape::new(ShapeId(12), "!!data_card", Xfrm::new(560.0, 200.0, 520.0, 360.0)));

        let pairs = morph_pairs(&s0, &s1);
        let mut frame_summaries = Vec::with_capacity(frame_count);
        for i in 0..frame_count {
            let t = i as f64 / (frame_count - 1).max(1) as f64;
            let mf = build_morph_frame(&s0, &s1, t);
            frame_summaries.push(serde_json::json!({
                "frame_index": i,
                "t": t,
                "shape_count": mf.shapes.len(),
            }));
        }

        let timeline = Timeline::compile(&s0);
        let step0_dur = timeline.duration_of_step(0);
        let mpath = MotionPath::parse(motion_path_str);
        let mpath_len = mpath.total_length();
        let (mx, my) = mpath.point_at(progress_t);

        pres.slides.push(s0);
        pres.slides.push(s1);
        let order = show_order(&pres);
        let mut state = ShowState::default();
        let next_action = state.next(&pres, 1);
        let url_safe = safe_url(link_url);

        let payload = serde_json::to_vec_pretty(&serde_json::json!({
            "slide_size": [slide_w, slide_h],
            "morph_pairs": pairs.len(),
            "frames": frame_summaries,
            "show_order": order,
            "motion_path_length": mpath_len,
            "motion_point": [mx, my],
            "link_safe": url_safe,
        }))
        .map_err(|e| e.to_string())?;
        let digest = sha256_hex(&payload);
        let anim_handle = store_encoded(
            self,
            "deck_morph_timeline.json".to_string(),
            "json",
            payload,
        )?;

        let mut out = BTreeMap::new();
        out.insert("animation".into(), anim_handle);
        out.insert("morph_pair_count".into(), Value::I64(pairs.len() as i64));
        out.insert("frame_count".into(), Value::I64(frame_count as i64));
        out.insert("show_slide_count".into(), Value::I64(order.len() as i64));
        out.insert(
            "show_next_action".into(),
            Value::String(format!("{next_action:?}")),
        );
        out.insert("timeline_step0_duration_s".into(), Value::F64(step0_dur));
        out.insert("motion_path_length".into(), Value::F64(mpath_len));
        out.insert(
            "motion_point".into(),
            Value::List(vec![Value::F64(mx), Value::F64(my)]),
        );
        out.insert("link_url_safe".into(), Value::Bool(url_safe));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #487 `hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff`
    pub(crate) fn render_pdc_daw_session_vbap_and_aiff(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "sample_rate_hz",
                "tempo_bpm",
                "block_samples",
                "plugin_latency_samples",
                "azimuth_deg",
                "elevation_deg",
                "frequency_hz",
                "scratch_pattern",
            ],
        )?;
        let sample_rate = opt_usize(a, "sample_rate_hz", 48_000, 8_000, 192_000)? as u32;
        let tempo_bpm = opt_f64(a, "tempo_bpm", 120.0, 20.0, 300.0)?;
        let block_samples = opt_usize(a, "block_samples", 2048, 256, 65_536)?;
        let plugin_latency = opt_usize(a, "plugin_latency_samples", 64, 0, 4096)?;
        let azimuth_deg = opt_f32(a, "azimuth_deg", 30.0, -180.0, 180.0)?;
        let elevation_deg = opt_f32(a, "elevation_deg", 15.0, -90.0, 90.0)?;
        let freq_hz = opt_f32(a, "frequency_hz", 220.0, 20.0, 16_000.0)?;
        let scratch_pattern = opt_str(a, "scratch_pattern", "baby flare chirp")?;

        self.charge(256 + block_samples / 8, 0)?;

        use acoustics_daw_session::{
            AudioBuffer, AudioClip, AutomationCurve, AutomationPoint, Compressor, DawSession,
            DawTrack, DeEsser, EbuR128Meter, Eq7, ExpanderGate, LAYOUT_7_1_4, Maximizer,
            Oscillator, PdcMixEngine, PeakFile, TrackKind, TruePeakMeter, VbapPanner, Waveform,
            encode_aiff, encode_mtc_quarter_frame, evaluate_scratch_position, parse_scratch_dsl,
            segment_musical_phrases,
        };

        let sr_f = sample_rate as f32;
        let mut osc = Oscillator::new(Waveform::Sawtooth, freq_hz, sr_f);
        let mut src_samples = vec![0.0f32; block_samples];
        osc.fill_buffer(&mut src_samples);
        for s in &mut src_samples {
            *s *= 0.35;
        }

        let mut session = DawSession::new("Qualia PDC Studio Session", sample_rate, tempo_bpm);
        let mut t1 = DawTrack::new(1, "Lead Synth", TrackKind::Audio);
        t1.plugin_latency_samples = plugin_latency;
        t1.pan = -0.2;
        t1.clips.push(AudioClip {
            id: 1,
            start_sample: 0,
            length_samples: block_samples,
            source_offset_samples: 0,
            gain_db: 0.0,
            fade_in_samples: 32,
            fade_out_samples: 32,
            samples: src_samples.clone(),
        });
        t1.automation.push(AutomationCurve {
            param_name: "volume_db".to_string(),
            points: vec![
                AutomationPoint {
                    time_sample: 0,
                    value: -3.0,
                },
                AutomationPoint {
                    time_sample: block_samples,
                    value: 0.0,
                },
            ],
        });

        let mut t2 = DawTrack::new(2, "Harmonic Pad", TrackKind::Audio);
        t2.plugin_latency_samples = 0;
        t2.pan = 0.25;
        t2.clips.push(AudioClip {
            id: 2,
            start_sample: 0,
            length_samples: block_samples,
            source_offset_samples: 0,
            gain_db: -6.0,
            fade_in_samples: 64,
            fade_out_samples: 64,
            samples: src_samples,
        });
        session.tracks.push(t1);
        session.tracks.push(t2);

        let mut engine = PdcMixEngine::new();
        let (mut left, mut right) = engine.render_block(&session, 0, block_samples);

        // Mastering chain: Eq7 -> ExpanderGate -> DeEsser -> Compressor -> Maximizer
        let mut eq = Eq7::new(sr_f);
        let mut gate = ExpanderGate::new(-50.0, 2.0, 2.0, 40.0, sr_f);
        let mut deesser = DeEsser::new(-18.0, sr_f);
        let mut comp = Compressor::new(-12.0, 3.0, 5.0, 50.0, 1.0, sr_f);
        let mut limiter = Maximizer::new(-1.0, 30.0, sr_f);
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let m = 0.5 * (*l + *r);
            let proc_m = limiter.process_sample(
                comp.process_sample(
                    deesser.process_sample(gate.process_sample(eq.process_sample(m))),
                ),
            );
            let gain = if m.abs() > 1e-6 {
                (proc_m / m).clamp(0.0, 2.0)
            } else {
                1.0
            };
            *l = (*l * gain).clamp(-1.0, 1.0);
            *r = (*r * gain).clamp(-1.0, 1.0);
        }

        // ITU-R BS.1770 / EBU R128 loudness + TruePeak
        let mut interleaved = Vec::with_capacity(block_samples * 2);
        for (l, r) in left.iter().zip(right.iter()) {
            interleaved.push(*l);
            interleaved.push(*r);
        }
        let mut lufs_meter = EbuR128Meter::new(sr_f, 2);
        lufs_meter.process_interleaved(&interleaved);
        let integrated_lufs = lufs_meter.integrated_lufs();
        let mut tp = TruePeakMeter::new();
        tp.process_samples(&left);
        let true_peak_db = tp.true_peak_db();

        // 7.1.4 VBAP 3D surround panning gains
        let panner = VbapPanner::new(&LAYOUT_7_1_4);
        let mut vbap_gains = [0.0f32; 12];
        panner.pan(azimuth_deg, elevation_deg, &mut vbap_gains);
        let vbap_power: f32 = vbap_gains.iter().map(|g| g * g).sum();

        // AIFF export + PeakFile waveform pyramid + Music Intelligence + MTC
        let mut buf = AudioBuffer::new(sample_rate, 2, block_samples);
        buf.channels[0] = left.clone();
        buf.channels[1] = right;
        let aiff_bytes = encode_aiff(&buf);
        let peak_file = PeakFile::build(&left);
        let bar_energies = [0.2f32, 0.25, 0.7, 0.85, 0.8, 0.4, 0.9, 0.3];
        let phrases = segment_musical_phrases(&bar_energies);
        let scratch_beats = parse_scratch_dsl(scratch_pattern);
        let (scratch_pos, scratch_vel) = evaluate_scratch_position(&scratch_beats, 0.5);
        let mtc_qf = encode_mtc_quarter_frame(0, 12);

        let aiff_digest = sha256_hex(&aiff_bytes);
        let aiff_handle =
            store_encoded(self, "pdc_mixdown.aiff".to_string(), "aiff", aiff_bytes)?;
        let audio_handle = store_audio(self, sample_rate, left)?;

        let mut out = BTreeMap::new();
        out.insert("audio".into(), audio_handle);
        out.insert("aiff".into(), aiff_handle);
        out.insert("sample_rate_hz".into(), Value::I64(i64::from(sample_rate)));
        out.insert("block_samples".into(), Value::I64(block_samples as i64));
        out.insert("integrated_lufs".into(), Value::F64(f64::from(integrated_lufs)));
        out.insert("true_peak_db".into(), Value::F64(f64::from(true_peak_db)));
        out.insert("vbap_7_1_4_power".into(), Value::F64(f64::from(vbap_power)));
        out.insert(
            "vbap_7_1_4_gains".into(),
            Value::List(vbap_gains.iter().map(|&g| Value::F64(f64::from(g))).collect()),
        );
        out.insert(
            "peak_pyramid_levels".into(),
            Value::I64(peak_file.levels.len() as i64),
        );
        out.insert(
            "musical_phrase_count".into(),
            Value::I64(phrases.len() as i64),
        );
        out.insert("scratch_position".into(), Value::F64(scratch_pos));
        out.insert("scratch_velocity".into(), Value::F64(f64::from(scratch_vel)));
        out.insert(
            "mtc_quarter_frame".into(),
            Value::List(mtc_qf.iter().map(|&b| Value::I64(i64::from(b))).collect()),
        );
        out.insert("receipt_sha256".into(), Value::String(aiff_digest));
        Ok(rec(out))
    }

    /// #488 `hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall`
    pub(crate) fn reconstruct_rf_csi_densepose_and_fall(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "carrier_freq_hz",
                "sampling_rate_hz",
                "subject_x_m",
                "subject_y_m",
                "subject_z_m",
                "peak_velocity_m_s",
                "motion_energy",
                "witness_id",
            ],
        )?;
        let carrier_hz = opt_f64(a, "carrier_freq_hz", 5.2e9, 1e8, 100e9)?;
        let fs_hz = opt_f32(a, "sampling_rate_hz", 100.0, 10.0, 2000.0)?;
        let sx = opt_f32(a, "subject_x_m", 1.5, -50.0, 50.0)?;
        let sy = opt_f32(a, "subject_y_m", 2.0, -50.0, 50.0)?;
        let sz = opt_f32(a, "subject_z_m", 0.0, -10.0, 10.0)?;
        let peak_vel = opt_f32(a, "peak_velocity_m_s", 0.35, 0.0, 20.0)?;
        let motion_energy = opt_f32(a, "motion_energy", 0.25, 0.0, 100.0)?;
        let witness_id = opt_str(a, "witness_id", "sanctuary-rf-room-01")?;

        self.charge(256, 0)?;

        use electromagnetics_rf_sensing::{
            Complex32, CsiFrame, FallDetector, FresnelZoneGeometry, PrivacyWitnessReceipt,
            RfSkeletalPose, compute_doppler_spectrum, csi_signal, extract_vital_signs,
        };

        // Construct deterministic 30-subcarrier CSI frame + phase sanitization + Fresnel zone
        let sub_indices: Vec<i32> = (-15..15).collect();
        let subcarriers: Vec<Complex32> = sub_indices
            .iter()
            .map(|&k| {
                let phase = 0.15 * k as f32 + 0.4;
                Complex32::from_polar(1.0 + 0.02 * (k as f32).cos(), phase)
            })
            .collect();
        let frame = CsiFrame::new(1_700_000_000_000, carrier_hz, 1, 1, sub_indices.clone(), subcarriers);
        let raw_phases = frame.get_phases(0, 0);
        let sanitized = csi_signal::sanitize_csi_phase(&sub_indices, &raw_phases);
        let fresnel = FresnelZoneGeometry::new((0.0, 0.0, 1.2), (4.0, 0.0, 1.2), carrier_hz);
        let fresnel_r1 = fresnel.radius_at_distance(1, 2.0);

        // Synthetic respiratory + cardiac modulation time series for Doppler & vital extraction
        let n_samples = 256usize;
        let mut amp_series = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let t = i as f32 / fs_hz;
            let resp = 0.4 * (2.0 * std::f32::consts::PI * 0.28 * t).sin();
            let heart = 0.12 * (2.0 * std::f32::consts::PI * 1.15 * t).sin();
            amp_series.push(1.0 + resp + heart);
        }
        let filtered = csi_signal::hampel_filter(&amp_series, 3, 3.0);
        let doppler = compute_doppler_spectrum(&filtered, fs_hz, carrier_hz, 128);
        let vitals = extract_vital_signs(&filtered, fs_hz);

        // 17-keypoint camera-free 3D RF skeletal pose + FallDetector + UDHR Art. 12 PrivacyWitnessReceipt
        let pose = RfSkeletalPose::synthesize_standing(1_700_000_000_000, sx, sy, sz);
        let mut fall_det = FallDetector::new();
        let fall_state = fall_det.update(peak_vel, motion_energy);
        let seed = [0x42u8; 32];
        let witness = PrivacyWitnessReceipt::create(
            witness_id,
            1_700_000_000_000,
            1,
            vitals.is_some(),
            &seed,
        );
        let witness_valid = witness.verify();

        let digest_input = format!(
            "{witness_id}:{}:{}:{:?}",
            pose.keypoints.len(),
            doppler.len(),
            fall_state
        );
        let receipt_hash = sha256_hex(digest_input.as_bytes());

        let mut out = BTreeMap::new();
        out.insert("keypoint_count".into(), Value::I64(pose.keypoints.len() as i64));
        out.insert("sanitized_subcarriers".into(), Value::I64(sanitized.len() as i64));
        out.insert("fresnel_zone1_radius_m".into(), Value::F64(fresnel_r1));
        out.insert("doppler_bins".into(), Value::I64(doppler.len() as i64));
        out.insert("fall_state".into(), Value::String(format!("{fall_state:?}")));
        if let Some(v) = vitals {
            out.insert("breathing_bpm".into(), Value::F64(f64::from(v.breathing_bpm)));
            out.insert("heart_rate_bpm".into(), Value::F64(f64::from(v.heart_rate_bpm)));
        }
        out.insert(
            "privacy_guarantee".into(),
            Value::String(PrivacyWitnessReceipt::GUARANTEE.to_string()),
        );
        out.insert("privacy_witness_verified".into(), Value::Bool(witness_valid));
        out.insert("receipt_sha256".into(), Value::String(receipt_hash));
        Ok(rec(out))
    }
}
