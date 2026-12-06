//! Unit tests for Wave 9 (Volume III Pillar 16, `#806–#850`, 45 morphisms).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

const PILLAR16_IDS: &[&str] = &[
    "qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition",
    "qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus",
    "qualia.math.certify_interval_affine_and_taylor_model_enclosures",
    "qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics",
    "qualia.math.analyze_matroids_polya_symmetry_and_generating_functions",
    "qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering",
    "qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects",
    "qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging",
    "qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas",
    "qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets",
    "qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs",
    "qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper",
    "qualia.topology.decompose_hodge_helmholtz_harmonic_kforms",
    "qualia.topology.classify_knot_braid_invariants_and_polymer_writhe",
    "qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions",
    "qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh",
    "qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi",
    "qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility",
    "qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams",
    "qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics",
    "qualia.science.derive_buckingham_pi_dimensionless_groups_and_scaling",
    "qualia.science.audit_noether_conservation_symplecticity_and_entropy",
    "qualia.science.compute_sobol_indices_and_polynomial_chaos_uq",
    "qualia.science.certify_method_of_manufactured_solutions_order",
    "qualia.solvers.solve_sparse_amg_krylov_and_shift_invert_eigen",
    "qualia.solvers.integrate_stiff_imex_bdf_and_symplectic_dae",
    "qualia.solvers.solve_conic_socp_sdp_and_mixed_integer_branch_cut",
    "qualia.solvers.optimize_multiobjective_pareto_nsga3_and_mobo",
    "qualia.solvers.compress_hierarchical_hmatrix_fmm_and_tensor_train",
    "qualia.category.compose_wiring_diagram_operad_and_open_systems",
    "qualia.category.rewrite_attributed_cset_double_pushout_dpo",
    "qualia.category.evaluate_bidirectional_lens_prism_and_polynomial_coalgebra",
    "qualia.category.normalize_monoidal_string_diagram_and_frobenius_zx",
    "qualia.category.synchronize_grothendieck_indexed_multimodel_schema",
    "qualia.logic.model_check_ltl_ctl_and_timed_automata",
    "qualia.logic.resolve_defeasible_deontic_obligation_permission_norms",
    "qualia.logic.verify_separation_logic_capabilities_and_linear_ownership",
    "qualia.logic.evaluate_stratified_datalog_and_answer_set_programming",
    "qualia.logic.check_drat_frat_lfsc_and_inductive_proof_certificates",
    "hypermedia.vector.fit_clothoid_euler_spiral_and_log_aesthetic_curves",
    "hypermedia.vector.solve_exact_bezier_intersections_and_bitangents",
    "hypermedia.vector.compute_generalized_winding_number_and_green_moments",
    "hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports",
    "hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam",
    "hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam",
];

#[test]
fn vol3_pillar16_all_45_morphisms_deterministic_and_fail_closed() {
    assert_eq!(PILLAR16_IDS.len(), 45);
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
    for id in PILLAR16_IDS {
        let r1 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("default invocation failed for {id}: {e}"));
        let r2 = host
            .invoke(id, &empty)
            .unwrap_or_else(|e| panic!("repeat invocation failed for {id}: {e}"));
        match (&r1, &r2) {
            (Value::Record(m1), Value::Record(m2)) => {
                assert_eq!(
                    m1.get("receipt_sha256"),
                    m2.get("receipt_sha256"),
                    "non-deterministic receipt for {id}"
                );
            }
            _ => panic!("expected record for {id}"),
        }
        let mut bad = BTreeMap::new();
        bad.insert("unexpected_bogus_arg".into(), Value::I64(1));
        assert!(
            host.invoke(id, &Value::Record(bad)).is_err(),
            "{id} did not fail closed on unknown argument"
        );
    }
}
