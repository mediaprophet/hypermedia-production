//! Unit tests for Wave 4F (`WP-45`, `#537–#543`, `#574`).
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
fn wave_4f_categorical_smt_and_universal_interchange_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #537 10D GTOP pushout & multiscale Kan extensions
    let r537 = host
        .invoke(
            "qualia.category.compute_10d_gtop_pushout_and_multiscale_kan",
            &rec(vec![]),
        )
        .expect("#537 Kan");
    assert_eq!(get_i64(&r537, "pushout_cells"), 24);
    assert!(get_bool(&r537, "adjunction_verified"));
    assert!(get_bool(&r537, "nquin48_parity_verified"));

    // #538 CDCL(T) + E-Graph saturation
    let r538 = host
        .invoke(
            "qualia.logic.saturate_relational_egraph_and_smt_theories",
            &rec(vec![]),
        )
        .expect("#538 E-Graph");
    assert_eq!(get_str(&r538, "smt_status"), "SAT");
    assert!(get_bool(&r538, "cost_reduced"));
    assert!(get_i64(&r538, "egraph_merges") >= 2);

    // #539 OpenUSD LIVRPS & Alembic Ogawa
    let r539 = host
        .invoke(
            "hypermedia.interchange.roundtrip_openusd_livrps_and_alembic",
            &rec(vec![]),
        )
        .expect("#539 OpenUSD");
    assert!(get_bool(&r539, "holographic_v2_sealed"));
    assert!(get_bool(&r539, "has_variant_sets"));
    assert!(get_bool(&r539, "has_references"));

    // #540 CGNS / Exodus / SBML / EDF+
    for fmt in ["edf_plus", "bdf_plus", "sbml", "cgns"] {
        let r540 = host
            .invoke(
                "qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf",
                &rec(vec![("format", Value::String(fmt.into()))]),
            )
            .expect("#540 scientific interchange");
        assert!(get_bool(&r540, "roundtrip_verified"));
    }

    // #541 Gerber X3 / Touchstone / AC SPICE MNA
    let r541 = host
        .invoke(
            "hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice",
            &rec(vec![]),
        )
        .expect("#541 EDA/SPICE");
    assert!(get_bool(&r541, "drc_passed"));
    assert!(get_bool(&r541, "touchstone_passive"));
    assert!(get_bool(&r541, "gerber_x3_roundtrip_ok"));

    // #542 MusicXML 4.0 / MEI 5.1 / SMuFL
    let r542 = host
        .invoke(
            "hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl",
            &rec(vec![]),
        )
        .expect("#542 MusicXML/MEI");
    assert_eq!(get_i64(&r542, "note_count"), 2);
    assert_eq!(get_i64(&r542, "tuplet_count"), 1);
    assert_eq!(get_i64(&r542, "microtonal_alter_count"), 1);

    // #543 NURBS STEP AP242 PMI B-Rep
    let r543 = host
        .invoke(
            "hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep",
            &rec(vec![]),
        )
        .expect("#543 NURBS AP242");
    assert!(get_bool(&r543, "nurbs_entity_verified"));
    assert!(get_bool(&r543, "gdt_pmi_verified"));
    assert!(get_bool(&r543, "holographic_v2_sealed"));
    assert_eq!(get_i64(&r543, "triangle_count"), 128);

    // #574 Arrow IPC & Parquet PAR1
    let r574 = host
        .invoke(
            "hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube",
            &rec(vec![("predicate_min_val", Value::F64(0.5))]),
        )
        .expect("#574 Arrow/Parquet");
    assert!(get_bool(&r574, "par1_roundtrip_verified"));
    assert_eq!(get_i64(&r574, "row_count"), 4);
    assert_eq!(get_i64(&r574, "predicate_matched_rows"), 2);
}

#[test]
fn wave_4f_fail_closed_and_determinism() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // Fail-closed: invalid scale order in #537
    assert!(host
        .invoke(
            "qualia.category.compute_10d_gtop_pushout_and_multiscale_kan",
            &rec(vec![
                ("fine_scale_layer", Value::I64(1)),
                ("coarse_scale_layer", Value::I64(5)),
            ]),
        )
        .is_err());

    // Fail-closed: unknown arg rejection
    assert!(host
        .invoke(
            "hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep",
            &rec(vec![("unknown_param", Value::I64(1))]),
        )
        .is_err());

    // Determinism across repeated runs
    for op in [
        "qualia.category.compute_10d_gtop_pushout_and_multiscale_kan",
        "qualia.logic.saturate_relational_egraph_and_smt_theories",
        "hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep",
        "hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube",
    ] {
        let a = host.invoke(op, &rec(vec![])).unwrap();
        let b = host.invoke(op, &rec(vec![])).unwrap();
        assert_eq!(get_str(&a, "receipt_sha256"), get_str(&b, "receipt_sha256"));
    }
}
