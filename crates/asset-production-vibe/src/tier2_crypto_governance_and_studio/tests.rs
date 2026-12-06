//! Wave 4D (`WP-43`, `#498–#510`, `#512`) unit tests covering invocation,
//! round-trip verification, fail-closed safety/governance/bounds gates, and determinism.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn map_val(entries: Vec<(&str, Value)>) -> Value {
    let mut m = BTreeMap::new();
    for (k, v) in entries {
        m.insert(k.to_string(), v);
    }
    Value::Record(m)
}

fn get_bool(val: &Value, key: &str) -> bool {
    match val {
        Value::Record(m) => matches!(m.get(key), Some(Value::Bool(true))),
        _ => false,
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

fn get_i64(val: &Value, key: &str) -> i64 {
    match val {
        Value::Record(m) => match m.get(key) {
            Some(Value::I64(n)) => *n,
            _ => -1,
        },
        _ => -1,
    }
}

#[test]
fn wave_4d_crypto_pq_vault_and_bfv_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #498 CNSA 2.0 X-Wing + QECP ML-DSA-87 + SLH-DSA
    let r498 = host
        .invoke(
            "qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87",
            &map_val(vec![("security_bits", Value::I64(256))]),
        )
        .expect("#498 must succeed");
    assert!(get_bool(&r498, "mlkem768_roundtrip_verified"));
    assert!(get_bool(&r498, "xwing_hybrid_verified"));
    assert!(get_bool(&r498, "qecp_verified"));
    assert!(get_bool(&r498, "zero_rtt_blocked"));
    assert!(get_bool(&r498, "classical_only_rejected"));
    assert_eq!(get_i64(&r498, "qecp_bundle_bytes"), 7321);

    // #499 Anti-Coercion VaultContainerV2
    let r499 = host
        .invoke(
            "qualia.crypto.seal_anti_coercion_vault_v2",
            &map_val(vec![("slot_payload_bytes", Value::I64(256))]),
        )
        .expect("#499 must succeed");
    assert_eq!(get_i64(&r499, "slot_count"), 4);
    assert!(get_bool(&r499, "constant_shape_verified"));
    assert!(get_bool(&r499, "real_lane_verified"));
    assert!(get_bool(&r499, "decoy_lane_verified"));
    assert!(get_bool(&r499, "no_destructive_nuke_pin"));

    // #500 Exact Ring-LWE BFV Homomorphic Circuit (add + relinearized mul)
    let r500 = host
        .invoke(
            "qualia.crypto.evaluate_bfv_homomorphic_circuit",
            &map_val(vec![
                ("poly_modulus_degree", Value::I64(1024)),
                (
                    "lhs_slots",
                    Value::List(vec![Value::I64(7), Value::I64(-4), Value::I64(13)]),
                ),
                (
                    "rhs_slots",
                    Value::List(vec![Value::I64(5), Value::I64(9), Value::I64(-3)]),
                ),
            ]),
        )
        .expect("#500 must succeed");
    assert!(get_bool(&r500, "add_exact_verified"));
    assert!(get_bool(&r500, "relinearized_mul_verified"));
    assert_eq!(get_i64(&r500, "decrypted_mul_slot0"), 35);
    assert_eq!(get_i64(&r500, "he_ciphertext_ref_bytes"), 48);
}

#[test]
fn wave_4d_governance_economics_coop_and_dom_ax1_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #501 Triad & Relational Directory
    let r501 = host
        .invoke(
            "qualia.governance.validate_triad_and_relational_directory",
            &map_val(vec![]),
        )
        .expect("#501 must succeed");
    assert_eq!(get_str(&r501, "triad_class"), "Agent");
    assert!(get_bool(&r501, "owl_thing_rejected_for_persons"));
    assert!(get_bool(&r501, "nquin48_parity_verified"));

    // #502 5 Orthogonal Meters & 6 Ontological Currencies
    let r502 = host
        .invoke(
            "qualia.economics.meter_five_orthogonal_usage_and_six_currencies",
            &map_val(vec![]),
        )
        .expect("#502 must succeed");
    assert_eq!(get_i64(&r502, "orthogonal_meter_axes"), 5);
    assert_eq!(get_i64(&r502, "ontological_currencies_count"), 6);
    assert!(get_bool(&r502, "dimensional_firewall_intact"));
    assert_eq!(get_i64(&r502, "undisbursed_settled_cents"), 500_000);

    // #503 5-Rail Cooperative Settlement & ISO 20022
    let r503 = host
        .invoke(
            "qualia.cooperative.settle_five_rail_wallet_and_iso20022",
            &map_val(vec![]),
        )
        .expect("#503 must succeed");
    assert!(get_bool(&r503, "double_entry_balanced"));
    assert!(get_bool(&r503, "pool_funded_distinct_from_paid"));
    assert!(get_bool(&r503, "iso20022_roundtrip_verified"));
    assert_eq!(get_i64(&r503, "wallet_account_books"), 7);
    assert_eq!(get_i64(&r503, "suspended_queue_capacity"), 32);

    // #508 DOM-AX-1 & 193-Row 7-Layer Dossier
    let r508 = host
        .invoke(
            "qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier",
            &map_val(vec![]),
        )
        .expect("#508 must succeed");
    assert!(get_bool(&r508, "dom_ax1_compliant"));
    assert!(get_bool(&r508, "l6_quantum_physics_verified"));
    assert_eq!(get_i64(&r508, "total_dossier_rows"), 193);
}

