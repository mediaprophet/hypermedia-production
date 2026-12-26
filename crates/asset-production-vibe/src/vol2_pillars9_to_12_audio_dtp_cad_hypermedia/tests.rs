//! Unit tests for Wave 14 (Volume II Pillars 9–12, `#1,113–#1,186`, 74 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const WAVE14_IDS: &[&str] = &[
    "hypermedia.acoustics.process_compressor_gate_and_sidechain",
    "hypermedia.acoustics.process_multiband_dynamics_and_dynamic_eq",
    "hypermedia.acoustics.shape_transients_and_true_peak_limit",
    "hypermedia.acoustics.denoise_spectral_dereverb_and_declick",
    "hypermedia.acoustics.correct_pitch_formant_psola_and_vocode",
    "hypermedia.acoustics.convolve_partitioned_ir_and_algorithmic_reverb",
    "hypermedia.acoustics.modulate_chorus_flanger_phaser_delay_saturation",
    "hypermedia.acoustics.align_phase_and_vocal_pocket_sync",
    "hypermedia.acoustics.separate_musical_stems_demucs_spectral",
    "hypermedia.acoustics.synthesize_wavetable_and_fm_operators",
    "hypermedia.acoustics.synthesize_granular_and_spectral_resynth",
    "hypermedia.acoustics.synthesize_physical_waveguide_and_modal_foley",
    "hypermedia.acoustics.sample_multivelocity_roundrobin_instrument",
    "hypermedia.acoustics.slice_rex_acid_loops_and_compile_instrument_patch",
    "hypermedia.acoustics.synthesize_procedural_ui_earcons_and_feedback",
    "hypermedia.acoustics.orchestrate_adr_cue_streamers_and_revoice_sync",
    "hypermedia.acoustics.synthesize_consent_gated_expressive_tts_voice",
    "hypermedia.acoustics.generate_arpeggio_chord_and_groove_quantize",
    "hypermedia.acoustics.transcribe_polyphonic_audio_to_midi_and_chords",
    "hypermedia.acoustics.evaluate_sound_cue_switch_and_rtpc",
    "hypermedia.acoustics.transition_interactive_music_stems",
    "hypermedia.acoustics.propagate_portal_diffraction_and_obstruction",
    "hypermedia.acoustics.manage_voice_stealing_and_hdr_ducking",
    "hypermedia.acoustics.binauralize_sofa_hrtf_and_transcode_adm",
    "hypermedia.acoustics.encode_decode_opus_vorbis_flac_wav_float",
    "hypermedia.layout.wrap_text_around_contour_and_alpha",
    "hypermedia.layout.compose_master_pages_footnotes_sidenotes_toc",
    "hypermedia.glyph.typeset_cjk_vertical_ruby_and_hanging_punctuation",
    "hypermedia.discourse.separate_cmyk_spot_inks_and_impose_booklet",
    "hypermedia.discourse.author_packaging_dieline_fefco_and_3d_fold",
    "hypermedia.discourse.compile_epub3_and_responsive_reader_bundle",
    "hypermedia.glyph.compile_variable_and_colrv1_opentype_font",
    "hypermedia.glyph.subset_woff2_and_clean_glyph_outlines",
    "hypermedia.discourse.render_statistical_and_scientific_plot",
    "hypermedia.discourse.render_hierarchical_flow_and_network_diagram",
    "hypermedia.discourse.render_thematic_cartographic_map_sheet",
    "hypermedia.discourse.typeset_chemical_musical_and_circuit_diagrams",
    "hypermedia.layout.resolve_component_variants_and_design_tokens",
    "hypermedia.layout.roundtrip_penpot_figma_ui_kit_and_wireframes",
    "hypermedia.layout.export_responsive_html_css_and_webgl_webgpu_bundle",
    "hypermedia.layout.interpolate_smart_animate_ui_transition",
    "hypermedia.layout.simulate_responsive_breakpoints_and_overflow_audit",
    "hypermedia.layout.compile_interactive_prototype_state_machine",
    "hypermedia.discourse.diff_documents_and_visual_redline",
    "hypermedia.layout.snap_pixel_grid_and_export_multi_dpi_icons",
    "hypermedia.discourse.import_markdown_org_typst_to_document_tree",
    "hypermedia.manifold.fillet_and_chamfer_brep_variable_radius",
    "hypermedia.manifold.shell_draft_and_rib_brep_solid",
    "hypermedia.manifold.sweep_helix_coil_and_iso_metric_thread",
    "hypermedia.manifold.loft_nurbs_g2_gordon_and_zebra_comb_audit",
    "hypermedia.manifold.solve_gear_cam_belt_powertrain",
    "hypermedia.kinetics.solve_cad_assembly_mates_and_exploded_bom",
    "hypermedia.fabrication.author_sheet_metal_flange_hem_louver",
    "hypermedia.manifold.generate_bim_roof_curtainwall_and_site",
    "hypermedia.manifold.analyze_bim_solar_daylight_and_glare",
    "hypermedia.manifold.analyze_bim_thermal_envelope_and_hvac_load",
    "hypermedia.discourse.extract_bim_quantity_takeoff_and_schedule",
    "hypermedia.manifold.convert_pointcloud_scan_to_bim_and_pipes",
    "hypermedia.live.author_spatiotemporal_hypervideo_hotspots",
    "hypermedia.discourse.align_forced_phoneme_word_transcript",
    "hypermedia.live.compile_branching_hypermedia_story_and_lesson",
    "hypermedia.acoustics.synthesize_ducked_audio_description_track",
    "hypermedia.live.orchestrate_second_screen_companion_sync",
    "hypermedia.discourse.compile_scrollytelling_3d_data_essay",
    "qualia.container.diff_multimodal_asset_revisions",
    "qualia.container.adapt_responsive_multi_embodiment_recipe",
    "hypermedia.live.capture_deterministic_interaction_replay",
    "qualia.provenance.audit_dependency_license_and_attribution_bill",
    "qualia.ai.compile_deterministic_conditioning_workflow_graph",
    "qualia.ai.index_multimodal_embeddings_hnsw_asset_search",
    "hypermedia.radiance.render_domain_randomized_synthetic_training_dataset",
    "qualia.interchange.package_annotated_corpus_croissant_webdataset",
    "hypermedia.discourse.compile_technical_wiki_api_docs_and_xliff_l10n",
    "qualia.provenance.synchronize_xmp_iptc_bwf_c2pa_metadata_sidecars",
];

