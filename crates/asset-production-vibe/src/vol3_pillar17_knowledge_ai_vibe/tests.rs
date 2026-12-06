//! Unit tests for Wave 10 (Volume III Pillar 17, `#851–#902`, 52 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const PILLAR17_IDS: &[&str] = &[
    "qualia.knowledge.evaluate_sparql12_property_paths_and_aggregates",
    "qualia.knowledge.classify_owl2_el_rl_description_logic_ontology",
    "qualia.knowledge.resolve_aspic_dung_argumentation_and_agm_revision",
    "qualia.knowledge.align_ontologies_and_map_structural_analogies",
    "qualia.inference.decode_cfg_shacl_qudt_constrained_p64_stream",
    "qualia.inference.execute_medusa_eagle_speculative_tree_verification",
    "qualia.inference.plan_active_inference_expected_free_energy_pomdp",
    "qualia.inference.consolidate_episodic_journal_to_semantic_q42",
    "qualia.epistemics.verify_verbatim_span_and_context_entailment",
    "qualia.epistemics.fuse_josang_subjective_logic_dependent_sources",
    "qualia.epistemics.trace_vim_gum_metrological_calibration_uncertainty",
    "qualia.epistemics.stress_test_premise_fragility_and_abductive_hypotheses",
    "qualia.q42.query_bitemporal_valid_and_transaction_time_slice",
    "qualia.q42.index_4d_hilbert_rtree_spatiotemporal_nquins",
    "qualia.q42.compact_and_rekey_q42lex_v4_dictionary",
    "qualia.q42.three_way_merge_named_graphs_with_semantic_conflict_ast",
    "qualia.graph.mine_vf3_subgraph_isomorphism_and_frequent_motifs",
    "qualia.graph.analyze_link_streams_and_temporal_community_evolution",
    "qualia.graph.canonicalize_rdfc10_and_selective_merkle_proof",
    "qualia.graph.compute_spectral_laplacian_alignment_and_ged",
    "qualia.linguistics.transduce_finite_state_morphology_and_polysynthetic_gloss",
    "qualia.linguistics.parse_universal_dependencies_and_semantic_role_frames",
    "qualia.linguistics.reconstruct_diachronic_sound_laws_and_cognate_phylogeny",
    "qualia.linguistics.resolve_coreference_chains_and_rhetorical_structure_rst",
    "qualia.narrative.direct_dramatic_tension_arc_and_social_physics",
    "qualia.narrative.maintain_epistemic_npc_belief_and_rumor_propagation",
    "qualia.narrative.verify_procedural_quest_and_mystery_clue_solvability",
    "qualia.narrative.index_comparative_folklore_narratological_motifs",
    "qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence",
    "qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper",
    "qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load",
    "qualia.poet.branch_and_navigate_semantic_undo_provenance_dag",
    "qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects",
    "qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory",
    "qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript",
    "qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay",
    "qualia.vision.track_3d_multi_object_kalman_hungarian_reid",
    "qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals",
    "qualia.vision.estimate_monocular_metric_depth_and_surface_normals",
    "qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig",
    "hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas",
    "hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks",
    "hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton",
    "hypermedia.image.register_multimodal_medical_satellite_deformable_bspline",
    "qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag",
    "qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp",
    "qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence",
    "qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming",
    "qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer",
    "qualia.ai.finetune_local_lora_dora_under_renyi_dp",
    "qualia.ai.audit_canary_memorization_and_subgroup_calibration",
    "qualia.ai.curate_deduplicate_and_value_training_commons_shapley",
];

#[test]
fn vol3_pillar17_all_52_morphisms_deterministic_and_fail_closed() {
    assert_eq!(PILLAR17_IDS.len(), 52);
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
    for id in PILLAR17_IDS {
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
