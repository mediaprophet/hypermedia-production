//! Unit tests for Wave 4B (#476–#492) domain codec & studio morphisms.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn make_args(pairs: &[(&str, Value)]) -> Value {
    let mut map = BTreeMap::new();
    for (k, v) in pairs {
        map.insert((*k).to_string(), v.clone());
    }
    Value::Record(map)
}

fn invoke(op: &str, args: Value) -> Result<Value, String> {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    host.invoke(op, &args)
}

#[test]
fn wave_4b_media_broadcast_and_timeline_morphisms_succeed() {
    // #476 Ogg/Opus/AAC
    let r476 = invoke(
        "hypermedia.acoustics.decode_ogg_opus_and_aac",
        make_args(&[
            ("mode", Value::String("aac_roundtrip".into())),
            ("sample_rate_hz", Value::I64(48_000)),
            ("frame_count", Value::I64(2)),
        ]),
    )
    .expect("#476 decode_ogg_opus_and_aac");
    let Value::Record(m476) = r476 else {
        panic!("expected record");
    };
    assert_eq!(m476.get("packets_decoded"), Some(&Value::I64(2)));

    // #477 H.264/AVC and DNxHR
    let r477_dnx = invoke(
        "hypermedia.chronicle.decode_h264_avc_and_dnxhr",
        make_args(&[
            ("mode", Value::String("dnxhr".into())),
            ("width", Value::I64(64)),
            ("height", Value::I64(64)),
        ]),
    )
    .expect("#477 dnxhr");
    let Value::Record(m477) = r477_dnx else {
        panic!("expected record");
    };
    assert_eq!(m477.get("frames_decoded"), Some(&Value::I64(1)));
    let r477_h264 = invoke(
        "hypermedia.chronicle.decode_h264_avc_and_dnxhr",
        make_args(&[("mode", Value::String("h264".into()))]),
    )
    .expect("#477 h264 ready");
    assert!(matches!(r477_h264, Value::Record(_)));

    // #478 MPEG-TS and Matroska/WebM
    let r478 = invoke(
        "hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm",
        make_args(&[
            ("format", Value::String("both".into())),
            ("frame_count", Value::I64(4)),
        ]),
    )
    .expect("#478 mpegts & matroska");
    let Value::Record(m478) = r478 else {
        panic!("expected record");
    };
    assert_eq!(m478.get("mpegts_packets_verified"), Some(&Value::I64(6)));
    assert_eq!(m478.get("matroska_tracks"), Some(&Value::I64(2)));

    // #479 EDL/FCPXML/OTIO and CEA Captions
    let r479 = invoke(
        "hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions",
        make_args(&[
            ("source_format", Value::String("edl".into())),
            ("target_format", Value::String("fcpxml".into())),
            ("caption_source_format", Value::String("srt".into())),
            ("caption_target_format", Value::String("mcc".into())),
        ]),
    )
    .expect("#479 timeline & captions");
    let Value::Record(m479) = r479 else {
        panic!("expected record");
    };
    assert_eq!(m479.get("cea608_parity_verified"), Some(&Value::Bool(true)));
    assert_eq!(m479.get("clip_count"), Some(&Value::I64(2)));
}

