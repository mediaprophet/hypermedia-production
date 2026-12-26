//! Base QUDT v3.5.3 bounds constants — consts_02.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::ParamQudtBoundsSpec;

pub(super) const DECOMPILE_DOCS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("column_gutter_px", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 200.0),
];
pub(super) const KAN_GTOP_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fine_scale_layer", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 6.0),
    ParamQudtBoundsSpec::bounded_f64("fine_energy_j", "http://qudt.org/vocab/unit/J", 0.0, 1.0e12),
];
pub(super) const EGRAPH_SMT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("egraph_max_iters", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ParamQudtBoundsSpec::bounded_f64("eclass_cap", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 262_144.0),
];
pub(super) const OPENUSD_ABC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("meters_per_unit", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
];
pub(super) const SCI_FORMATS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 1.0, 10_000.0),
    ParamQudtBoundsSpec::bounded_f64("zone_or_channel_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
];
pub(super) const GERBER_SPICE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("trace_clearance_mm", "http://qudt.org/vocab/unit/MilliM", 0.01, 50.0),
    ParamQudtBoundsSpec::bounded_f64("resistor_ohm", "http://qudt.org/vocab/unit/OHM", 1.0e-3, 1.0e12),
    ParamQudtBoundsSpec::bounded_f64("ac_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e-3, 1.0e11),
];
pub(super) const MUSICXML_MEI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("divisions_per_quarter", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 960.0),
];
pub(super) const NURBS_AP242_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tessellation_steps", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 64.0),
    ParamQudtBoundsSpec::bounded_f64("pmi_flatness_tol_mm", "http://qudt.org/vocab/unit/MilliM", 1.0e-4, 10.0),
];
pub(super) const ARROW_PARQUET_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("predicate_min_val", "http://qudt.org/vocab/unit/UNITLESS", -1.0e12, 1.0e12),
];
pub(super) const PRB_SVBRDF_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_sdf_displacement_m", "http://qudt.org/vocab/unit/M", -0.5, 0.5),
    ParamQudtBoundsSpec::bounded_f64("target_roughness", "http://qudt.org/vocab/unit/UNITLESS", 0.04, 1.0),
];
pub(super) const AVM_FDTD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("freq_ghz", "http://qudt.org/vocab/unit/GigaHZ", 0.1, 300.0),
    ParamQudtBoundsSpec::bounded_f64("eps_max", "http://qudt.org/vocab/unit/UNITLESS", 1.5, 100.0),
];
pub(super) const ILRMA_RIR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0, 96_000.0),
    ParamQudtBoundsSpec::bounded_f64("room_length_m", "http://qudt.org/vocab/unit/M", 1.5, 50.0),
];
pub(super) const NS_CONTACT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("kinematic_viscosity_m2_s", "http://qudt.org/vocab/unit/M2-PER-SEC", 1.0e-6, 10.0),
    ParamQudtBoundsSpec::bounded_f64("normal_load_n", "http://qudt.org/vocab/unit/N", 0.1, 1.0e6),
];
pub(super) const VISCO_FWI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_vp_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 500.0, 9000.0),
    ParamQudtBoundsSpec::bounded_f64("freq_high_hz", "http://qudt.org/vocab/unit/HZ", 2.0, 200.0),
];
pub(super) const SIMP_EIGEN_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("youngs_modulus_gpa", "http://qudt.org/vocab/unit/GigaPA", 0.1, 500.0),
    ParamQudtBoundsSpec::bounded_f64("max_overhang_deg", "http://qudt.org/vocab/unit/DEG", 15.0, 80.0),
];
pub(super) const TRACT_PATCH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_f0_hz", "http://qudt.org/vocab/unit/HZ", 50.0, 1200.0),
    ParamQudtBoundsSpec::bounded_f64("target_f1_hz", "http://qudt.org/vocab/unit/HZ", 200.0, 1500.0),
];
pub(super) const GRAMMAR_ALLOM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("parent_radius_m", "http://qudt.org/vocab/unit/M", 0.001, 5.0),
    ParamQudtBoundsSpec::bounded_f64("crown_height_m", "http://qudt.org/vocab/unit/M", 0.5, 120.0),
];
pub(super) const CNC_DEXEL_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stock_mm", "http://qudt.org/vocab/unit/MilliM", 5.0, 1000.0),
    ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
];
pub(super) const FORCEFIELD_KINETICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_r0_nm", "http://qudt.org/vocab/unit/NanoM", 0.05, 0.5),
    ParamQudtBoundsSpec::bounded_f64("target_ea_kj_mol", "http://qudt.org/vocab/unit/KiloJ-PER-MOL", 1.0, 500.0),
];
pub(super) const RNEA_MOCAP_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 2.0, 400.0),
    ParamQudtBoundsSpec::bounded_f64("segment_length_m", "http://qudt.org/vocab/unit/M", 0.05, 2.0),
];
pub(super) const INV_MATGRAPH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_roughness", "http://qudt.org/vocab/unit/UNITLESS", 0.04, 1.0),
    ParamQudtBoundsSpec::bounded_f64("target_micro_scale", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 20.0),
];
pub(super) const BOLTZMANN_CRAM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("beam_energy_mev", "http://qudt.org/vocab/unit/MegaEV", 1.0, 10_000.0),
    ParamQudtBoundsSpec::bounded_f64("decay_time_s", "http://qudt.org/vocab/unit/SEC", 1.0e-3, 1.0e12),
];
pub(super) const PIC_MHD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("b_field_t", "http://qudt.org/vocab/unit/T", 1.0e-6, 100.0),
    ParamQudtBoundsSpec::bounded_f64("major_radius_m", "http://qudt.org/vocab/unit/M", 0.1, 50.0),
];
pub(super) const DFT_3D_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bond_length_bohr", "http://qudt.org/vocab/unit/UNITLESS", 0.4, 8.0),
    ParamQudtBoundsSpec::bounded_f64("diis_damping", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 1.0),
];
pub(super) const MD_PME_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 10.0, 4000.0),
    ParamQudtBoundsSpec::bounded_f64("box_nm", "http://qudt.org/vocab/unit/NanoM", 0.5, 50.0),
];
pub(super) const CLINICAL_RECON_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("voxel_spacing_mm", "http://qudt.org/vocab/unit/MilliM", 0.1, 10.0),
];
pub(super) const HINES_NEURO_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dt_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.005, 1.0),
    ParamQudtBoundsSpec::bounded_f64("ephaptic_coupling_mv", "http://qudt.org/vocab/unit/MilliV", -10.0, 10.0),
];
pub(super) const WBPBPK_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("iv_dose_mg", "http://qudt.org/vocab/unit/MilliGM", 0.01, 50_000.0),
    ParamQudtBoundsSpec::bounded_f64("horizon_hours", "http://qudt.org/vocab/unit/HR", 0.25, 240.0),
];
pub(super) const MORPHO_BIO_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("growth_factor_g", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 4.0),
    ParamQudtBoundsSpec::bounded_f64("hill_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 6.0),
];
pub(super) const WOUND_SEIR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wound_radius_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
    ParamQudtBoundsSpec::bounded_f64("healing_days", "http://qudt.org/vocab/unit/DAY", 1.0, 180.0),
];
pub(super) const RESECTION_SUTURE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cautery_power_w", "http://qudt.org/vocab/unit/W", 0.0, 200.0),
    ParamQudtBoundsSpec::bounded_f64("suture_tension_n", "http://qudt.org/vocab/unit/N", 0.1, 80.0),
];
pub(super) const MOLDFLOW_CFRP_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("melt_temp_k", "http://qudt.org/vocab/unit/K", 350.0, 750.0),
    ParamQudtBoundsSpec::bounded_f64("packing_pressure_mpa", "http://qudt.org/vocab/unit/MegaPA", 1.0, 300.0),
];
pub(super) const CAM_5AXIS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
    ParamQudtBoundsSpec::bounded_f64("lead_angle_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 45.0),
];
pub(super) const GLACIOLOGY_OKADA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ice_thickness_m", "http://qudt.org/vocab/unit/M", 10.0, 5000.0),
    ParamQudtBoundsSpec::bounded_f64("fault_dip_deg", "http://qudt.org/vocab/unit/DEG", 5.0, 89.0),
];
pub(super) const TRAFFIC_EPANET_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pipe_diameter_m", "http://qudt.org/vocab/unit/M", 0.02, 5.0),
    ParamQudtBoundsSpec::bounded_f64("wave_celerity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 100.0, 1500.0),
];
pub(super) const UEB_BT1702_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("peak_luminance_nits", "http://qudt.org/vocab/unit/CD-PER-M2", 10.0, 10_000.0),
    ParamQudtBoundsSpec::bounded_f64("flash_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0, 60.0),
];
pub(super) const SFM_SLAM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rolling_shutter_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.0, 40.0),
    ParamQudtBoundsSpec::bounded_f64("focal_px", "http://qudt.org/vocab/unit/UNITLESS", 50.0, 10_000.0),
];
pub(super) const CHROMA_DEEP_EXR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("despill_strength", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ParamQudtBoundsSpec::bounded_f64("deep_thickness_m", "http://qudt.org/vocab/unit/M", 0.01, 100.0),
];
pub(super) const PATCHMATCH_POISSON_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("poisson_iterations", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 200.0),
];
pub(super) const FREQSEP_LIQUIFY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("warp_strength", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.45),
    ParamQudtBoundsSpec::bounded_f64("high_freq_gain", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 3.0),
];
pub(super) const OPTFLOW_DEFLICKER_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("retime_factor", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
];
pub(super) const SPLATS_3DGS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("opacity_prune_threshold", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 0.5),
];
pub(super) const SVGF_DENOISE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("atrous_levels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 5.0),
];
pub(super) const QUAD_CSG_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_quad_edge_m", "http://qudt.org/vocab/unit/M", 0.002, 2.0),
    ParamQudtBoundsSpec::bounded_f64("smooth_fillet_radius_m", "http://qudt.org/vocab/unit/M", 0.001, 1.0),
];
pub(super) const DQS_JIGGLE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("twist_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0, 360.0),
    ParamQudtBoundsSpec::bounded_f64("blend_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VISEME_FACS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 12.0, 120.0),
];
pub(super) const RBD_GLUE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("impact_impulse_ns", "http://qudt.org/vocab/unit/N-SEC", 0.1, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("glue_strength_n", "http://qudt.org/vocab/unit/N", 0.1, 1.0e6),
];
pub(super) const MODAL_GRANULAR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fundamental_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 4000.0),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.05, 4.0),
];
pub(super) const SOFA_ADM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
    ParamQudtBoundsSpec::bounded_f64("head_radius_m", "http://qudt.org/vocab/unit/M", 0.05, 0.14),
];
pub(super) const OPENTYPE_COLRV1_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("units_per_em", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 16_384.0),
    ParamQudtBoundsSpec::bounded_f64("wght_default", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000.0),
];
pub(super) const EPUB3_SMIL_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wcag_version", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 3.0),
];
pub(super) const OPENXR_FOVEA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fovea_inner_deg", "http://qudt.org/vocab/unit/DEG", 2.0, 45.0),
    ParamQudtBoundsSpec::bounded_f64("refresh_hz", "http://qudt.org/vocab/unit/HZ", 45.0, 240.0),
];
pub(super) const COMBUSTION_SOOT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ambient_temp_k", "http://qudt.org/vocab/unit/K", 200.0, 1200.0),
    ParamQudtBoundsSpec::bounded_f64("equivalence_ratio_phi", "http://qudt.org/vocab/unit/UNITLESS", 0.2, 3.0),
];
pub(super) const VISCOELASTIC_CH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("relaxation_time_s", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 100.0),
    ParamQudtBoundsSpec::bounded_f64("yield_stress_pa", "http://qudt.org/vocab/unit/PA", 0.0, 1.0e5),
];
pub(super) const KERR_GRRT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("kerr_spin_a_over_m", "http://qudt.org/vocab/unit/UNITLESS", -0.998, 0.998),
    ParamQudtBoundsSpec::bounded_f64("inclination_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 90.0),
];
pub(super) const LINDBLAD_MPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("t1_us", "http://qudt.org/vocab/unit/MicroSEC", 0.1, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("mps_bond_dim_chi", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
];
pub(super) const IPA_TKBC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("base_f0_hz", "http://qudt.org/vocab/unit/HZ", 60.0, 500.0),
];
pub(super) const REL_FRAMES_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("orbital_radius_m", "http://qudt.org/vocab/unit/M", 1.0e5, 1.0e16),
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 1.0e-3, 3.15576e9),
];
pub(super) const CR3BP_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mass_ratio_mu", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-7, 0.5),
];
pub(super) const MINKOWSKI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("spatial_separation_m", "http://qudt.org/vocab/unit/M", 0.0, 1.0e18),
];
pub(super) const ABERRATION_EMF_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("beta_v_over_c", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.9999),
    ParamQudtBoundsSpec::bounded_f64("rest_wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 0.01, 1.0e9),
];
pub(super) const CCSDS_BP7_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("polar_block_len", "http://qudt.org/vocab/unit/UNITLESS", 64.0, 4096.0),
    ParamQudtBoundsSpec::bounded_f64("one_way_light_time_s", "http://qudt.org/vocab/unit/SEC", 0.001, 1.0e9),
];
pub(super) const IAU_GEODESY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("latitude_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
    ParamQudtBoundsSpec::bounded_f64("altitude_m", "http://qudt.org/vocab/unit/M", -20_000.0, 1.0e8),
];
pub(super) const GPR_VOLATILES_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("radar_freq_mhz", "http://qudt.org/vocab/unit/MegaHZ", 1.0, 3_000.0),
    ParamQudtBoundsSpec::bounded_f64("surface_temp_k", "http://qudt.org/vocab/unit/K", 15.0, 450.0),
];
pub(super) const ECLSS_TWIN_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mission_days", "http://qudt.org/vocab/unit/DAY", 1.0, 36_500.0),
    ParamQudtBoundsSpec::bounded_f64("heat_load_w", "http://qudt.org/vocab/unit/W", 100.0, 5.0e7),
];
pub(super) const EM8_LINK_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("carrier_freq_ghz", "http://qudt.org/vocab/unit/GigaHZ", 1.0e-4, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("link_distance_km", "http://qudt.org/vocab/unit/KiloM", 0.001, 1.0e9),
];
pub(super) const SLM_CGH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 200.0, 20_000.0),
    ParamQudtBoundsSpec::bounded_f64("pixel_pitch_um", "http://qudt.org/vocab/unit/MicroM", 1.0, 100.0),
];
pub(super) const BSDF_SPD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("illuminant_temp_k", "http://qudt.org/vocab/unit/K", 1500.0, 25_000.0),
];
pub(super) const ULTRASONIC_HAPTIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("carrier_freq_hz", "http://qudt.org/vocab/unit/HZ", 20_000.0, 100_000.0),
    ParamQudtBoundsSpec::bounded_f64("focal_z_m", "http://qudt.org/vocab/unit/M", 0.03, 1.50),
];
pub(super) const TRIBOLOGY_INFRA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("roughness_ra_um", "http://qudt.org/vocab/unit/MicroM", 0.05, 5_000.0),
    ParamQudtBoundsSpec::bounded_f64("infrasound_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 19.99),
];
pub(super) const GCMS_KOVATS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("retention_time_min", "http://qudt.org/vocab/unit/MIN", 0.1, 240.0),
];
pub(super) const VOC_PLUME_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.1, 80.0),
    ParamQudtBoundsSpec::bounded_f64("downwind_distance_m", "http://qudt.org/vocab/unit/M", 1.0, 50_000.0),
];
pub(super) const GPCR_CHEMO_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("molecular_weight_da", "http://qudt.org/vocab/unit/DALTON", 16.0, 1_200.0),
];
pub(super) const BANDS_PHONON_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("hopping_t_ev", "http://qudt.org/vocab/unit/EV", 0.05, 20.0),
    ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 1.0, 5_000.0),
];
pub(super) const ENDF6_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("resonance_energy_ev", "http://qudt.org/vocab/unit/EV", 0.01, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 1.0, 10_000.0),
];
pub(super) const FGM_ISRU_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("part_height_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 2_000.0),
    ParamQudtBoundsSpec::bounded_f64("laser_power_w", "http://qudt.org/vocab/unit/W", 10.0, 50_000.0),
];
pub(super) const GDSII_OPC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("feature_width_nm", "http://qudt.org/vocab/unit/NanoM", 2.0, 100_000.0),
    ParamQudtBoundsSpec::bounded_f64("litho_wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 13.5, 436.0),
];
pub(super) const DC48V_MPPT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bus_nominal_v", "http://qudt.org/vocab/unit/V", 12.0, 800.0),
    ParamQudtBoundsSpec::bounded_f64("load_power_w", "http://qudt.org/vocab/unit/W", 1.0, 1.0e6),
];
pub(super) const BATTERY_EIS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("nominal_capacity_ah", "http://qudt.org/vocab/unit/A-HR", 0.1, 10_000.0),
    ParamQudtBoundsSpec::bounded_f64("probe_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e-3, 1.0e5),
];
pub(super) const PINCH_HEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delta_t_min_k", "http://qudt.org/vocab/unit/K", 1.0, 200.0),
];
pub(super) const NDT_NIYAMA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("part_span_mm", "http://qudt.org/vocab/unit/MilliM", 2.0, 10_000.0),
];
pub(super) const EPIGENOMICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("chronological_age_yr", "http://qudt.org/vocab/unit/YR", 0.0, 130.0),
];
pub(super) const HD_EMG_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 250.0, 10_000.0),
];
pub(super) const MSK_CAL_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("subject_stature_m", "http://qudt.org/vocab/unit/M", 0.45, 2.50),
    ParamQudtBoundsSpec::bounded_f64("subject_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 2.5, 300.0),
];
pub(super) const WATERSHED_EDNA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("soil_capacity_mm", "http://qudt.org/vocab/unit/MilliM", 10.0, 2_000.0),
];
pub(super) const ZK_BIO_ANCHOR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("error_tolerance_bits", "http://qudt.org/vocab/unit/BIT", 1.0, 64.0),
];
pub(super) const ANTI_SURV_SHACL_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("violation_limit", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.0),
];
pub(super) const BC_GENOMICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("benefit_sharing_bps", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10_000.0),
];
pub(super) const SPACEFLIGHT_BIO_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mission_days", "http://qudt.org/vocab/unit/DAY", 1.0, 3_650.0),
];
pub(super) const STATUTE_Q42_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sentinel_budget_mib", "http://qudt.org/vocab/unit/MebiBYTE", 1.0, 42.0),
];
pub(super) const FIDUCIARY_GUARD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delegation_ttl_hours", "http://qudt.org/vocab/unit/HR", 0.0, 8_760.0),
];
pub(super) const PQ_VC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("persona_isolation", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0),
];
pub(super) const RECOUPMENT_SM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("obligation_pool_target_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e12),
];
pub(super) const SBOM_HBOM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("software_crate_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100_000.0),
];
pub(super) const POLYCENTRIC_LEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("english_pivot_allowed", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.0),
];
pub(super) const ORAL_HISTORY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1, 86_400.0),
];
pub(super) const TREATY_ESCROW_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("allocated_quota_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e12),
];
pub(super) const PULSE_AURA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tick_budget", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 50_000_000.0),
];
pub(super) const SNN_P64_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dt_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.05, 5.0),
];
pub(super) const NEUROSYM_Q42_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("conformal_alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 0.50),
];
pub(super) const ANVIL_FPGA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("clock_period_ns", "http://qudt.org/vocab/unit/NanoSEC", 0.5, 10_000.0),
];
pub(super) const ANVIL_QASM3_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("qubit_budget", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 10_000.0),
];
pub(super) const DNA_FOUNTAIN_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("gc_content_pct", "http://qudt.org/vocab/unit/PERCENT", 45.0, 55.0),
];
pub(super) const QUARTZ_5D_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("voxel_pitch_um", "http://qudt.org/vocab/unit/MicroM", 0.2, 20.0),
    ParamQudtBoundsSpec::bounded_f64("wafer_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 5.0, 300.0),
];
pub(super) const MILLENNIAL_BOOT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("decoder_binary_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 32_768.0),
];
pub(super) const VOL3_P13_629_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("origin_lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
    ParamQudtBoundsSpec::bounded_f64("origin_lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
];
pub(super) const VOL3_P13_630_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("planet_radius_m", "http://qudt.org/vocab/unit/M", 1000.0, 1.0e9),
    ParamQudtBoundsSpec::bounded_f64("observer_altitude_m", "http://qudt.org/vocab/unit/M", 0.05, 5.0e7),
];
pub(super) const VOL3_P13_631_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("observer_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("cell_size_m", "http://qudt.org/vocab/unit/M", 8.0, 100000.0),
];
pub(super) const VOL3_P13_632_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("near_entities", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("far_entities", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100000.0),
];
pub(super) const VOL3_P13_633_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("entity_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("lease_epoch", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000000000.0),
];
