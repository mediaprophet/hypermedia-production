//! Unit tests for Wave 11 (Volume III Pillar 18, `#903–#954`, 52 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const PILLAR18_IDS: &[&str] = &[
    "qualia.governance.audit_informatics_fiduciary_loyalty_care_confidentiality",
    "qualia.governance.tally_deliberative_quadratic_ranked_and_conviction_votes",
    "qualia.governance.enforce_indigenous_care_tk_bc_seasonal_and_kinship_protocols",
    "qualia.governance.reconcile_multijurisdictional_regulatory_and_safety_gates",
    "qualia.rights.compute_udhr27_derivative_lineage_royalty_waterfall",
    "qualia.rights.evaluate_purpose_time_embodiment_scoped_usage_grants",
    "qualia.rights.solve_transitive_license_algebra_compatibility",
    "qualia.rights.notarize_prior_art_and_counter_misappropriation_dossier",
    "qualia.cooperative.allocate_rochdale_patronage_dividends_and_capital_accounts",
    "qualia.cooperative.orchestrate_escrow_milestone_and_bill_of_lading_chain",
    "qualia.cooperative.match_commons_stewardship_bounties_and_peer_review",
    "qualia.cooperative.clear_multilateral_mutual_credit_cycles",
    "qualia.economics.solve_multiregional_leontief_exergy_material_footprint",
    "qualia.economics.clear_vcg_combinatorial_and_double_auction_markets",
    "qualia.economics.step_stock_flow_consistent_ecological_macroeconomics",
    "qualia.economics.evaluate_mutual_aid_actuarial_ruin_and_reinsurance_pool",
    "qualia.privacy.anonymize_voice_timbre_gait_skeleton_and_3d_lidar",
    "qualia.privacy.cloak_spatiotemporal_trajectories_and_tabular_k_anonymity",
    "qualia.privacy.present_unlinkable_selective_disclosure_credential",
    "qualia.privacy.audit_sanctuary_information_flow_taint_and_exfiltration",
    "qualia.crypto.ratchet_pq_mls_treekem_group_session",
    "qualia.crypto.execute_threshold_frost_and_pq_multisig_ceremony",
    "qualia.crypto.query_private_information_retrieval_pir_commons_index",
    "qualia.crypto.verify_merkle_transparency_gossip_and_inclusion",
    "qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate",
    "qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash",
    "qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain",
    "qualia.provenance.attest_reproducible_hermetic_build_slsa",
    "qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons",
    "qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional",
    "qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input",
    "qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope",
    "qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog",
    "qualia.container.mux_progressive_salience_foveated_hmc_stream",
    "qualia.container.verify_referential_closure_and_gc_orphan_chunks",
    "qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap",
    "qualia.network.multiplex_quic_webtransport_datagram_and_streams",
    "qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles",
    "qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf",
    "qualia.network.disseminate_plumtree_geographic_pubsub_gossip",
    "qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys",
    "qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute",
    "qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation",
    "qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals",
    "qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction",
    "qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes",
    "qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot",
    "qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive",
    "hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline",
    "qualia.interchange.normalize_library_of_congress_preservation_formats",
    "qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc",
    "qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound",
];

#[test]
fn vol3_pillar18_all_52_morphisms_deterministic_and_fail_closed() {
    assert_eq!(PILLAR18_IDS.len(), 52);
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
    for id in PILLAR18_IDS {
        let r1 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("default invocation failed for {id}: {e}"));
        let r2 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("repeat invocation failed for {id}: {e}"));
        match (&r1, &r2) {
            (Value::Record(m1), Value::Record(m2)) => {
                assert_eq!(m1.get("receipt_sha256"), m2.get("receipt_sha256"), "non-deterministic receipt for {id}");
            }
            _ => panic!("expected record for {id}"),
        }
        let mut bad = BTreeMap::new();
        bad.insert("unexpected_bogus_arg".into(), Value::I64(1));
        assert!(host.invoke(id, &Value::Record(bad)).is_err(), "{id} did not fail closed");
    }
}

#[test]
fn waves3_and_4_m3_binary_artifacts_verified() {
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

    // 1. Q42EMF64 v4 binary header (b"Q42EMF64") in Pillar 15 (#765)
    let emf = host
        .invoke("hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering", &empty)
        .unwrap();
    if let Value::Record(r) = emf {
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap() {
            assert_eq!(&res.bytes[..8], b"Q42EMF64");
        } else {
            panic!("expected Encoded EMF");
        }
    }

    // 2. OpenQASM 3.0 circuit in Pillar 15 (#785)
    let qasm = host
        .invoke("qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec", &empty)
        .unwrap();
    if let Value::Record(r) = qasm {
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap() {
            assert!(std::str::from_utf8(&res.bytes).unwrap().starts_with("OPENQASM 3.0;"));
        } else {
            panic!("expected Encoded OpenQASM");
        }
    }

    // 3. Real 3D Printing Arachne G-code + sealed .10d HOLO v2 in Pillar 16 (#848)
    let gcode = host
        .invoke("hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports", &empty)
        .unwrap();
    if let Value::Record(r) = gcode {
        assert_eq!(r.get("holo_v2_sealed"), Some(&Value::Bool(true)));
        if let Artifact::Encoded(res) = host.workspace.get(r.get("result_handle").unwrap()).unwrap() {
            assert!(std::str::from_utf8(&res.bytes).unwrap().contains("G21"));
        } else {
            panic!("expected Encoded G-code");
        }
    }

    // 4. Real FastCDC + Reed-Solomon GF(2^8) + BLAKE3 Bao + CBOR-LD in Pillar 18 (#948)
    let rs = host
        .invoke("qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes", &empty)
        .unwrap();
    if let Value::Record(r) = rs {
        assert!(r.get("blake3_bao_digest").is_some());
        assert!(r.get("rs_parity_handle").is_some());
        if let Artifact::Encoded(cbor) = host.workspace.get(r.get("cborld_handle").unwrap()).unwrap() {
            assert_eq!(&cbor.bytes[..3], &[0xD9, 0x05, 0x01]);
        } else {
            panic!("expected Encoded CBOR-LD");
        }
    }
}