#[test]
fn wave_4d_poet_wellfair_vision_p64_aether_and_colab_succeed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // #504 Poet Thoughtware Galaxy & Q42LEX v4
    let r504 = host
        .invoke(
            "qualia.poet.project_thoughtware_galaxy_and_utf_lexicon",
            &map_val(vec![]),
        )
        .expect("#504 must succeed");
    assert!(get_bool(&r504, "holographic_v2_sealed"));
    assert_eq!(get_i64(&r504, "q42lex_version"), 4);

    // #505 WellFair Maternal-Fetal Dyad & DigitalBirthRecord
    let r505 = host
        .invoke(
            "qualia.wellfair.model_maternal_fetal_dyad_and_birth_record",
            &map_val(vec![]),
        )
        .expect("#505 must succeed");
    assert!(get_bool(&r505, "dyad_validated"));
    assert!(get_bool(&r505, "birth_record_validated"));
    assert_eq!(get_str(&r505, "sensitivity_class"), "Sanctuary");
    assert_eq!(get_i64(&r505, "duty_of_inquiry_vectors_count"), 6);

    // #506 WellFair 17-System Visible Human Atlas 10D
    let r506 = host
        .invoke(
            "qualia.wellfair.compile_visible_human_17system_atlas_10d",
            &map_val(vec![]),
        )
        .expect("#506 must succeed");
    assert_eq!(get_i64(&r506, "canonical_system_inventory"), 17);
    assert_eq!(get_i64(&r506, "compiled_system_count"), 17);
    assert!(get_bool(&r506, "offline_clean_title_verified"));
    assert!(get_bool(&r506, "holographic_v2_sealed"));

    // #507 Consent-Gated rPPG / EVM / PAD
    let r507 = host
        .invoke(
            "qualia.vision.extract_consent_gated_rppg_evm_and_pad",
            &map_val(vec![
                ("consent_grant_id", Value::String("urn:q42:consent:rppg:001".into())),
                ("consent_active", Value::Bool(true)),
                ("simulated_pulse_bpm", Value::F64(75.0)),
            ]),
        )
        .expect("#507 must succeed with explicit active consent");
    assert!(get_bool(&r507, "consent_verified"));
    assert!(get_bool(&r507, "pad_liveness_attested"));

    // #509 .p64 v4 MoE + DeltaNet Cartridge
    let r509 = host
        .invoke(
            "qualia.compute.compile_p64_moe_and_deltanet_cartridge",
            &map_val(vec![]),
        )
        .expect("#509 must succeed");
    assert_eq!(get_str(&r509, "extension_magic"), "ETLMOE2");
    assert_eq!(get_i64(&r509, "extension_bytes"), 784);
    assert!(get_bool(&r509, "extension_crc_verified"));
    assert!(get_bool(&r509, "deltanet_ssm_enabled"));

    // #510 Aether 256-Node Holographic HUD & Glyph Substrate
    let r510 = host
        .invoke(
            "hypermedia.layout.compile_aether_holo_glyph_and_hud_256",
            &map_val(vec![]),
        )
        .expect("#510 must succeed");
    assert_eq!(get_i64(&r510, "max_ui_nodes"), 256);
    assert_eq!(get_i64(&r510, "holo_node_stride_bytes"), 96);
    assert_eq!(get_i64(&r510, "emf_cell_stride_bytes"), 64);
    assert!(get_bool(&r510, "bijective_picking_verified"));

    // #512 Colab Burst Quarantine Wave
    let r512 = host
        .invoke(
            "qualia.compute.orchestrate_colab_burst_quarantine_wave",
            &map_val(vec![]),
        )
        .expect("#512 must succeed");
    assert!(get_bool(&r512, "zero_sanctuary_verified"));
    assert!(get_bool(&r512, "qecp_mldsa87_verified"));
    assert!(get_bool(&r512, "quarantine_admitted"));
}

