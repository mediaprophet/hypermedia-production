//! Unit tests for Wave 7 (Volume III Pillar 14, `#691–#764`, 74 morphisms).

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn empty_args() -> Value {
    Value::Record(BTreeMap::new())
}

fn make_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
    AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits,
        cancel,
        work: 0,
    }
}

#[test]
fn vol3_pillar14_all_74_life_sciences_morphisms_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    let ids = [
        "qualia.biology.predict_multimer_backbone_and_idr_ensemble",
        "qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep",
        "qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters",
        "qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton",
        "qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics",
        "qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate",
        "qualia.genomics.align_reads_to_variation_pangenome_graph",
        "qualia.genomics.call_phased_variants_and_structural_rearrangements",
        "qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity",
        "qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome",
        "qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa",
        "qualia.genomics.design_and_audit_crispr_prime_guide_specificity",
        "qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling",
        "qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion",
        "qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis",
        "qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire",
        "qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics",
        "qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks",
        "qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves",
        "qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange",
        "qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact",
        "qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic",
        "qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance",
        "qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis",
        "qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation",
        "qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops",
        "qualia.neuro.transduce_retinal_photoreceptor_and_early_vision",
        "qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve",
        "qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles",
        "qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic",
        "qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity",
        "qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality",
        "qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow",
        "qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates",
        "qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting",
        "qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood",
        "qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank",
        "qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry",
        "qualia.zoology.step_kooijman_dynamic_energy_budget_life_history",
        "qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion",
        "qualia.zoology.project_species_sensory_umwelt_and_perceptual_world",
        "qualia.zoology.simulate_foraging_territoriality_home_range_and_migration",
        "qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence",
        "qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing",
        "qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy",
        "qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics",
        "qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade",
        "qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics",
        "qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades",
        "qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology",
        "qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue",
        "qualia.biosphere.step_forest_gap_succession_and_biome_biogeography",
        "qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy",
        "qualia.twin.map_gibsonian_affordance_surface_for_morphology",
        "qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds",
        "qualia.twin.ground_twin_state_from_sparse_field_telemetry",
        "qualia.twin.project_multi_standpoint_epistemic_twin_views",
        "qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse",
        "qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography",
        "qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing",
        "qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice",
        "qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan",
        "qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary",
        "qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision",
        "qualia.wellfair.track_pediatric_developmental_growth_and_immunization",
        "qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden",
        "qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation",
        "qualia.wellfare.match_zero_knowledge_community_support_entitlements",
        "qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation",
        "qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics",
        "qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states",
        "qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation",
        "qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load",
        "qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit",
    ];
    for id in ids {
        let res = host.invoke(id, &empty_args()).unwrap_or_else(|e| panic!("{id}: {e}"));
        let Value::Record(rec) = res else { panic!("{id} must return record") };
        assert!(rec.contains_key("receipt_sha256"), "{id} missing receipt_sha256");
    }

    // Fail-closed Sanctuary checks
    let mut no_consent = BTreeMap::new();
    no_consent.insert("sanctuary_selfhood_consent".into(), Value::Bool(false));
    assert!(host
        .invoke("qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary", &Value::Record(no_consent))
        .is_err());

    let mut off_dev = BTreeMap::new();
    off_dev.insert("local_sanctuary_eval".into(), Value::Bool(false));
    assert!(host
        .invoke("qualia.wellfare.match_zero_knowledge_community_support_entitlements", &Value::Record(off_dev))
        .is_err());
}