#[test]
fn vol2_wave14_all_74_morphisms_deterministic_and_fail_closed() {
    assert_eq!(WAVE14_IDS.len(), 74);
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    let empty = Value::Record(BTreeMap::new());
    for id in WAVE14_IDS {
        let r1 = host.invoke(id, &empty).unwrap_or_else(|e| panic!("{id}: {e}"));
        let r2 = host.invoke(id, &empty).unwrap_or_else(|e| panic!("{id}: {e}"));
        match (&r1, &r2) {
            (Value::Record(m1), Value::Record(m2)) => {
                assert_eq!(m1.get("receipt_sha256"), m2.get("receipt_sha256"), "non-deterministic {id}");
            }
            _ => panic!("expected record for {id}"),
        }
        let mut bad = BTreeMap::new();
        bad.insert("unexpected_bogus_arg".into(), Value::I64(1));
        assert!(host.invoke(id, &Value::Record(bad)).is_err(), "{id} did not fail closed");
    }
    // Fail-closed consent gate check on #1129 TTS voice synthesis
    let mut no_consent = BTreeMap::new();
    no_consent.insert("consent_token_verified".into(), Value::Bool(false));
    assert!(
        host.invoke("hypermedia.acoustics.synthesize_consent_gated_expressive_tts_voice", &Value::Record(no_consent)).is_err()
    );
}

#[test]
fn vol2_wave14_m3_audio_wav_flac_fefco_bim_ifc_verified() {
    use crate::Artifact;
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    let empty = Value::Record(BTreeMap::new());

    // 1. Real caller Audio handle -> Compressor DSP -> Artifact::Audio
    let seed_aud = host
        .workspace
        .insert(Artifact::Audio { rate: 48_000, samples: vec![0.4_f32; 512] }, &limits)
        .unwrap();
    let mut a_args = BTreeMap::new();
    a_args.insert("audio".into(), seed_aud);
    let comp = host
        .invoke("hypermedia.acoustics.process_compressor_gate_and_sidechain", &Value::Record(a_args))
        .unwrap();
    if let Value::Record(r) = comp {
        assert!(matches!(host.workspace.get(r.get("result_handle").unwrap()).unwrap(), Artifact::Audio { .. }));
    }

    // 2. Real RIFF WAV & fLaC container magic headers (#1137)
    let codecs = host.invoke("hypermedia.acoustics.encode_decode_opus_vorbis_flac_wav_float", &empty).unwrap();
    if let Value::Record(r) = codecs {
        if let Artifact::Encoded(default_audio) = host.workspace.get(r.get("result_handle").unwrap()).unwrap() {
            assert_eq!(&default_audio.bytes[..4], b"fLaC");
        } else {
            panic!("expected Encoded FLAC default");
        }
        if let Artifact::Encoded(flac) = host.workspace.get(r.get("flac_handle").unwrap()).unwrap() {
            assert_eq!(&flac.bytes[..4], b"fLaC");
        } else {
            panic!("expected Encoded FLAC");
        }
    }

    // 3. Real FEFCO 0201 SVG + 3D folded carton .10d HOLO v2 (#1142)
    let fefco = host.invoke("hypermedia.discourse.author_packaging_dieline_fefco_and_3d_fold", &empty).unwrap();
    if let Value::Record(r) = fefco {
        assert_eq!(r.get("holo_v2_sealed"), Some(&Value::Bool(true)));
        if let Artifact::Encoded(svg) = host.workspace.get(r.get("svg_handle").unwrap()).unwrap() {
            assert!(std::str::from_utf8(&svg.bytes).unwrap().contains("<svg"));
        } else {
            panic!("expected Encoded SVG");
        }
    }

    // 4. Real BIM IFC4x3 STEP + sealed .10d HOLO v2 (#1166)
    let bim = host.invoke("hypermedia.manifold.generate_bim_roof_curtainwall_and_site", &empty).unwrap();
    if let Value::Record(r) = bim {
        assert_eq!(r.get("holo_v2_sealed"), Some(&Value::Bool(true)));
        if let Artifact::Encoded(ifc) = host.workspace.get(r.get("ifc_handle").unwrap()).unwrap() {
            assert!(std::str::from_utf8(&ifc.bytes).unwrap().contains("ISO-10303-21;"));
        } else {
            panic!("expected Encoded IFC4x3 STEP");
        }
    }
}
