//! Base QUDT v3.5.3 bounds constants — consts_01.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::ParamQudtBoundsSpec;

pub(super) const SDF_BRICK_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64(
        "resolution",
        "http://qudt.org/vocab/unit/UNITLESS",
        8.0,
        128.0,
    ),
    ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
];
pub(super) const SDFB_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("resolution", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 128.0),
    ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/M", 0.000_001_f32 as f64, 10.0),
    ParamQudtBoundsSpec::bounded_f64("narrow_band_voxels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
];
pub(super) const CUTAWAY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("slab_thickness_m", "http://qudt.org/vocab/unit/M", 0.0, f64::MAX),
];
pub(super) const MARINE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", f64::from_bits(1), 0.25),
];
pub(super) const DCA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", f64::from_bits(1), 0.05),
];
pub(super) const GARMENT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", 1e-4, 1.0 / 30.0),
    ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
    ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ParamQudtBoundsSpec::bounded_f64("max_initial_gap_m", "http://qudt.org/vocab/unit/M", f64::from_bits(1), f64::MAX),
];
pub(super) const WAVE_SPECTRUM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("depth_m", "http://qudt.org/vocab/unit/M", 0.05, 12_000.0),
    ParamQudtBoundsSpec::bounded_f64("period_m", "http://qudt.org/vocab/unit/M", 1.0, 100_000.0),
    ParamQudtBoundsSpec::bounded_f64("time_s", "http://qudt.org/vocab/unit/SEC", -1e8, 1e8),
    ParamQudtBoundsSpec::bounded_f64("choppiness", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
    ParamQudtBoundsSpec::bounded_f64("whitecap_jacobian", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 0.999),
];
pub(super) const SURROGATE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("degree", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 6.0),
];
pub(super) const ARTHROPOD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("thin_film_thickness_nm", "http://qudt.org/vocab/unit/NanoM", 40.0, 2500.0),
    ParamQudtBoundsSpec::bounded_f64("stride_length_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 5.0),
];
pub(super) const SKL2_ENTHESES_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("enthesis_radial_depth_d", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.08),
    ParamQudtBoundsSpec::bounded_f64("pulley_glide_radius_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 2.0),
];
pub(super) const COLLAR_WELD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("collar_blend_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 2.0),
    ParamQudtBoundsSpec::bounded_f64("pipe_exponent", "http://qudt.org/vocab/unit/UNITLESS", 1.1, 3.5),
];
pub(super) const MYCELIUM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("step_length_m", "http://qudt.org/vocab/unit/M", 1.0e-3, 1.0),
    ParamQudtBoundsSpec::bounded_f64("initial_modulus_gpa", "http://qudt.org/vocab/unit/GigaPA", 0.1, 25.0),
];
pub(super) const SLIME_LICHEN_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 10.0),
    ParamQudtBoundsSpec::bounded_f64("raindrop_impact_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 20.0),
];
pub(super) const HYDROMETEOR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rainfall_rate_mm_hr", "http://qudt.org/vocab/unit/MilliM-PER-HR", 0.0, 300.0),
    ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -70.0, 60.0),
];
pub(super) const WIND_FSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("air_density_kg_m3", "http://qudt.org/vocab/unit/KiloGM-PER-M3", 0.4, 1.6),
    ParamQudtBoundsSpec::bounded_f64("branch_length_m", "http://qudt.org/vocab/unit/M", 0.1, 40.0),
];
pub(super) const HYDRO_CAPILLARY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("water_depth_m", "http://qudt.org/vocab/unit/M", 0.0, 50.0),
    ParamQudtBoundsSpec::bounded_f64("fluid_shear_pa", "http://qudt.org/vocab/unit/PA", 0.0, 100.0),
];
pub(super) const ATMO_ELECTRO_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("e_field_v_m", "http://qudt.org/vocab/unit/V-PER-M", -2.0e5, 2.0e5),
    ParamQudtBoundsSpec::bounded_f64("wind_u_star_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 5.0),
];
pub(super) const PYRO_BOTANY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fireline_intensity_kw_m", "http://qudt.org/vocab/unit/KiloW-PER-M", 0.0, 1.0e5),
    ParamQudtBoundsSpec::bounded_f64("bark_thickness_m", "http://qudt.org/vocab/unit/M", 0.002, 0.25),
];
pub(super) const PEDOLOGY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("foot_radius_m", "http://qudt.org/vocab/unit/M", 0.01, 0.5),
    ParamQudtBoundsSpec::bounded_f64("lift_velocity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", -2.0, 5.0),
];
pub(super) const FAUNA_CPG_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-4, 200_000.0),
    ParamQudtBoundsSpec::bounded_f64("forward_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 60.0),
];
pub(super) const ECO_HORIZONS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("soil_psi_mpa", "http://qudt.org/vocab/unit/MegaPA", -10.0, 0.0),
    ParamQudtBoundsSpec::bounded_f64("leaf_temp_k", "http://qudt.org/vocab/unit/K", 260.0, 330.0),
];
pub(super) const TAXA_HOLOSONIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("distance_m", "http://qudt.org/vocab/unit/M", 1.0, 10_000.0),
    ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 24_000.0),
];
pub(super) const MY_AGENTS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("energy_millijoules", "http://qudt.org/vocab/unit/MilliJ", 0.0, 1.0e18),
    ParamQudtBoundsSpec::bounded_f64("compute_seconds", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e12),
];
pub(super) const OGG_OPUS_AAC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 96_000.0),
    ParamQudtBoundsSpec::bounded_f64("frequency_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20_000.0),
];
pub(super) const H264_DNX_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 1920.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 1080.0),
];
pub(super) const MPEGTS_MKV_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ParamQudtBoundsSpec::bounded_f64("pts_step_ns", "http://qudt.org/vocab/unit/NanoSEC", 1.0e6, 1.0e9),
];
pub(super) const TIMELINE_CEA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 23.0, 60.0),
];
pub(super) const FIDUCIARY_REVREC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("recognition_months", "http://qudt.org/vocab/unit/MO", 1.0, 120.0),
    ParamQudtBoundsSpec::bounded_f64("asset_life_months", "http://qudt.org/vocab/unit/MO", 1.0, 600.0),
];
pub(super) const OFFICE_CODECS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("flow_blocks", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
];
pub(super) const XCF_ORA_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 2048.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 2048.0),
];
pub(super) const ADSB_AIS_MVT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tile_z", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 22.0),
];
pub(super) const PDF_ACROFORM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("unembedded_font_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1024.0),
];
pub(super) const ACADEMIC_TEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bib_total_entries", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e5),
];
pub(super) const DECK_MORPH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 60.0),
    ParamQudtBoundsSpec::bounded_f64("progress_t", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const PDC_DAW_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 192_000.0),
    ParamQudtBoundsSpec::bounded_f64("tempo_bpm", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 300.0),
    ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
    ParamQudtBoundsSpec::bounded_f64("elevation_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
];
pub(super) const RF_CSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("carrier_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e8, 1.0e11),
    ParamQudtBoundsSpec::bounded_f64("sampling_rate_hz", "http://qudt.org/vocab/unit/HZ", 10.0, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("peak_velocity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 20.0),
];
pub(super) const DISTORT_32F_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
    ParamQudtBoundsSpec::bounded_f64("target_height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
    ParamQudtBoundsSpec::bounded_f64("blur_sigma", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 16.0),
];
pub(super) const SHAPE_BUILDER_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_spacing", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 256.0),
    ParamQudtBoundsSpec::bounded_f64("simplify_tolerance", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 64.0),
];
pub(super) const VECTOR_GPU_PROFILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 2048.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 2048.0),
    ParamQudtBoundsSpec::bounded_f64("tile_size", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 64.0),
];
pub(super) const STUDIO_PREVIEW_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 192_000.0),
    ParamQudtBoundsSpec::bounded_f64("max_duration_s", "http://qudt.org/vocab/unit/SEC", 0.01, 30.0),
    ParamQudtBoundsSpec::bounded_f64("max_peak_dbfs", "http://qudt.org/vocab/unit/DECIBEL", -60.0, 0.0),
];
pub(super) const QAP_PACK_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("entry_align_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 4096.0),
];
pub(super) const QAR_ARCHIVE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
    ParamQudtBoundsSpec::bounded_f64("version_sequence", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1_000_000.0),
];
pub(super) const QNF_BUNDLE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("route_hop_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
];
pub(super) const SHAMIR_Q42J_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("threshold_k", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 16.0),
    ParamQudtBoundsSpec::bounded_f64("total_shares_n", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 32.0),
];
pub(super) const HCF_YAML_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("namespace_id", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1_000_000.0),
];
pub(super) const ABI_AUDIT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("max_manifest_bytes", "http://qudt.org/vocab/unit/BYTE", 1.0, 8_388_608.0),
];
// Core baseline QUDT v3.5.3 ABI hygiene bounds
pub(super) const FPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 1.0, 240.0),
];
pub(super) const TARGET_FPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_fps", "http://qudt.org/vocab/unit/HZ", 1.0, 240.0),
    ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
];
pub(super) const ANATOMY_RAY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("max_dist", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
];
pub(super) const SWEEP_PROFILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
    ParamQudtBoundsSpec::bounded_f64("length", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
];
pub(super) const PBR_BAKE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("resolution", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 2048.0),
    ParamQudtBoundsSpec::bounded_f64("samples", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
];
pub(super) const SIM_ZONE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 1.0),
    ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
];
pub(super) const ADVECT_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_side", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 256.0),
    ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 10.0),
];
pub(super) const TERRAMECHANICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("contact_width_m", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
    ParamQudtBoundsSpec::bounded_f64("contact_length_m", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
];
pub(super) const FILLET_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("radius", "http://qudt.org/vocab/unit/M", 1.0e-5, 1000.0),
    ParamQudtBoundsSpec::bounded_f64("segments", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
];
pub(super) const RESAMPLE_LOCUS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
    ParamQudtBoundsSpec::bounded_f64("step_length", "http://qudt.org/vocab/unit/M", 1.0e-5, 1000.0),
];
pub(super) const TRIM_LOCUS_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("start", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ParamQudtBoundsSpec::bounded_f64("end", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const BEVEL_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
    ParamQudtBoundsSpec::bounded_f64("segments", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
];
pub(super) const INSET_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("thickness", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
    ParamQudtBoundsSpec::bounded_f64("depth", "http://qudt.org/vocab/unit/M", -100.0, 100.0),
];
pub(super) const SOLIDIFY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("thickness", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
    ParamQudtBoundsSpec::bounded_f64("offset", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.0),
];
pub(super) const SUBDIV_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("levels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 3.0),
    ParamQudtBoundsSpec::bounded_f64("crease", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const FEM_LBM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("youngs_modulus_pa", "http://qudt.org/vocab/unit/PA", 1.0, 1.0e13),
    ParamQudtBoundsSpec::bounded_f64("poisson_ratio", "http://qudt.org/vocab/unit/UNITLESS", -0.99, 0.499),
];
pub(super) const DRAPE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 0.1),
    ParamQudtBoundsSpec::bounded_f64("substeps", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
];
pub(super) const BLOCK_SIM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tstop", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 1.0e5),
    ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-5, 10.0),
];
pub(super) const CPM_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("trials", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100_000.0),
];
pub(super) const EBU_DAW_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20_000.0),
];
pub(super) const WIFI_CSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("breathing_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 2.0),
    ParamQudtBoundsSpec::bounded_f64("heart_hz", "http://qudt.org/vocab/unit/HZ", 0.4, 4.0),
];
pub(super) const BIO_CALIBRATE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stature_m", "http://qudt.org/vocab/unit/M", 0.3, 2.6),
];
pub(super) const FRACTURE_RISK_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("required_torque_nm", "http://qudt.org/vocab/unit/N-M", 0.0, 5000.0),
];
pub(super) const SPRITE_SHEET_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("columns", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 64.0),
];
pub(super) const RAW_HDR_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
];
pub(super) const CDL_GRADE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("saturation", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 4.0),
];
pub(super) const FLEX_GRID_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("container_width", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16_384.0),
    ParamQudtBoundsSpec::bounded_f64("container_height", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16_384.0),
];
pub(super) const VOX0_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
    ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
];
pub(super) const METAMER_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("nullspace_scale", "http://qudt.org/vocab/unit/UNITLESS", -2.0, 2.0),
];
pub(super) const SKETCH_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("target_length", "http://qudt.org/vocab/unit/M", 1.0e-4, 10_000.0),
];
pub(super) const BRUSH_EXPAND_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bristle_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ParamQudtBoundsSpec::bounded_f64("wetness", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const FRUSTUM_SYNC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rows", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
    ParamQudtBoundsSpec::bounded_f64("cols", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
];
pub(super) const DIEGETIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("viewport_width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
    ParamQudtBoundsSpec::bounded_f64("viewport_height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
];
pub(super) const PAGED_FOLIATION_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("columns", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 12.0),
];
pub(super) const XWING_QECP87_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("security_bits", "http://qudt.org/vocab/unit/BIT", 192.0, 256.0),
];
pub(super) const VAULT_V2_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("slot_payload_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 65_536.0),
];
pub(super) const BFV_CIRCUIT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("poly_modulus_degree", "http://qudt.org/vocab/unit/UNITLESS", 1024.0, 32_768.0),
];
pub(super) const TRIAD_DIRECTORY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
];
pub(super) const METER_4242_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("energy_joules", "http://qudt.org/vocab/unit/J", 0.0, 1.0e12),
    ParamQudtBoundsSpec::bounded_f64("time_seconds", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e9),
    ParamQudtBoundsSpec::bounded_f64("net_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 1.0e15),
];
pub(super) const COOP_ISO20022_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("quorum_m", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ParamQudtBoundsSpec::bounded_f64("quorum_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
];
pub(super) const POET_GALAXY_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("poincare_curvature", "http://qudt.org/vocab/unit/UNITLESS", -10.0, -0.05),
];
pub(super) const WELLFAIR_DYAD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("gestational_age_days", "http://qudt.org/vocab/unit/DAY", 1.0, 300.0),
];
pub(super) const VISIBLE_HUMAN_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("stature_mm", "http://qudt.org/vocab/unit/MilliM", 400.0, 2500.0),
];
pub(super) const RPPG_EVM_PAD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("simulated_pulse_bpm", "http://qudt.org/vocab/unit/BEAT-PER-MIN", 30.0, 240.0),
    ParamQudtBoundsSpec::bounded_f64("fps_hz", "http://qudt.org/vocab/unit/HZ", 15.0, 120.0),
];
pub(super) const DOM_AX1_DOSSIER_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("populated_rows", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 193.0),
];
pub(super) const P64_MOE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("page_bytes", "http://qudt.org/vocab/unit/BYTE", 4096.0, 65_536.0),
];
pub(super) const AETHER_HUD_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ui_node_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ParamQudtBoundsSpec::bounded_f64("holo_glyph_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
];
pub(super) const COLAB_WAVE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("replay_abs_tol", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.1),
];
pub(super) const SVG_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tolerance_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-4, 10.0),
];
pub(super) const DECOMPILE_10D_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("max_ring_bytes", "http://qudt.org/vocab/unit/BYTE", 1024.0, 134_217_728.0),
];
pub(super) const DECOMPILE_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("grid_width", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 256.0),
    ParamQudtBoundsSpec::bounded_f64("grid_height", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 256.0),
];
pub(super) const DECOMPILE_EMF_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("brick_dim", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 16.0),
    ParamQudtBoundsSpec::bounded_f64("dipole_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
];
pub(super) const DECODE_QAC_FLAC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0, 192_000.0),
    ParamQudtBoundsSpec::bounded_f64("channels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
];
pub(super) const UNPACK_HMC_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
];
pub(super) const LOTTIE_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("bezier_subdivisions", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
];
pub(super) const MTLX_DECOMPILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("materialx_version", "http://qudt.org/vocab/unit/UNITLESS", 1.38, 1.40),
];
pub(super) const URDF_3MF_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0, 1.0e6),
];
pub(super) const IFC43_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wall_length_m", "http://qudt.org/vocab/unit/M", 0.01, 10_000.0),
];
pub(super) const INVERT_LUT_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delta_e2000_max", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50.0),
    ParamQudtBoundsSpec::bounded_f64("lut_size", "http://qudt.org/vocab/unit/UNITLESS", 3.0, 33.0),
];
