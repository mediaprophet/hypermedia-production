//! Unit tests for Wave 8 (Volume III Pillar 15, `#765–#805`, 41 morphisms).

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
fn vol3_pillar15_all_41_physics_quantum_robotics_morphisms_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    let ids = [
        "hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering",
        "hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system",
        "hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry",
        "hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs",
        "hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge",
        "qualia.physics.solve_compressible_euler_navier_stokes_shock_waves",
        "qualia.physics.step_discrete_element_granular_and_avalanche",
        "qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip",
        "qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics",
        "qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system",
        "qualia.matter.minimize_calphad_multicomponent_phase_diagram",
        "qualia.matter.evolve_polycrystal_sintering_and_grain_growth",
        "qualia.matter.solve_newman_porous_electrode_battery_and_corrosion",
        "qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe",
        "qualia.matter.solve_polymer_membrane_sorption_and_pervaporation",
        "qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover",
        "qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation",
        "qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography",
        "qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry",
        "qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd",
        "qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec",
        "qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz",
        "qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock",
        "qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport",
        "qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences",
        "qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph",
        "qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera",
        "qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging",
        "qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow",
        "qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors",
        "hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter",
        "hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller",
        "hypermedia.control.verify_hybrid_automata_and_stl_reachability",
        "hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation",
        "hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin",
        "hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc",
        "hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation",
        "hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse",
        "qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield",
        "qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue",
        "qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep",
    ];
    for id in ids {
        let res = host.invoke(id, &empty_args()).unwrap_or_else(|e| panic!("{id}: {e}"));
        let Value::Record(rec) = res else { panic!("{id} must return record") };
        assert!(rec.contains_key("receipt_sha256"), "{id} missing receipt_sha256");
    }

    // Fail-closed unknown arg check
    let mut bad = BTreeMap::new();
    bad.insert("bogus".into(), Value::I64(1));
    assert!(host
        .invoke("qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec", &Value::Record(bad))
        .is_err());
}
