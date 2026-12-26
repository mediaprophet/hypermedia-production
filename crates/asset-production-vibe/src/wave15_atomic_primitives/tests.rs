//! Comprehensive verification tests for Wave 15 (`#1,187–#1,300`, 114 atomic composable morphisms).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Artifact, AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn with_host<F: FnOnce(&mut AssetHost<'_>)>(f: F) {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let workspace = AssetWorkspace::default();
    let mut host = AssetHost {
        workspace,
        inputs: &[],
        cancel: &cancel,
        limits: &limits,
        work: 0,
    };
    f(&mut host);
}

fn empty_rec() -> Value {
    Value::Record(BTreeMap::new())
}

fn rec_field<'a>(val: &'a Value, key: &str) -> &'a Value {
    match val {
        Value::Record(m) => m.get(key).unwrap_or_else(|| panic!("missing field '{key}' in {m:?}")),
        other => panic!("expected Record, got {other:?}"),
    }
}

fn str_field<'a>(val: &'a Value, key: &str) -> &'a str {
    match rec_field(val, key) {
        Value::String(s) => s.as_str(),
        other => panic!("expected String for '{key}', got {other:?}"),
    }
}

fn encoded_bytes<'a>(host: &'a AssetHost<'_>, handle: &Value) -> &'a [u8] {
    match host.workspace.get(handle).expect("workspace get") {
        Artifact::Encoded(r) => r.bytes.as_slice(),
        other => panic!("expected Encoded artifact, got {}", other.kind()),
    }
}

#[test]
fn wave15_all_114_atomic_morphisms_are_deterministic_and_fail_closed() {
    assert_eq!(crate::ontology::MORPHISMS.len(), 1300);
    let bogus = Value::Record(BTreeMap::from([("__bogus_arg__".into(), Value::I64(1))]));
    for m in &crate::ontology::MORPHISMS[1186..1300] {
        assert!(
            !m.morphism.contains("_and_"),
            "Wave 15 morphism {} must be atomic (no _and_)",
            m.id
        );
        with_host(|host| {
            let a = host
                .invoke(m.id, &empty_rec())
                .unwrap_or_else(|e| panic!("{} first invoke failed: {e}", m.id));
            let b = host
                .invoke(m.id, &empty_rec())
                .unwrap_or_else(|e| panic!("{} second invoke failed: {e}", m.id));
            assert_eq!(
                str_field(&a, "receipt_sha256"),
                str_field(&b, "receipt_sha256"),
                "non-deterministic receipt for {}",
                m.id
            );
            assert!(
                !str_field(&a, "receipt_sha256").is_empty(),
                "empty receipt for {}",
                m.id
            );
            let _ = rec_field(&a, "result_handle");
            assert!(
                host.invoke(m.id, &bogus).is_err(),
                "{} must fail closed on unknown argument",
                m.id
            );
        });
    }
}

#[test]
fn wave15_openexr_ktx2_tiff_binary_codec_round_trips() {
    with_host(|host| {
        // OpenEXR 2.0 RGBA16F
        let exr = host
            .invoke("hypermedia.radiance.encode_openexr", &empty_rec())
            .expect("encode_openexr");
        let exr_h = rec_field(&exr, "result_handle").clone();
        let exr_bytes = encoded_bytes(host, &exr_h);
        assert_eq!(&exr_bytes[0..4], &[0x76, 0x2F, 0x31, 0x01], "OpenEXR magic");
        let dec_exr = host
            .invoke(
                "hypermedia.radiance.decode_openexr",
                &Value::Record(BTreeMap::from([("source".into(), exr_h)])),
            )
            .expect("decode_openexr");
        assert_eq!(rec_field(&dec_exr, "width"), &Value::I64(64));
        assert_eq!(rec_field(&dec_exr, "height"), &Value::I64(64));

        // KTX2 v2.0 with mandatory 92-byte Basic DFD
        let ktx = host
            .invoke("hypermedia.radiance.encode_ktx2", &empty_rec())
            .expect("encode_ktx2");
        let ktx_h = rec_field(&ktx, "result_handle").clone();
        let ktx_bytes = encoded_bytes(host, &ktx_h);
        assert_eq!(
            &ktx_bytes[0..12],
            &[0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A]
        );
        assert_eq!(&ktx_bytes[48..52], &104u32.to_le_bytes(), "KTX2 dfdByteOffset");
        assert_eq!(&ktx_bytes[52..56], &92u32.to_le_bytes(), "KTX2 92B dfdByteLength");
        let dec_ktx = host
            .invoke(
                "hypermedia.radiance.decode_ktx2",
                &Value::Record(BTreeMap::from([("source".into(), ktx_h)])),
            )
            .expect("decode_ktx2");
        assert_eq!(rec_field(&dec_ktx, "width"), &Value::I64(64));
        assert_eq!(rec_field(&dec_ktx, "height"), &Value::I64(64));

        // TIFF 6.0 Baseline little-endian
        let tiff = host
            .invoke("hypermedia.radiance.encode_tiff", &empty_rec())
            .expect("encode_tiff");
        let tiff_h = rec_field(&tiff, "result_handle").clone();
        let tiff_bytes = encoded_bytes(host, &tiff_h);
        assert_eq!(&tiff_bytes[0..4], b"II*\0", "TIFF magic");
        let dec_tiff = host
            .invoke(
                "hypermedia.radiance.decode_tiff",
                &Value::Record(BTreeMap::from([("source".into(), tiff_h)])),
            )
            .expect("decode_tiff");
        assert_eq!(rec_field(&dec_tiff, "width"), &Value::I64(64));
        assert_eq!(rec_field(&dec_tiff, "height"), &Value::I64(64));
    });
}

