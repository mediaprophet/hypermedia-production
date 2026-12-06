//! Unit tests for Wave 4C (`WP-40`, #493–#497, #511) Tier-2 core containers & ABI hygiene.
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
fn wave_4c_qap_qar_and_qnf_containers_succeed() {
    // #493 .qap (QAP\0 v1 + QECP ML-DSA-87 + Ed25519)
    let r493 = invoke(
        "qualia.container.pack_and_verify_qap_package",
        make_args(&[
            ("qap_id", Value::String("poet.qap".into())),
            ("target_profile", Value::String("desktop".into())),
            ("entry_align_bytes", Value::I64(64)),
        ]),
    )
    .expect("#493 qap");
    let Value::Record(m493) = r493 else {
        panic!("expected record");
    };
    assert_eq!(m493.get("crc_verified"), Some(&Value::Bool(true)));
    assert_eq!(m493.get("all_entries_aligned"), Some(&Value::Bool(true)));
    assert_eq!(
        m493.get("qecp_mldsa87_ed25519_verified"),
        Some(&Value::Bool(true))
    );

    // collect != activate quarantine must fail closed
    assert!(invoke(
        "qualia.container.pack_and_verify_qap_package",
        make_args(&[("activate_immediately", Value::Bool(true))]),
    )
    .is_err());

    // #494 .qar (QAR\0 v1 bitemporal archive + Sentinel prune)
    let r494 = invoke(
        "qualia.container.archive_and_prune_bitemporal_qar",
        make_args(&[
            ("container_id", Value::String("evidence-2026".into())),
            ("version_sequence", Value::I64(1)),
        ]),
    )
    .expect("#494 qar");
    let Value::Record(m494) = r494 else {
        panic!("expected record");
    };
    assert_eq!(m494.get("chronology_verified"), Some(&Value::Bool(true)));
    assert_eq!(m494.get("recall_byte_exact"), Some(&Value::Bool(true)));
    assert_eq!(m494.get("qecp_custody_verified"), Some(&Value::Bool(true)));
    assert_eq!(
        m494.get("sentinel_budget_satisfied"),
        Some(&Value::Bool(true))
    );

    // Inverted chronology must fail closed
    assert!(invoke(
        "qualia.container.archive_and_prune_bitemporal_qar",
        make_args(&[
            ("original_created_at_unix", Value::I64(2000)),
            ("original_modified_at_unix", Value::I64(1000)),
        ]),
    )
    .is_err());

    // #495 .qnf (QNFNET01 v0.1 evidence bundle)
    let r495 = invoke(
        "qualia.network.seal_and_verify_qnf_evidence_bundle",
        make_args(&[("route_hop_count", Value::I64(4))]),
    )
    .expect("#495 qnf");
    let Value::Record(m495) = r495 else {
        panic!("expected record");
    };
    assert_eq!(m495.get("qnf_eval_consistent"), Some(&Value::Bool(true)));
    assert_eq!(
        m495.get("who_handle_planes_separated"),
        Some(&Value::Bool(true))
    );
    assert_eq!(m495.get("qecp_auth_verified"), Some(&Value::Bool(true)));
}

#[test]
fn wave_4c_shamir_q42j_hcf_and_abi_audit_succeed() {
    // #496 Shamir (k, n) .q42j backup & restore
    let r496 = invoke(
        "qualia.container.backup_and_restore_shamir_q42j",
        make_args(&[
            ("threshold_k", Value::I64(3)),
            ("total_shares_n", Value::I64(5)),
            ("transaction_count", Value::I64(4)),
        ]),
    )
    .expect("#496 shamir q42j");
    let Value::Record(m496) = r496 else {
        panic!("expected record");
    };
    assert_eq!(m496.get("quorum_dek_exact"), Some(&Value::Bool(true)));
    assert_eq!(
        m496.get("sub_quorum_information_theoretically_blind"),
        Some(&Value::Bool(true))
    );
    assert_eq!(m496.get("recovered_transactions"), Some(&Value::I64(4)));

    // #497 .hcf / yaml-ld-q42 <-> CBOR-LD compiler
    let r497 = invoke(
        "qualia.interchange.compile_hcf_and_yaml_ld_q42",
        make_args(&[]),
    )
    .expect("#497 hcf yaml-ld-q42");
    let Value::Record(m497) = r497 else {
        panic!("expected record");
    };
    assert_eq!(m497.get("cbor_ld_tag_verified"), Some(&Value::Bool(true)));
    assert_eq!(m497.get("roundtrip_lossless"), Some(&Value::Bool(true)));
    assert_eq!(
        m497.get("detected_schema"),
        Some(&Value::String("yaml-ld-q42/hcf".into()))
    );

    // #511 Live Provider QUDT bounds & Reversibility sidecar audit
    let r511 = invoke(
        "qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar",
        make_args(&[]),
    )
    .expect("#511 abi audit");
    let Value::Record(m511) = r511 else {
        panic!("expected record");
    };
    assert_eq!(m511.get("nquin48_parity_failures"), Some(&Value::I64(0)));
    assert_eq!(m511.get("craft_name_leaks"), Some(&Value::I64(0)));
    assert_eq!(m511.get("qudt_units_malformed"), Some(&Value::I64(0)));
    assert_eq!(
        m511.get("provider_manifest_within_limits"),
        Some(&Value::Bool(true))
    );
    if let Some(Value::I64(bounded)) = m511.get("bounded_morphisms") {
        assert!(*bounded >= 60, "expected expanded QUDT coverage, got {bounded}");
    } else {
        panic!("missing bounded_morphisms");
    }
}

#[test]
fn wave_4c_determinism_and_fail_closed_checks() {
    assert!(invoke(
        "qualia.container.pack_and_verify_qap_package",
        make_args(&[("entry_align_bytes", Value::I64(100))]), // not power of 2
    )
    .is_err());

    assert!(invoke(
        "qualia.container.backup_and_restore_shamir_q42j",
        make_args(&[("unknown_arg", Value::I64(1))]),
    )
    .is_err());

    let a = invoke(
        "qualia.container.pack_and_verify_qap_package",
        make_args(&[("qap_id", Value::String("wellfair.qap".into()))]),
    )
    .unwrap();
    let b = invoke(
        "qualia.container.pack_and_verify_qap_package",
        make_args(&[("qap_id", Value::String("wellfair.qap".into()))]),
    )
    .unwrap();
    if let (Value::Record(ma), Value::Record(mb)) = (a, b) {
        assert_eq!(ma.get("receipt_sha256"), mb.get("receipt_sha256"));
    } else {
        panic!("expected records");
    }
}
