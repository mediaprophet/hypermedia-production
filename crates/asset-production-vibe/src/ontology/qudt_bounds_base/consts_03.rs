//! Base QUDT v3.5.3 bounds constants — consts_03.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::ParamQudtBoundsSpec;

pub(super) const VOL3_P13_634_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rtt_ms", "http://qudt.org/vocab/unit/MilliSEC", 1.0, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("tick_hz", "http://qudt.org/vocab/unit/HZ", 10.0, 240.0),
];
pub(super) const VOL3_P13_635_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("local_ops", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1000000.0),
    ParamQudtBoundsSpec::bounded_f64("remote_ops", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1000000.0),
];
pub(super) const VOL3_P13_636_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("observed_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("max_allowed_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.1, 10000.0),
];
pub(super) const VOL3_P13_637_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("speaker_distance_m", "http://qudt.org/vocab/unit/M", 0.1, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("wall_occlusion_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 60.0),
];
pub(super) const VOL3_P13_638_BOUNDS: &[ParamQudtBoundsSpec] = &[ParamQudtBoundsSpec::bounded_f64("deterministic", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0)];
pub(super) const VOL3_P13_639_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_population", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("carrying_capacity", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e8),
];
pub(super) const VOL3_P13_640_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("corridor_length_m", "http://qudt.org/vocab/unit/M", 5.0, 500000.0),
    ParamQudtBoundsSpec::bounded_f64("road_width_m", "http://qudt.org/vocab/unit/M", 1.0, 100.0),
];
pub(super) const VOL3_P13_641_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("footprint_area_m2", "http://qudt.org/vocab/unit/UNITLESS", 9.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("storeys", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 120.0),
];
pub(super) const VOL3_P13_642_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("precip_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 400.0),
    ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -80.0, 65.0),
];
pub(super) const VOL3_P13_643_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ecological_stress", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ParamQudtBoundsSpec::bounded_f64("weather_severity", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P13_644_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("observer_x_m", "http://qudt.org/vocab/unit/M", -1.0e7, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("observer_y_m", "http://qudt.org/vocab/unit/M", -1.0e7, 1.0e7),
];
pub(super) const VOL3_P13_645_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
    ParamQudtBoundsSpec::bounded_f64("lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
];
pub(super) const VOL3_P13_646_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lidar_elev_m", "http://qudt.org/vocab/unit/M", -11000.0, 9000.0),
    ParamQudtBoundsSpec::bounded_f64("lidar_sigma_m", "http://qudt.org/vocab/unit/M", 0.005, 50.0),
];
pub(super) const VOL3_P13_647_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dz_dx", "http://qudt.org/vocab/unit/UNITLESS", -10.0, 10.0),
    ParamQudtBoundsSpec::bounded_f64("dz_dy", "http://qudt.org/vocab/unit/UNITLESS", -10.0, 10.0),
];
pub(super) const VOL3_P13_648_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
    ParamQudtBoundsSpec::bounded_f64("lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
];
pub(super) const VOL3_P13_649_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("channel_width_m", "http://qudt.org/vocab/unit/M", 1.0, 5000.0),
    ParamQudtBoundsSpec::bounded_f64("curvature_inv_m", "http://qudt.org/vocab/unit/M", 1.0e-6, 0.5),
];
pub(super) const VOL3_P13_650_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("plate_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 64.0),
    ParamQudtBoundsSpec::bounded_f64("convergence_cm_yr", "http://qudt.org/vocab/unit/YR", 0.1, 30.0),
];
pub(super) const VOL3_P13_651_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("chunk_x", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
    ParamQudtBoundsSpec::bounded_f64("chunk_y", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
];
pub(super) const VOL3_P13_652_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("min_zoom", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 18.0),
    ParamQudtBoundsSpec::bounded_f64("max_zoom", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 18.0),
];
pub(super) const VOL3_P13_653_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("observer_height_m", "http://qudt.org/vocab/unit/M", 0.1, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("ridge_height_m", "http://qudt.org/vocab/unit/M", -500.0, 9000.0),
];
pub(super) const VOL3_P13_654_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("basin_area_km2", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("rainfall_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 500.0),
];
pub(super) const VOL3_P13_655_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("corridor_length_m", "http://qudt.org/vocab/unit/M", 10.0, 500000.0),
    ParamQudtBoundsSpec::bounded_f64("slope_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.0),
];
pub(super) const VOL3_P13_656_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("gnss_sigma_m", "http://qudt.org/vocab/unit/M", 0.1, 200.0),
    ParamQudtBoundsSpec::bounded_f64("cross_track_err_m", "http://qudt.org/vocab/unit/M", 0.0, 5000.0),
];
pub(super) const VOL3_P13_657_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("semi_major_au", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100.0),
    ParamQudtBoundsSpec::bounded_f64("eccentricity", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.95),
];
pub(super) const VOL3_P13_658_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("crater_diameter_m", "http://qudt.org/vocab/unit/M", 1.0, 2.5e6),
    ParamQudtBoundsSpec::bounded_f64("surface_gravity_m_s2", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 50.0),
];
pub(super) const VOL3_P13_659_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("solar_wind_v_km_s", "http://qudt.org/vocab/unit/SEC", 200.0, 3000.0),
    ParamQudtBoundsSpec::bounded_f64("proton_density_cm3", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 200.0),
];
pub(super) const VOL3_P13_660_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("planet_radius_rearth", "http://qudt.org/vocab/unit/UNITLESS", 0.2, 30.0),
    ParamQudtBoundsSpec::bounded_f64("star_radius_rsun", "http://qudt.org/vocab/unit/UNITLESS", 0.08, 50.0),
];
pub(super) const VOL3_P13_661_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("parallax_mas", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1000.0),
    ParamQudtBoundsSpec::bounded_f64("pm_ra_mas_yr", "http://qudt.org/vocab/unit/YR", -20000.0, 20000.0),
];
pub(super) const VOL3_P13_662_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("inertia_kg_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("slew_angle_deg", "http://qudt.org/vocab/unit/DEG", 0.1, 360.0),
];
pub(super) const VOL3_P13_663_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("k_sat_m_s", "http://qudt.org/vocab/unit/SEC", 1.0e-10, 1.0),
    ParamQudtBoundsSpec::bounded_f64("matric_head_m", "http://qudt.org/vocab/unit/M", -1000.0, 0.0),
];
pub(super) const VOL3_P13_664_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 60.0),
    ParamQudtBoundsSpec::bounded_f64("fuel_moisture_pct", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 40.0),
];
pub(super) const VOL3_P13_665_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("offshore_hs_m", "http://qudt.org/vocab/unit/M", 0.05, 30.0),
    ParamQudtBoundsSpec::bounded_f64("wave_period_s", "http://qudt.org/vocab/unit/SEC", 1.0, 30.0),
];
pub(super) const VOL3_P13_666_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -50.0, 60.0),
    ParamQudtBoundsSpec::bounded_f64("solar_w_m2", "http://qudt.org/vocab/unit/W-PER-M2", 0.0, 1300.0),
];
pub(super) const VOL3_P13_667_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("active_c_g_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50000.0),
    ParamQudtBoundsSpec::bounded_f64("slow_c_g_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200000.0),
];
pub(super) const VOL3_P13_668_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("city_distance_km", "http://qudt.org/vocab/unit/KiloM", 0.5, 500.0),
    ParamQudtBoundsSpec::bounded_f64("city_lumen_millions", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e6),
];
pub(super) const VOL3_P13_669_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("v_send_pu", "http://qudt.org/vocab/unit/UNITLESS", 0.80, 1.20),
    ParamQudtBoundsSpec::bounded_f64("v_recv_pu", "http://qudt.org/vocab/unit/UNITLESS", 0.80, 1.20),
];
pub(super) const VOL3_P13_670_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("free_flow_min", "http://qudt.org/vocab/unit/MIN", 0.5, 300.0),
    ParamQudtBoundsSpec::bounded_f64("demand_veh_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50000.0),
];
pub(super) const VOL3_P13_671_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mass_flow_kg_s", "http://qudt.org/vocab/unit/SEC", 0.1, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("t_supply_c", "http://qudt.org/vocab/unit/DEG_C", 5.0, 140.0),
];
pub(super) const VOL3_P13_672_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("baseline_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 200.0),
    ParamQudtBoundsSpec::bounded_f64("measured_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 200.0),
];
pub(super) const VOL3_P13_673_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("node_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("avg_edge_m", "http://qudt.org/vocab/unit/M", 5.0, 50000.0),
];
pub(super) const VOL3_P13_674_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("total_mass_tonnes", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 1.0e7),
    ParamQudtBoundsSpec::bounded_f64("vehicle_cap_tonnes", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 500.0),
];
pub(super) const VOL3_P13_675_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wind_stress_pa", "http://qudt.org/vocab/unit/PA", 0.0, 5.0),
    ParamQudtBoundsSpec::bounded_f64("latitude_deg", "http://qudt.org/vocab/unit/DEG", -89.5, 89.5),
];
pub(super) const VOL3_P13_676_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("wind_u10_m_s", "http://qudt.org/vocab/unit/SEC", 1.0, 60.0),
    ParamQudtBoundsSpec::bounded_f64("fetch_km", "http://qudt.org/vocab/unit/KiloM", 1.0, 10000.0),
];
pub(super) const VOL3_P13_677_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pco2_uatm", "http://qudt.org/vocab/unit/UNITLESS", 150.0, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("temp_c", "http://qudt.org/vocab/unit/DEG_C", -2.0, 38.0),
];
pub(super) const VOL3_P13_678_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ocean_depth_m", "http://qudt.org/vocab/unit/M", 5.0, 11000.0),
    ParamQudtBoundsSpec::bounded_f64("range_km", "http://qudt.org/vocab/unit/KiloM", 0.1, 20000.0),
];
pub(super) const VOL3_P13_679_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("pressure_hpa", "http://qudt.org/vocab/unit/UNITLESS", 850.0, 1080.0),
    ParamQudtBoundsSpec::bounded_f64("temp_k", "http://qudt.org/vocab/unit/K", 190.0, 340.0),
];
pub(super) const VOL3_P13_680_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cloud_water_g_kg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 15.0),
    ParamQudtBoundsSpec::bounded_f64("graupel_g_kg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
];
pub(super) const VOL3_P13_681_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("rain_rate_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 400.0),
    ParamQudtBoundsSpec::bounded_f64("lwc_g_m3", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 10.0),
];
pub(super) const VOL3_P13_682_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("mean_annual_temp_c", "http://qudt.org/vocab/unit/DEG_C", -40.0, 40.0),
    ParamQudtBoundsSpec::bounded_f64("seasonal_amp_c", "http://qudt.org/vocab/unit/DEG_C", 0.5, 35.0),
];
pub(super) const VOL3_P13_683_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("dip_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 89.0),
    ParamQudtBoundsSpec::bounded_f64("fault_throw_m", "http://qudt.org/vocab/unit/M", -2000.0, 2000.0),
];
pub(super) const VOL3_P13_684_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_aperture_mm", "http://qudt.org/vocab/unit/MilliM", 0.02, 50.0),
    ParamQudtBoundsSpec::bounded_f64("pco2_atm", "http://qudt.org/vocab/unit/UNITLESS", 0.0003, 0.2),
];
pub(super) const VOL3_P13_685_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("slope_deg", "http://qudt.org/vocab/unit/DEG", 1.0, 65.0),
    ParamQudtBoundsSpec::bounded_f64("voellmy_mu", "http://qudt.org/vocab/unit/UNITLESS", 0.02, 1.0),
];
pub(super) const VOL3_P13_686_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("sio2_wt_pct", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 90.0),
    ParamQudtBoundsSpec::bounded_f64("na2o_k2o_wt_pct", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
];
pub(super) const VOL3_P13_687_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("block_width_m", "http://qudt.org/vocab/unit/M", 20.0, 2000.0),
    ParamQudtBoundsSpec::bounded_f64("block_depth_m", "http://qudt.org/vocab/unit/M", 20.0, 2000.0),
];
pub(super) const VOL3_P13_688_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("lot_area_m2", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("boundary_setback_m", "http://qudt.org/vocab/unit/M", 0.5, 100.0),
];
pub(super) const VOL3_P13_689_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("axial_nodes", "http://qudt.org/vocab/unit/UNITLESS", 3.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("mean_step_depth", "http://qudt.org/vocab/unit/UNITLESS", 1.01, 100.0),
];
pub(super) const VOL3_P14_691_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("residue_count", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 20000.0),
    ParamQudtBoundsSpec::bounded_f64("chain_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
];
pub(super) const VOL3_P14_692_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("delta_h_kj_mol", "http://qudt.org/vocab/unit/UNITLESS", -250.0, 50.0),
    ParamQudtBoundsSpec::bounded_f64("t_delta_s_kj_mol", "http://qudt.org/vocab/unit/UNITLESS", -200.0, 100.0),
];
pub(super) const VOL3_P14_693_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("vmax_um_s", "http://qudt.org/vocab/unit/SEC", 0.01, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("substrate_um", "http://qudt.org/vocab/unit/MicroM", 0.0, 1.0e6),
];
pub(super) const VOL3_P14_694_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("kinesin_speed_um_s", "http://qudt.org/vocab/unit/SEC", 0.01, 10.0),
    ParamQudtBoundsSpec::bounded_f64("track_length_um", "http://qudt.org/vocab/unit/MicroM", 0.1, 100000.0),
];
pub(super) const VOL3_P14_695_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cyclin_b_level", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
    ParamQudtBoundsSpec::bounded_f64("dna_damage_score", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_696_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("atp_amp_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 50.0),
    ParamQudtBoundsSpec::bounded_f64("telomere_kb", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 25.0),
];
pub(super) const VOL3_P14_697_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("read_length_bp", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("mismatches", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5000.0),
];
pub(super) const VOL3_P14_698_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("alt_reads", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("total_depth", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 10000.0),
];
pub(super) const VOL3_P14_699_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("unspliced_u", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("spliced_s", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e6),
];
pub(super) const VOL3_P14_700_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("genomic_sep_kb", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("contact_exponent", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 2.0),
];
pub(super) const VOL3_P14_701_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("glucose_uptake_mmol_g_h", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100.0),
    ParamQudtBoundsSpec::bounded_f64("o2_uptake_mmol_g_h", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200.0),
];
pub(super) const VOL3_P14_702_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("off_target_mismatches", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10.0),
];
pub(super) const VOL3_P14_703_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ecm_stiffness_kpa", "http://qudt.org/vocab/unit/KiloPA", 0.1, 500.0),
    ParamQudtBoundsSpec::bounded_f64("ec50_kpa", "http://qudt.org/vocab/unit/KiloPA", 0.1, 100.0),
];
pub(super) const VOL3_P14_704_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("vegf_ng_ml", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 500.0),
    ParamQudtBoundsSpec::bounded_f64("vessel_radius_um", "http://qudt.org/vocab/unit/MicroM", 1.5, 500.0),
];
pub(super) const VOL3_P14_705_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("seed_cells", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
    ParamQudtBoundsSpec::bounded_f64("doubling_cycles", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
];
pub(super) const VOL3_P14_706_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("initial_kd_nm", "http://qudt.org/vocab/unit/NanoM", 0.01, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("selection_rounds", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100.0),
];
pub(super) const VOL3_P14_707_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("r0_pathogen", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 30.0),
    ParamQudtBoundsSpec::bounded_f64("drug_conc_ug_ml", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
];
pub(super) const VOL3_P14_708_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("intrinsic_tau_hr", "http://qudt.org/vocab/unit/HR", 22.0, 26.0),
    ParamQudtBoundsSpec::bounded_f64("melanopic_lux", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100000.0),
];
pub(super) const VOL3_P14_709_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("heart_rate_bpm", "http://qudt.org/vocab/unit/UNITLESS", 25.0, 240.0),
    ParamQudtBoundsSpec::bounded_f64("stroke_volume_ml", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 220.0),
];
pub(super) const VOL3_P14_710_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("tidal_vol_ml", "http://qudt.org/vocab/unit/UNITLESS", 100.0, 3000.0),
    ParamQudtBoundsSpec::bounded_f64("resp_rate_bpm", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 60.0),
];
pub(super) const VOL3_P14_711_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("f_max_n", "http://qudt.org/vocab/unit/N", 10.0, 50000.0),
    ParamQudtBoundsSpec::bounded_f64("activation", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_712_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("carb_g", "http://qudt.org/vocab/unit/GM", 0.0, 500.0),
    ParamQudtBoundsSpec::bounded_f64("fat_g", "http://qudt.org/vocab/unit/GM", 0.0, 300.0),
];
pub(super) const VOL3_P14_713_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("p_gc_mmhg", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 100.0),
    ParamQudtBoundsSpec::bounded_f64("p_bs_mmhg", "http://qudt.org/vocab/unit/UNITLESS", 5.0, 50.0),
];
pub(super) const VOL3_P14_714_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("glucose_mg_dl", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 600.0),
    ParamQudtBoundsSpec::bounded_f64("insulin_sensitivity", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 4.0),
];
pub(super) const VOL3_P14_715_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("metabolic_w", "http://qudt.org/vocab/unit/W", 40.0, 1500.0),
    ParamQudtBoundsSpec::bounded_f64("ambient_c", "http://qudt.org/vocab/unit/DEG_C", -50.0, 60.0),
];
pub(super) const VOL3_P14_716_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cortical_drive", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
    ParamQudtBoundsSpec::bounded_f64("d1_direct_gain", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 3.0),
];
pub(super) const VOL3_P14_717_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("luminance_cd_m2", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-5, 1.0e6),
    ParamQudtBoundsSpec::bounded_f64("pupil_diam_mm", "http://qudt.org/vocab/unit/MilliM", 1.5, 8.5),
];
pub(super) const VOL3_P14_718_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20000.0),
    ParamQudtBoundsSpec::bounded_f64("spl_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 130.0),
];
pub(super) const VOL3_P14_719_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("head_yaw_deg_s", "http://qudt.org/vocab/unit/SEC", -600.0, 600.0),
    ParamQudtBoundsSpec::bounded_f64("muscle_stretch_mm", "http://qudt.org/vocab/unit/MilliM", -50.0, 50.0),
];
pub(super) const VOL3_P14_720_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("synaptic_glu_um", "http://qudt.org/vocab/unit/MicroM", 0.0, 500.0),
    ParamQudtBoundsSpec::bounded_f64("slow_wave_sleep_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_721_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("reward_prediction_error", "http://qudt.org/vocab/unit/UNITLESS", -2.0, 2.0),
    ParamQudtBoundsSpec::bounded_f64("uncertainty_ne", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_722_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("vcmax_umol_m2_s", "http://qudt.org/vocab/unit/SEC", 5.0, 300.0),
    ParamQudtBoundsSpec::bounded_f64("jmax_umol_m2_s", "http://qudt.org/vocab/unit/SEC", 10.0, 600.0),
];
pub(super) const VOL3_P14_723_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("soil_psi_mpa", "http://qudt.org/vocab/unit/MegaPA", -8.0, 0.0),
    ParamQudtBoundsSpec::bounded_f64("tree_height_m", "http://qudt.org/vocab/unit/M", 0.2, 120.0),
];
pub(super) const VOL3_P14_724_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("soil_moisture", "http://qudt.org/vocab/unit/UNITLESS", 0.02, 0.80),
    ParamQudtBoundsSpec::bounded_f64("penetration_mpa", "http://qudt.org/vocab/unit/MegaPA", 0.05, 5.0),
];
pub(super) const VOL3_P14_725_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("daylength_hr", "http://qudt.org/vocab/unit/HR", 0.0, 24.0),
    ParamQudtBoundsSpec::bounded_f64("chill_hours", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 4000.0),
];
pub(super) const VOL3_P14_726_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("age_years", "http://qudt.org/vocab/unit/YR", 1.0, 5000.0),
    ParamQudtBoundsSpec::bounded_f64("mean_ring_mm", "http://qudt.org/vocab/unit/MilliM", 0.05, 25.0),
];
pub(super) const VOL3_P14_727_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("release_height_m", "http://qudt.org/vocab/unit/M", 0.1, 120.0),
    ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 50.0),
];
pub(super) const VOL3_P14_728_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-6, 200000.0),
];
pub(super) const VOL3_P14_729_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("assimilation_j_d", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 1.0e8),
    ParamQudtBoundsSpec::bounded_f64("kappa_soma", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 0.99),
];
pub(super) const VOL3_P14_730_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-5, 150000.0),
    ParamQudtBoundsSpec::bounded_f64("speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.01, 120.0),
];
pub(super) const VOL3_P14_731_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("ambient_lux", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-4, 150000.0),
];
pub(super) const VOL3_P14_732_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.005, 10000.0),
    ParamQudtBoundsSpec::bounded_f64("patch_travel_min", "http://qudt.org/vocab/unit/MIN", 0.5, 10000.0),
];
pub(super) const VOL3_P14_733_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("vocal_tract_cm", "http://qudt.org/vocab/unit/CentiM", 0.2, 200.0),
    ParamQudtBoundsSpec::bounded_f64("luciferin_peak_nm", "http://qudt.org/vocab/unit/NanoM", 420.0, 620.0),
];
pub(super) const VOL3_P14_734_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("cell_density_cm3", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e13),
    ParamQudtBoundsSpec::bounded_f64("quorum_threshold_cm3", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e13),
];
pub(super) const VOL3_P14_735_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("fiber_intake_g_day", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200.0),
    ParamQudtBoundsSpec::bounded_f64("butyrate_guild_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
];
pub(super) const VOL3_P14_736_BOUNDS: &[ParamQudtBoundsSpec] = &[
    ParamQudtBoundsSpec::bounded_f64("moi", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 100.0),
    ParamQudtBoundsSpec::bounded_f64("burst_size", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 1000.0),
];
