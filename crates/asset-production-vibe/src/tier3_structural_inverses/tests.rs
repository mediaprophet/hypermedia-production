//! Unit tests for Wave 4E (`WP-44`, `#513–#523`, `#532`) Container & Format Structural Inverses.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn rec(entries: Vec<(&str, Value)>) -> Value {
    let mut m = BTreeMap::new();
    for (k, v) in entries {
        m.insert(k.to_string(), v);
    }
    Value::Record(m)
}

fn get_bool(val: &Value, key: &str) -> bool {
    matches!(val, Value::Record(m) if matches!(m.get(key), Some(Value::Bool(true))))
}

fn get_i64(val: &Value, key: &str) -> i64 {
    match val {
        Value::Record(m) => match m.get(key) {
            Some(Value::I64(n)) => *n,
            _ => -1,
        },
        _ => -1,
    }
}

fn get_str<'a>(val: &'a Value, key: &str) -> &'a str {
    match val {
        Value::Record(m) => match m.get(key) {
            Some(Value::String(s)) => s.as_str(),
            _ => "",
        },
        _ => "",
    }
}

#[test]
fn wave_4e_core_container_inverses_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #514 .10d decompile
    let r514 = host
        .invoke(
            "hypermedia.manifold.decompile_10d_to_workspace_handles",
            &rec(vec![]),
        )
        .expect("#514 .10d decompile");
    assert!(get_bool(&r514, "holo_v2_present"));
    assert!(get_i64(&r514, "triangle_count") >= 4);

    // #515 .m64 heightfield & strata decompile
    let r515 = host
        .invoke(
            "hypermedia.geodesy.decompile_m64_to_heightfield_and_strata",
            &rec(vec![]),
        )
        .expect("#515 .m64 decompile");
    assert!(get_bool(&r515, "blake3_trailer_verified"));
    assert_eq!(get_i64(&r515, "cell_count"), 64);
    assert_eq!(get_i64(&r515, "strata_layers"), 3);

    // #516 .emf field & dipoles decompile
    let r516 = host
        .invoke(
            "hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles",
            &rec(vec![]),
        )
        .expect("#516 .emf decompile");
    assert_eq!(get_i64(&r516, "voxel_count"), 512);
    assert!(get_bool(&r516, "schema134_vis_only_checked"));

    // #517 .qac / .wav / .flac decode
    let r517 = host
        .invoke(
            "hypermedia.acoustics.decode_qac_and_flac_to_multichannel",
            &rec(vec![]),
        )
        .expect("#517 .qac/.flac decode");
    assert!(get_bool(&r517, "checksum_verified"));
    assert_eq!(get_i64(&r517, "sample_rate_hz"), 48_000);

    // #518 .hmc unpack & delta apply
    let r518 = host
        .invoke(
            "qualia.container.unpack_hmc_and_apply_delta",
            &rec(vec![]),
        )
        .expect("#518 .hmc unpack & delta");
    assert!(get_bool(&r518, "semantic_model_q42_present"));
    assert!(get_bool(&r518, "all_entries_verified"));
}

#[test]
fn wave_4e_vector_lottie_materialx_lut_bim_and_docs_inverses_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #513 SVG import
    let r513 = host
        .invoke(
            "hypermedia.locus.import_svg_to_locus_and_gradient_tree",
            &rec(vec![]),
        )
        .expect("#513 SVG import");
    assert!(get_bool(&r513, "ccw_oriented"));
    assert_eq!(get_i64(&r513, "gradient_stop_count"), 2);

    // #519 Lottie import
    let r519 = host
        .invoke(
            "hypermedia.kinetics.import_lottie_and_retarget_vector",
            &rec(vec![]),
        )
        .expect("#519 Lottie import");
    assert_eq!(get_i64(&r519, "layer_count"), 1);
    assert_eq!(get_i64(&r519, "trim_paths_count"), 1);

    // #520 MaterialX / OpenPBR decompile
    let r520 = host
        .invoke(
            "hypermedia.surface.decompile_materialx_and_openpbr",
            &rec(vec![]),
        )
        .expect("#520 MaterialX decompile");
    assert!(get_bool(&r520, "cook_dag_compatible"));
    assert!(get_i64(&r520, "shader_node_count") >= 1);

    // #521 URDF / SDF / 3MF import
    for fmt in ["urdf", "sdf", "3mf"] {
        let r521 = host
            .invoke(
                "hypermedia.interchange.import_urdf_sdf_and_3mf",
                &rec(vec![("format", Value::String(fmt.into()))]),
            )
            .expect("#521 URDF/SDF/3MF import");
        assert!(get_bool(&r521, "holographic_v2_sealed"));
        assert!(get_i64(&r521, "triangle_count") >= 4);
    }

    // #522 IFC4.3 BIM to .10d with CSG opening
    let r522 = host
        .invoke("hypermedia.manifold.import_ifc4x3_bim_to_10d", &rec(vec![]))
        .expect("#522 IFC4.3 import");
    assert!(get_bool(&r522, "csg_opening_applied"));
    assert!(get_bool(&r522, "holographic_v2_sealed"));
    assert!(get_bool(&r522, "semantic_q42_parity_ok"));
    assert!(get_i64(&r522, "wall_count") >= 1);

    // #523 3D LUT inversion & ICC v4 fit
    let r523 = host
        .invoke(
            "hypermedia.radiance.invert_lut_and_fit_color_profile",
            &rec(vec![]),
        )
        .expect("#523 LUT inversion");
    assert!(get_bool(&r523, "cube_roundtrip_verified"));
    assert!(get_bool(&r523, "icc_v4_emitted"));

    // #532 Multi-column PDF / DOCX / PPTX tables decompile
    let r532 = host
        .invoke(
            "hypermedia.discourse.decompile_docx_pptx_and_pdf_tables",
            &rec(vec![]),
        )
        .expect("#532 PDF/DOCX/PPTX tables");
    assert_eq!(get_i64(&r532, "detected_columns"), 2);
    assert_eq!(get_i64(&r532, "table_row_count"), 2);
}

#[test]
fn wave_4e_fail_closed_and_determinism() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // Schema 134 VIS_ONLY refusal on thermal standpoint (#516)
    assert!(host
        .invoke(
            "hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles",
            &rec(vec![
                ("epistemic_vis_only", Value::Bool(true)),
                ("standpoint", Value::String("ThermalLwIr8To14Um".into())),
            ]),
        )
        .is_err());

    // Fail-closed HMC base SHA mismatch rollback (#518)
    assert!(host
        .invoke(
            "qualia.container.unpack_hmc_and_apply_delta",
            &rec(vec![(
                "expected_base_sha256",
                Value::String("0000000000000000000000000000000000000000000000000000000000000000".into()),
            )]),
        )
        .is_err());

    // Fail-closed unknown argument rejection
    assert!(host
        .invoke(
            "hypermedia.locus.import_svg_to_locus_and_gradient_tree",
            &rec(vec![("unknown_key", Value::I64(1))]),
        )
        .is_err());

    // Determinism across repeated calls
    for op in [
        "hypermedia.locus.import_svg_to_locus_and_gradient_tree",
        "hypermedia.manifold.decompile_10d_to_workspace_handles",
        "hypermedia.manifold.import_ifc4x3_bim_to_10d",
        "hypermedia.radiance.invert_lut_and_fit_color_profile",
    ] {
        let a = host.invoke(op, &rec(vec![])).unwrap();
        let b = host.invoke(op, &rec(vec![])).unwrap();
        assert_eq!(get_str(&a, "receipt_sha256"), get_str(&b, "receipt_sha256"));
    }
}
