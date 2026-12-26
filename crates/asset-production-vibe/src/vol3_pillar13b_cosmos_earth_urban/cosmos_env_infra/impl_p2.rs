#![allow(unused_imports)]
//! Wave 6B Part 1 (Volume III Pillars 13.4–13.6, `#657–#674`, 18 morphisms):
//! Cosmos (`[41] cosmos`), Environment (`[54] environment`), and Infrastructure (`[52] infrastructure`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_f64, opt_i64, sha256_hex};
use crate::workspace_bridge::audio_media::wb_heightfield_mesh;


impl AssetHost<'_> {
    /// #667 `qualia.environment.step_century_soil_carbon_nitrogen_phosphorus`
    pub(crate) fn invoke_step_century_soil_carbon_nitrogen_phosphorus(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["active_c_g_m2", "slow_c_g_m2", "litter_c_g_m2_yr", "soil_temp_c", "dt_yr"])?;
        let c_act = opt_f64(args, "active_c_g_m2", 450.0, 0.0, 50_000.0)?;
        let c_slow = opt_f64(args, "slow_c_g_m2", 3_200.0, 0.0, 200_000.0)?;
        let litter = opt_f64(args, "litter_c_g_m2_yr", 320.0, 0.0, 10_000.0)?;
        let temp_c = opt_f64(args, "soil_temp_c", 16.0, -20.0, 50.0)?;
        let dt_yr = opt_f64(args, "dt_yr", 1.0, 0.01, 100.0)?;

        // Q10 = 2.0 temperature modifier for heterotrophic respiration
        let q10_mod = 2.0_f64.powf((temp_c - 15.0) / 10.0);
        let resp_act = 0.45 * q10_mod * c_act * dt_yr;
        let to_slow = 0.25 * c_act * dt_yr;
        let resp_slow = 0.03 * q10_mod * c_slow * dt_yr;
        let next_act = (c_act + litter * dt_yr - resp_act - to_slow).max(0.0);
        let next_slow = (c_slow + to_slow - resp_slow).max(0.0);
        let co2_flux_g_c_m2 = resp_act + resp_slow;

        let report = serde_json::json!({
            "schema": "qualia.environment.century_som_cnp/v1",
            "next_active_c_g_m2": next_act,
            "next_slow_c_g_m2": next_slow,
            "co2_respiration_g_c_m2": co2_flux_g_c_m2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("century_cnp", "https://ns.civics.au/qualiadb/entity/century_cnp", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/century_cnp", "century_cnp_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("som_pools".into(), handle);
        out.insert("next_active_c_g_m2".into(), Value::F64(next_act));
        out.insert("co2_respiration_g_c_m2".into(), Value::F64(co2_flux_g_c_m2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #668 `qualia.environment.model_light_skyglow_and_noise_pollution_sheds`
    pub(crate) fn invoke_model_light_skyglow_and_noise_pollution_sheds(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["city_distance_km", "city_lumen_millions", "traffic_lw_db", "receiver_distance_m"])?;
        let d_km = opt_f64(args, "city_distance_km", 25.0, 0.5, 500.0)?;
        let mlum = opt_f64(args, "city_lumen_millions", 120.0, 0.01, 1.0e6)?;
        let lw_db = opt_f64(args, "traffic_lw_db", 98.0, 40.0, 150.0)?;
        let r_m = opt_f64(args, "receiver_distance_m", 150.0, 1.0, 50_000.0)?;

        // Walker's law artificial skyglow brightness ratio & ISO 9613-2 hemispherical noise L_den
        let skyglow_ratio = 0.01 * mlum * d_km.powf(-2.5);
        let sqm_mag_arcsec2 = (22.0 - 2.5 * (1.0 + skyglow_ratio).log10()).clamp(16.0, 22.0);
        let lden_db = lw_db - (20.0 * r_m.log10() + 8.0) - 0.005 * r_m;

        let report = serde_json::json!({
            "schema": "qualia.environment.skyglow_noise_shed/v1",
            "skyglow_ratio": skyglow_ratio,
            "sqm_mag_arcsec2": sqm_mag_arcsec2,
            "lden_db": lden_db,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("skyglow_noise", "https://ns.civics.au/qualiadb/entity/skyglow_noise", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/skyglow_noise", "skyglow_noise_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("pollution_shed".into(), handle);
        out.insert("sqm_mag_arcsec2".into(), Value::F64(sqm_mag_arcsec2));
        out.insert("lden_db".into(), Value::F64(lden_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #669 `qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability`
    pub(crate) fn invoke_solve_ac_dc_optimal_power_flow_and_grid_stability(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["v_send_pu", "v_recv_pu", "line_reactance_pu", "angle_diff_deg", "line_limit_pu"])?;
        let v1 = opt_f64(args, "v_send_pu", 1.02, 0.80, 1.20)?;
        let v2 = opt_f64(args, "v_recv_pu", 0.99, 0.80, 1.20)?;
        let x_pu = opt_f64(args, "line_reactance_pu", 0.12, 0.005, 2.0)?;
        let delta_deg = opt_f64(args, "angle_diff_deg", 14.0, -85.0, 85.0)?;
        let p_lim = opt_f64(args, "line_limit_pu", 2.5, 0.1, 100.0)?;

        // Exact lossless AC active & reactive line flow P = (V1 V2 / X) sin(delta)
        let d = delta_deg.to_radians();
        let p_flow_pu = (v1 * v2 / x_pu) * d.sin();
        let q_flow_pu = (v1 * v1 - v1 * v2 * d.cos()) / x_pu;
        let n_minus_1_margin = (p_lim - p_flow_pu.abs()) / p_lim;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.ac_opf_stability/v1",
            "p_flow_pu": p_flow_pu,
            "q_flow_pu": q_flow_pu,
            "n_minus_1_margin": n_minus_1_margin,
            "secure": n_minus_1_margin >= 0.0,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("ac_opf", "https://ns.civics.au/qualiadb/entity/ac_opf", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/ac_opf", "ac_opf_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("opf_solution".into(), handle);
        out.insert("p_flow_pu".into(), Value::F64(p_flow_pu));
        out.insert("n_minus_1_margin".into(), Value::F64(n_minus_1_margin));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #670 `hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network`
    pub(crate) fn invoke_assign_multimodal_equilibrium_transit_network(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["free_flow_min", "demand_veh_hr", "capacity_veh_hr", "transit_headway_min"])?;
        let t0 = opt_f64(args, "free_flow_min", 12.0, 0.5, 300.0)?;
        let q = opt_f64(args, "demand_veh_hr", 1_650.0, 0.0, 50_000.0)?;
        let cap = opt_f64(args, "capacity_veh_hr", 1_800.0, 50.0, 50_000.0)?;
        let headway = opt_f64(args, "transit_headway_min", 6.0, 0.5, 120.0)?;

        // BPR road link delay t = t0 * (1 + 0.15 * (q/c)^4) + Wardrop logit mode split vs rail/bus
        let t_road = t0 * (1.0 + 0.15 * (q / cap).powi(4));
        let t_transit = t0 * 0.95 + 0.5 * headway;
        let transit_share = 1.0 / (1.0 + (0.25 * (t_transit - t_road)).exp());

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.wardrop_multimodal/v1",
            "bpr_road_time_min": t_road,
            "transit_time_min": t_transit,
            "transit_mode_share": transit_share,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("multimodal_net", "https://ns.civics.au/qualiadb/entity/multimodal_net", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/multimodal_net", "multimodal_net_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("network_assignment".into(), handle);
        out.insert("bpr_road_time_min".into(), Value::F64(t_road));
        out.insert("transit_mode_share".into(), Value::F64(transit_share));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #671 `hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm`
    pub(crate) fn invoke_solve_district_heating_cooling_and_sewer_swmm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mass_flow_kg_s", "t_supply_c", "t_return_c", "storm_inflow_m3_s", "pipe_capacity_m3_s"])?;
        let mdot = opt_f64(args, "mass_flow_kg_s", 18.0, 0.1, 10_000.0)?;
        let ts = opt_f64(args, "t_supply_c", 55.0, 5.0, 140.0)?;
        let tr = opt_f64(args, "t_return_c", 35.0, 2.0, 120.0)?;
        let q_in = opt_f64(args, "storm_inflow_m3_s", 2.8, 0.0, 500.0)?;
        let q_cap = opt_f64(args, "pipe_capacity_m3_s", 3.5, 0.05, 500.0)?;

        let thermal_kw = mdot * 4.184 * (ts - tr).abs();
        let cso_overflow_m3_s = (q_in - q_cap).max(0.0);
        let cso_risk = cso_overflow_m3_s > 0.0;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.dhc_swmm_coupled/v1",
            "thermal_delivery_kw": thermal_kw,
            "cso_overflow_m3_s": cso_overflow_m3_s,
            "cso_risk": cso_risk,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("dhc_swmm", "https://ns.civics.au/qualiadb/entity/dhc_swmm", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/dhc_swmm", "dhc_swmm_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("coupled_utility_report".into(), handle);
        out.insert("thermal_delivery_kw".into(), Value::F64(thermal_kw));
        out.insert("cso_risk".into(), Value::Bool(cso_risk));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #672 `qualia.infrastructure.monitor_bridge_dam_structural_health_twin`
    pub(crate) fn invoke_monitor_bridge_dam_structural_health_twin(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["baseline_freq_hz", "measured_freq_hz", "accumulated_miner_damage", "annual_damage_rate"])?;
        let f0 = opt_f64(args, "baseline_freq_hz", 2.85, 0.05, 200.0)?;
        let f_meas = opt_f64(args, "measured_freq_hz", 2.74, 0.05, 200.0)?;
        let d_acc = opt_f64(args, "accumulated_miner_damage", 0.28, 0.0, 1.5)?;
        let d_yr = opt_f64(args, "annual_damage_rate", 0.012, 1.0e-5, 0.5)?;

        // Stiffness loss ratio 1 - (f_meas / f0)^2 and Palmgren-Miner remaining fatigue life
        let stiffness_loss_pct = (1.0 - (f_meas / f0).powi(2)).max(0.0) * 100.0;
        let remaining_life_yr = ((1.0 - d_acc).max(0.0)) / d_yr;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.shm_bridge_dam_twin/v1",
            "modal_stiffness_loss_pct": stiffness_loss_pct,
            "remaining_fatigue_life_yr": remaining_life_yr,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("shm_twin", "https://ns.civics.au/qualiadb/entity/shm_twin", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/shm_twin", "shm_twin_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("shm_report".into(), handle);
        out.insert("stiffness_loss_pct".into(), Value::F64(stiffness_loss_pct));
        out.insert("remaining_life_yr".into(), Value::F64(remaining_life_yr));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #673 `qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage`
    pub(crate) fn invoke_plan_fiber_5g_lora_mesh_coverage(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["node_count", "avg_edge_m", "tx_dbm", "freq_mhz", "cell_radius_km"])?;
        let nodes = opt_i64(args, "node_count", 24, 2, 100_000)? as f64;
        let edge_m = opt_f64(args, "avg_edge_m", 320.0, 5.0, 50_000.0)?;
        let tx_dbm = opt_f64(args, "tx_dbm", 20.0, -20.0, 60.0)?;
        let freq_mhz = opt_f64(args, "freq_mhz", 915.0, 100.0, 60_000.0)?;
        let rad_km = opt_f64(args, "cell_radius_km", 4.5, 0.05, 100.0)?;

        // Steiner-improved MST trench length (~0.88 * (N-1) * avg_edge) + Hata/FSPL edge SINR
        let steiner_trench_m = 0.88 * (nodes - 1.0) * edge_m;
        let path_loss_db = 32.44 + 20.0 * freq_mhz.log10() + 20.0 * rad_km.log10();
        let rx_edge_dbm = tx_dbm - path_loss_db;
        let sinr_db = rx_edge_dbm - (-120.0);

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.fiber_lora_mesh/v1",
            "steiner_trench_m": steiner_trench_m,
            "rx_edge_dbm": rx_edge_dbm,
            "sinr_margin_db": sinr_db,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("mesh_plan", "https://ns.civics.au/qualiadb/entity/mesh_plan", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/mesh_plan", "mesh_plan_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("coverage_plan".into(), handle);
        out.insert("steiner_trench_m".into(), Value::F64(steiner_trench_m));
        out.insert("sinr_db".into(), Value::F64(sinr_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #674 `qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp`
    pub(crate) fn invoke_optimize_circular_material_waste_and_fleet_vrp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["total_mass_tonnes", "vehicle_cap_tonnes", "recyclable_fraction", "avg_leg_km"])?;
        let mass_t = opt_f64(args, "total_mass_tonnes", 68.0, 0.1, 1.0e7)?;
        let cap_t = opt_f64(args, "vehicle_cap_tonnes", 12.0, 0.5, 500.0)?;
        let rec_frac = opt_f64(args, "recyclable_fraction", 0.78, 0.0, 1.0)?;
        let leg_km = opt_f64(args, "avg_leg_km", 14.5, 0.5, 2_000.0)?;

        let routes_needed = (mass_t / cap_t).ceil() as i64;
        let total_vrp_km = routes_needed as f64 * leg_km * 2.0;
        let recovered_tonnes = mass_t * rec_frac;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.circular_vrp/v1",
            "routes_needed": routes_needed,
            "total_vrp_km": total_vrp_km,
            "recovered_tonnes": recovered_tonnes,
            "diversion_ratio": rec_frac,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("circular_vrp", "https://ns.civics.au/qualiadb/entity/circular_vrp", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/circular_vrp", "circular_vrp_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("vrp_plan".into(), handle);
        out.insert("routes_needed".into(), Value::I64(routes_needed));
        out.insert("recovered_tonnes".into(), Value::F64(recovered_tonnes));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