#[test]
fn wave_4d_fail_closed_gates_and_determinism() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };

    // Fail-closed: owl:Thing on natural person (#501)
    assert!(host
        .invoke(
            "qualia.governance.validate_triad_and_relational_directory",
            &map_val(vec![
                ("subject_kind", Value::String("natural_person".into())),
                ("declared_rdf_type", Value::String("owl:Thing".into())),
            ]),
        )
        .is_err());

    // Fail-closed: cross-currency conflation (#502)
    assert!(host
        .invoke(
            "qualia.economics.meter_five_orthogonal_usage_and_six_currencies",
            &map_val(vec![
                ("currency_kind", Value::String("hardware_meter_unit".into())),
                (
                    "target_currency_kind",
                    Value::String("reputation_attestation_weight".into()),
                ),
            ]),
        )
        .is_err());

    // Fail-closed: outbound lod.humanatlas.io dependency (#506)
    assert!(host
        .invoke(
            "qualia.wellfair.compile_visible_human_17system_atlas_10d",
            &map_val(vec![(
                "external_source_uri",
                Value::String("https://lod.humanatlas.io/graph/v1".into()),
            )]),
        )
        .is_err());

    // Fail-closed: missing consent grant (#507)
    assert!(host
        .invoke(
            "qualia.vision.extract_consent_gated_rppg_evm_and_pad",
            &map_val(vec![("consent_active", Value::Bool(false))]),
        )
        .is_err());

    // Fail-closed: DOM-AX-1 intenteco with manufacturing BOM (#508)
    assert!(host
        .invoke(
            "qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier",
            &map_val(vec![
                ("domain_org", Value::String("intenteco".into())),
                ("is_living_taxon", Value::Bool(true)),
                ("has_manufacturing_bom", Value::Bool(true)),
            ]),
        )
        .is_err());

    // Fail-closed: Sanctuary taint in Colab wave (#512)
    assert!(host
        .invoke(
            "qualia.compute.orchestrate_colab_burst_quarantine_wave",
            &map_val(vec![("sanctuary_tainted", Value::Bool(true))]),
        )
        .is_err());

    // Fail-closed: unknown argument rejection
    assert!(host
        .invoke(
            "qualia.crypto.evaluate_bfv_homomorphic_circuit",
            &map_val(vec![("bogus_param", Value::I64(1))]),
        )
        .is_err());

    // Determinism check on #499, #500, #509, #510
    for op in [
        "qualia.crypto.seal_anti_coercion_vault_v2",
        "qualia.crypto.evaluate_bfv_homomorphic_circuit",
        "qualia.compute.compile_p64_moe_and_deltanet_cartridge",
        "hypermedia.layout.compile_aether_holo_glyph_and_hud_256",
    ] {
        let a = host.invoke(op, &map_val(vec![])).unwrap();
        let b = host.invoke(op, &map_val(vec![])).unwrap();
        assert_eq!(get_str(&a, "receipt_sha256"), get_str(&b, "receipt_sha256"));
    }
}