#[test]
fn wave15_high_res_resample_and_focus_stack_brackets() {
    with_host(|host| {
        let res = host
            .invoke(
                "hypermedia.radiance.resample_lanczos",
                &Value::Record(BTreeMap::from([
                    ("width_px".into(), Value::I64(256)),
                    ("height_px".into(), Value::I64(192)),
                ])),
            )
            .expect("resample_lanczos 256x192");
        assert_eq!(rec_field(&res, "width_px"), &Value::I64(256));
        assert_eq!(rec_field(&res, "height_px"), &Value::I64(192));

        let b1 = rec_field(
            &host
                .invoke("hypermedia.radiance.gaussian_blur", &empty_rec())
                .expect("b1"),
            "result_handle",
        )
        .clone();
        let b2 = rec_field(
            &host
                .invoke("hypermedia.radiance.unsharp_mask", &empty_rec())
                .expect("b2"),
            "result_handle",
        )
        .clone();
        let stack = host
            .invoke(
                "hypermedia.radiance.focus_stack_laplacian",
                &Value::Record(BTreeMap::from([(
                    "brackets".into(),
                    Value::List(vec![b1, b2]),
                )])),
            )
            .expect("focus_stack_laplacian");
        assert_eq!(rec_field(&stack, "fused_bracket_count"), &Value::I64(2));
    });
}

#[test]
fn wave15_emf_v4_holo_10d_cborld_yaml_ld_cloth_and_gcode() {
    with_host(|host| {
        // Q42EMF64 v4
        let emf = host
            .invoke("hypermedia.electromagnetics.seal_q42emf64_v4", &empty_rec())
            .expect("seal_q42emf64_v4");
        let emf_h = rec_field(&emf, "result_handle").clone();
        let ver_emf = host
            .invoke(
                "hypermedia.electromagnetics.verify_q42emf64_v4",
                &Value::Record(BTreeMap::from([("source".into(), emf_h)])),
            )
            .expect("verify_q42emf64_v4");
        assert_eq!(rec_field(&ver_emf, "magic_verified"), &Value::Bool(true));
        assert_eq!(rec_field(&ver_emf, "entry_count"), &Value::I64(1));

        // Holographic 10D v2 (HOLO 0x0306)
        let h10 = host
            .invoke("hypermedia.manifold.seal_holo_10d", &empty_rec())
            .expect("seal_holo_10d");
        let h10_h = rec_field(&h10, "result_handle").clone();
        let ver_10d = host
            .invoke(
                "hypermedia.manifold.verify_holo_10d",
                &Value::Record(BTreeMap::from([("source".into(), h10_h)])),
            )
            .expect("verify_holo_10d");
        assert_eq!(rec_field(&ver_10d, "holo_v2_present"), &Value::Bool(true));

        // WCTS-0002 CBOR-LD (0xD9 0x05 0x01)
        let cb = host
            .invoke("hypermedia.discourse.encode_wcts_cborld", &empty_rec())
            .expect("encode_wcts_cborld");
        let cb_h = rec_field(&cb, "result_handle").clone();
        let cb_bytes = encoded_bytes(host, &cb_h);
        assert_eq!(&cb_bytes[0..3], &[0xD9, 0x05, 0x01], "W3C CBOR-LD tag");

        // yaml-ld-q42 compilation
        let yld = host
            .invoke("qualia.interchange.compile_yaml_ld_q42", &empty_rec())
            .expect("compile_yaml_ld_q42");
        match rec_field(&yld, "quin_count") {
            Value::I64(n) => assert!(*n > 0, "expected quin_count > 0"),
            other => panic!("unexpected quin_count: {other:?}"),
        }

        // VBD cloth drape
        let cloth = host
            .invoke("hypermedia.manifold.drape_cloth_vbd", &empty_rec())
            .expect("drape_cloth_vbd");
        assert!(matches!(rec_field(&cloth, "fabric_density_kg_m2"), Value::F64(d) if *d > 0.0));
        let _ = rec_field(&cloth, "mesh_handle");

        // Mesh-to-G-code slicer
        let gcode = host
            .invoke("hypermedia.fabrication.slice_mesh_gcode", &empty_rec())
            .expect("slice_mesh_gcode");
        let gc_h = rec_field(&gcode, "result_handle").clone();
        let gc_text = std::str::from_utf8(encoded_bytes(host, &gc_h)).expect("utf8 gcode");
        assert!(gc_text.contains("G21"), "expected G21 mm mode");
        assert!(gc_text.contains("G1"), "expected G1 linear move");
    });
}