#[test]
fn wave_4b_fiduciary_office_surface_and_locus_morphisms_succeed() {
    // #480 Fiduciary RevRec, Depreciation & Consolidation
    let r480 = invoke(
        "qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation",
        make_args(&[
            ("contract_total_cents", Value::I64(120_000)),
            ("recognition_months", Value::I64(12)),
            ("depreciation_method", Value::String("straight_line".into())),
        ]),
    )
    .expect("#480 fiduciary");
    let Value::Record(m480) = r480 else {
        panic!("expected record");
    };
    assert_eq!(m480.get("revrec_exact_reconciled"), Some(&Value::Bool(true)));
    assert_eq!(m480.get("trial_balance_balanced"), Some(&Value::Bool(true)));
    assert_eq!(m480.get("salvage_floor_preserved"), Some(&Value::Bool(true)));
    assert_eq!(m480.get("eliminated_rows"), Some(&Value::I64(1)));

    // #481 Office HTML/Markdown/RTF/XLSX
    let r481 = invoke(
        "hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx",
        make_args(&[
            ("source_format", Value::String("markdown".into())),
            ("target_format", Value::String("latex".into())),
        ]),
    )
    .expect("#481 office codecs");
    let Value::Record(m481) = r481 else {
        panic!("expected record");
    };
    assert_eq!(m481.get("xlsx_sheets"), Some(&Value::I64(1)));
    assert_eq!(m481.get("xlsx_rows"), Some(&Value::I64(3)));

    // #482 XCF / OpenRaster / Affinity
    let r482_ora = invoke(
        "hypermedia.surface.import_xcf_openraster_and_affinity",
        make_args(&[("format", Value::String("ora".into()))]),
    )
    .expect("#482 ora");
    let Value::Record(m482) = r482_ora else {
        panic!("expected record");
    };
    assert_eq!(m482.get("layer_count"), Some(&Value::I64(1)));
    let r482_xcf = invoke(
        "hypermedia.surface.import_xcf_openraster_and_affinity",
        make_args(&[("format", Value::String("xcf".into()))]),
    )
    .expect("#482 xcf");
    assert!(matches!(r482_xcf, Value::Record(_)));

    // #483 ADS-B / AIS / FileGDB / MIF / MVT / PMTiles
    let r483 = invoke(
        "hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt",
        make_args(&[("mode", Value::String("all".into()))]),
    )
    .expect("#483 geospatial telemetry");
    let Value::Record(m483) = r483 else {
        panic!("expected record");
    };
    assert_eq!(m483.get("adsb_icao"), Some(&Value::String("4840D6".into())));
    assert_eq!(m483.get("mvt_decoded"), Some(&Value::Bool(true)));
}

#[test]
fn wave_4b_discourse_deck_daw_and_rf_morphisms_succeed() {
    // #484 PDF AcroForm, XFDF, Preflight & PAdES B-B
    let r484 = invoke(
        "hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign",
        make_args(&[
            ("profile", Value::String("pdfa2b".into())),
            ("flatten", Value::Bool(true)),
        ]),
    )
    .expect("#484 pdf compliance");
    let Value::Record(m484) = r484 else {
        panic!("expected record");
    };
    assert_eq!(m484.get("preflight_compliant"), Some(&Value::Bool(true)));
    assert_eq!(m484.get("pades_verified"), Some(&Value::Bool(true)));
    assert_eq!(m484.get("flattened_fields"), Some(&Value::I64(3)));

    // #485 Bibliography & Academic TeX Review Proposals
    let r485 = invoke(
        "hypermedia.discourse.audit_bibliography_and_tex_review_proposals",
        make_args(&[]),
    )
    .expect("#485 academic tex");
    let Value::Record(m485) = r485 else {
        panic!("expected record");
    };
    assert_eq!(m485.get("bib_total_entries"), Some(&Value::I64(2)));
    assert_eq!(m485.get("suggestion_applied"), Some(&Value::Bool(true)));
    assert_eq!(
        m485.get("enriched_diagnostic_rule"),
        Some(&Value::String("missing-file".into()))
    );

    // #486 Presentation Deck Morph & Show Timeline
    let r486 = invoke(
        "hypermedia.layout.animate_deck_morph_and_show_timeline",
        make_args(&[("frame_count", Value::I64(5))]),
    )
    .expect("#486 deck morph");
    let Value::Record(m486) = r486 else {
        panic!("expected record");
    };
    assert_eq!(m486.get("morph_pair_count"), Some(&Value::I64(2)));
    assert_eq!(m486.get("link_url_safe"), Some(&Value::Bool(true)));

    // #487 PDC DAW Session, 7.1.4 VBAP & AIFF
    let r487 = invoke(
        "hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff",
        make_args(&[
            ("block_samples", Value::I64(1024)),
            ("azimuth_deg", Value::F64(45.0)),
            ("elevation_deg", Value::F64(10.0)),
        ]),
    )
    .expect("#487 pdc daw");
    let Value::Record(m487) = r487 else {
        panic!("expected record");
    };
    assert_eq!(m487.get("block_samples"), Some(&Value::I64(1024)));

    // #488 RF CSI DensePose & Fall Detection
    let r488 = invoke(
        "hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall",
        make_args(&[("peak_velocity_m_s", Value::F64(0.4))]),
    )
    .expect("#488 rf csi");
    let Value::Record(m488) = r488 else {
        panic!("expected record");
    };
    assert_eq!(m488.get("keypoint_count"), Some(&Value::I64(17)));
    assert_eq!(
        m488.get("privacy_witness_verified"),
        Some(&Value::Bool(true))
    );
}

#[test]
fn wave_4b_raster_vector_gpu_profile_and_preview_morphisms_succeed() {
    // #489 32f Spatial Operators
    let r489 = invoke(
        "hypermedia.radiance.distort_resample_and_quantize_32f",
        make_args(&[
            ("width", Value::I64(16)),
            ("height", Value::I64(16)),
            ("target_width", Value::I64(24)),
            ("target_height", Value::I64(24)),
            ("warp", Value::String("barrel".into())),
            ("filter", Value::String("lanczos3".into())),
            ("quantize_colors", Value::I64(16)),
        ]),
    )
    .expect("#489 distort 32f");
    let Value::Record(m489) = r489 else {
        panic!("expected record");
    };
    assert_eq!(m489.get("width"), Some(&Value::I64(24)));

    // #490 Vector Gestures, Shape Builder & Mosaic
    let r490 = invoke(
        "hypermedia.locus.recognize_gestures_and_shape_builder_planar",
        make_args(&[("gesture_kind", Value::String("rectangle".into()))]),
    )
    .expect("#490 shape builder");
    let Value::Record(m490) = r490 else {
        panic!("expected record");
    };
    assert_eq!(m490.get("mosaic_cell_count"), Some(&Value::I64(16)));

    // #491 Vector GPU/Hybrid Profile
    let r491 = invoke(
        "hypermedia.radiance.render_vector_gpu_hybrid_and_profile",
        make_args(&[
            ("width", Value::I64(64)),
            ("height", Value::I64(64)),
            ("backend", Value::String("hybrid_tiled".into())),
        ]),
    )
    .expect("#491 vector gpu profile");
    let Value::Record(m491) = r491 else {
        panic!("expected record");
    };
    assert_eq!(m491.get("tile_count"), Some(&Value::I64(16)));

    // #492 Bounded PCM & Pixel Surface Preview
    let r492 = invoke(
        "hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface",
        make_args(&[("dry_run", Value::Bool(true))]),
    )
    .expect("#492 preview");
    let Value::Record(m492) = r492 else {
        panic!("expected record");
    };
    assert_eq!(
        m492.get("effect_capability"),
        Some(&Value::String("HARDWARE_IO".into()))
    );
}

#[test]
fn wave_4b_fail_closed_and_determinism() {
    // Unknown argument must fail closed
    assert!(invoke(
        "hypermedia.acoustics.decode_ogg_opus_and_aac",
        make_args(&[("bogus_param", Value::I64(1))]),
    )
    .is_err());

    // Out-of-bounds QUDT parameter must fail closed
    assert!(invoke(
        "hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff",
        make_args(&[("tempo_bpm", Value::F64(999.0))]),
    )
    .is_err());

    // Determinism check: identical inputs -> identical SHA-256 receipt
    let a = invoke(
        "hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm",
        make_args(&[("frame_count", Value::I64(3))]),
    )
    .unwrap();
    let b = invoke(
        "hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm",
        make_args(&[("frame_count", Value::I64(3))]),
    )
    .unwrap();
    if let (Value::Record(ma), Value::Record(mb)) = (a, b) {
        assert_eq!(ma.get("receipt_sha256"), mb.get("receipt_sha256"));
    } else {
        panic!("expected records");
    }
}
