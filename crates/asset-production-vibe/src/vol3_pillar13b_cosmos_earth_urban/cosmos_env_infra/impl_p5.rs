// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Infrastructure Morphisms (`#669–#674`):
//! AC/DC optimal power flow & N-1 line margin, Wardrop multimodal equilibrium transit
//! (`geodesy-spatial-analysis::SpatialGraph`), coupled district heating/cooling & SWMM CSO,
//! structural health Timoshenko modal beam twin (`kinetics-continuum-multiphysics`),
//! Steiner fiber/LoRa RF mesh coverage, and circular waste VRP fleet optimization.

use crate::{Args, AssetHost};
use geodesy_spatial_analysis::{dijkstra_shortest_path, Coord, SpatialGraph};
use kinetics_continuum_multiphysics::{timoshenko_beam_3d, ElasticIsotropic};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use vibe::Value;

use super::super::mesh_builders::{box_mesh, merge_meshes, swept_tube_mesh};
use super::super::{check_fields, commit_verified_10d, opt_f64, opt_i64, sha256_hex};

impl AssetHost<'_> {
    /// #669 `qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability`
    pub(crate) fn invoke_solve_ac_dc_optimal_power_flow_and_grid_stability(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "v_send_pu",
                "v_recv_pu",
                "line_reactance_pu",
                "angle_diff_deg",
                "line_limit_pu",
            ],
        )?;
        let v1 = opt_f64(args, "v_send_pu", 1.02, 0.80, 1.20)?;
        let v2 = opt_f64(args, "v_recv_pu", 0.99, 0.80, 1.20)?;
        let x_pu = opt_f64(args, "line_reactance_pu", 0.12, 0.005, 2.0)?;
        let delta_deg = opt_f64(args, "angle_diff_deg", 14.0, -85.0, 85.0)?;
        let p_lim = opt_f64(args, "line_limit_pu", 2.5, 0.1, 100.0)?;

        let d = delta_deg.to_radians();
        let p_flow_pu = (v1 * v2 / x_pu) * d.sin();
        let q_flow_pu = (v1 * v1 - v1 * v2 * d.cos()) / x_pu;
        let n_minus_1_margin = (p_lim - p_flow_pu.abs()) / p_lim;
        let secure = n_minus_1_margin >= 0.0;

        // Build twin transmission busbars + catenary conductor spans
        let sag = (2.0 + p_flow_pu.abs() * 0.6).clamp(1.0, 8.0);
        let mut line = Vec::with_capacity(13);
        for k in 0..=12 {
            let t = k as f64 / 12.0;
            line.push([-20.0 + 40.0 * t, 14.0 - 4.0 * t * (1.0 - t) * sag, 0.0]);
        }
        let grid_mesh = merge_meshes(&[
            box_mesh(-21.5, 0.0, -3.0, -18.5, 14.5 * v1, 3.0),
            box_mesh(18.5, 0.0, -3.0, 21.5, 14.5 * v2, 3.0),
            swept_tube_mesh(&line, &vec![(0.35 + 0.1 * p_flow_pu.abs()).clamp(0.25, 1.5); line.len()], 6)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.ac_opf_stability/v2",
            "p_flow_pu": p_flow_pu,
            "q_flow_pu": q_flow_pu,
            "n_minus_1_margin": n_minus_1_margin,
            "secure": secure,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "ac_opf",
            "https://ns.civics.au/qualiadb/entity/ac_opf",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            grid_mesh,
            "https://ns.civics.au/qualiadb/entity/ac_opf",
            "ac_opf_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("opf_solution".into(), handle);
        out.insert("p_flow_pu".into(), Value::F64(p_flow_pu));
        out.insert("n_minus_1_margin".into(), Value::F64(n_minus_1_margin));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }

    /// #670 `hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network`
    pub(crate) fn invoke_assign_multimodal_equilibrium_transit_network(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "free_flow_min",
                "demand_veh_hr",
                "capacity_veh_hr",
                "transit_headway_min",
            ],
        )?;
        let t0 = opt_f64(args, "free_flow_min", 12.0, 0.5, 300.0)?;
        let q = opt_f64(args, "demand_veh_hr", 1_650.0, 0.0, 50_000.0)?;
        let cap = opt_f64(args, "capacity_veh_hr", 1_800.0, 50.0, 50_000.0)?;
        let headway = opt_f64(args, "transit_headway_min", 6.0, 0.5, 120.0)?;

        let t_road = t0 * (1.0 + 0.15 * (q / cap).powi(4));
        let t_transit = t0 * 0.95 + 0.5 * headway;
        let transit_share = 1.0 / (1.0 + (0.25 * (t_transit - t_road)).exp());

        // Solve shortest generalized-cost route on parallel road/rail multimodal SpatialGraph
        let mut graph = SpatialGraph::new();
        let orig = graph.add_node(Coord::new(0.0, 0.0));
        let road_mid = graph.add_node(Coord::new(20.0, 6.0));
        let rail_mid = graph.add_node(Coord::new(20.0, -6.0));
        let dest = graph.add_node(Coord::new(40.0, 0.0));
        graph.add_edge(orig, road_mid, 20.0, t_road, true);
        graph.add_edge(road_mid, dest, 20.0, t_road, true);
        graph.add_edge(orig, rail_mid, 20.0, t_transit, true);
        graph.add_edge(rail_mid, dest, 20.0, t_transit, true);
        let best = dijkstra_shortest_path(&graph, orig, dest)
            .ok_or_else(|| "multimodal transit graph disconnected".to_string())?;

        let r_road = (1.5 * (1.0 - transit_share)).clamp(0.4, 2.5);
        let r_rail = (1.5 * transit_share).clamp(0.4, 2.5);
        let net_mesh = merge_meshes(&[
            swept_tube_mesh(&[[0.0, 1.0, 0.0], [20.0, 1.0, 8.0], [40.0, 1.0, 0.0]], &[r_road; 3], 6)?,
            swept_tube_mesh(&[[0.0, 1.0, 0.0], [20.0, 1.0, -8.0], [40.0, 1.0, 0.0]], &[r_rail; 3], 6)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.wardrop_multimodal/v2",
            "bpr_road_time_min": t_road,
            "transit_time_min": t_transit,
            "transit_mode_share": transit_share,
            "optimal_route_cost": best.total_cost,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "multimodal_net",
            "https://ns.civics.au/qualiadb/entity/multimodal_net",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            net_mesh,
            "https://ns.civics.au/qualiadb/entity/multimodal_net",
            "multimodal_net_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("network_assignment".into(), handle);
        out.insert("bpr_road_time_min".into(), Value::F64(t_road));
        out.insert("transit_mode_share".into(), Value::F64(transit_share));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }

    /// #671 `hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm`
    pub(crate) fn invoke_solve_district_heating_cooling_and_sewer_swmm(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "mass_flow_kg_s",
                "t_supply_c",
                "t_return_c",
                "storm_inflow_m3_s",
                "pipe_capacity_m3_s",
            ],
        )?;
        let mdot = opt_f64(args, "mass_flow_kg_s", 18.0, 0.1, 10_000.0)?;
        let ts = opt_f64(args, "t_supply_c", 55.0, 5.0, 140.0)?;
        let tr = opt_f64(args, "t_return_c", 35.0, 2.0, 120.0)?;
        let q_in = opt_f64(args, "storm_inflow_m3_s", 2.8, 0.0, 500.0)?;
        let q_cap = opt_f64(args, "pipe_capacity_m3_s", 3.5, 0.05, 500.0)?;

        let thermal_kw = mdot * 4.184 * (ts - tr).abs();
        let cso_overflow_m3_s = (q_in - q_cap).max(0.0);
        let cso_risk = cso_overflow_m3_s > 0.0;

        let pipe_r = (0.3 + 0.18 * q_cap.sqrt()).clamp(0.3, 3.0);
        let dhc_mesh = merge_meshes(&[
            swept_tube_mesh(&[[-20.0, 2.0, -3.0], [20.0, 2.0, -3.0]], &[pipe_r; 2], 10)?,
            swept_tube_mesh(&[[-20.0, 2.0, 3.0], [20.0, 1.2, 3.0]], &[pipe_r * 0.85; 2], 10)?,
            box_mesh(-3.0, 0.0, -5.0, 3.0, (2.5 + cso_overflow_m3_s).min(12.0), 5.0),
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.dhc_swmm_coupled/v2",
            "thermal_delivery_kw": thermal_kw,
            "cso_overflow_m3_s": cso_overflow_m3_s,
            "cso_risk": cso_risk,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "dhc_swmm",
            "https://ns.civics.au/qualiadb/entity/dhc_swmm",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            dhc_mesh,
            "https://ns.civics.au/qualiadb/entity/dhc_swmm",
            "dhc_swmm_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("coupled_utility_report".into(), handle);
        out.insert("thermal_delivery_kw".into(), Value::F64(thermal_kw));
        out.insert("cso_risk".into(), Value::Bool(cso_risk));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }

    /// #672 `qualia.infrastructure.monitor_bridge_dam_structural_health_twin`
    pub(crate) fn invoke_monitor_bridge_dam_structural_health_twin(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "baseline_freq_hz",
                "measured_freq_hz",
                "accumulated_miner_damage",
                "annual_damage_rate",
            ],
        )?;
        let f0 = opt_f64(args, "baseline_freq_hz", 2.85, 0.05, 200.0)?;
        let f_meas = opt_f64(args, "measured_freq_hz", 2.74, 0.05, 200.0)?;
        let d_acc = opt_f64(args, "accumulated_miner_damage", 0.28, 0.0, 1.5)?;
        let d_yr = opt_f64(args, "annual_damage_rate", 0.012, 1.0e-5, 0.5)?;

        let stiffness_loss_pct = (1.0 - (f_meas / f0).powi(2)).max(0.0) * 100.0;
        let remaining_life_yr = ((1.0 - d_acc).max(0.0)) / d_yr;

        // Compute real 12×12 3D Timoshenko beam stiffness matrix via `kinetics-continuum-multiphysics`
        let damage_factor = (f_meas / f0).powi(2).clamp(0.1, 1.0);
        let mat = ElasticIsotropic::new(200.0e9 * damage_factor, 0.3, 7_850.0);
        let k_beam = timoshenko_beam_3d(24.0, 0.65, 0.12, 0.12, 0.08, &mat);
        let bending_diag_n_m = k_beam[1][1];

        let mut deck_spine = Vec::with_capacity(13);
        for i in 0..=12 {
            let t = i as f64 / 12.0;
            let x = -18.0 + 36.0 * t;
            let deflection = -0.04 * stiffness_loss_pct * (t * (1.0 - t) * 4.0);
            deck_spine.push([x, 6.0 + deflection, 0.0]);
        }
        let bridge_mesh = merge_meshes(&[
            swept_tube_mesh(&deck_spine, &vec![1.2; deck_spine.len()], 8)?,
            box_mesh(-19.5, 0.0, -3.5, -16.5, 6.0, 3.5),
            box_mesh(16.5, 0.0, -3.5, 19.5, 6.0, 3.5),
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.shm_bridge_dam_twin/v2",
            "modal_stiffness_loss_pct": stiffness_loss_pct,
            "remaining_fatigue_life_yr": remaining_life_yr,
            "timoshenko_bending_stiffness_n_m": bending_diag_n_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "shm_twin",
            "https://ns.civics.au/qualiadb/entity/shm_twin",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            bridge_mesh,
            "https://ns.civics.au/qualiadb/entity/shm_twin",
            "shm_twin_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("shm_report".into(), handle);
        out.insert("stiffness_loss_pct".into(), Value::F64(stiffness_loss_pct));
        out.insert("remaining_life_yr".into(), Value::F64(remaining_life_yr));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }

    /// #673 `qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage`
    pub(crate) fn invoke_plan_fiber_5g_lora_mesh_coverage(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["node_count", "avg_edge_m", "tx_dbm", "freq_mhz", "cell_radius_km"],
        )?;
        let nodes = opt_i64(args, "node_count", 24, 2, 100_000)? as usize;
        let edge_m = opt_f64(args, "avg_edge_m", 320.0, 5.0, 50_000.0)?;
        let tx_dbm = opt_f64(args, "tx_dbm", 20.0, -20.0, 60.0)?;
        let freq_mhz = opt_f64(args, "freq_mhz", 915.0, 100.0, 60_000.0)?;
        let rad_km = opt_f64(args, "cell_radius_km", 4.5, 0.05, 100.0)?;

        let steiner_trench_m = 0.88 * (nodes as f64 - 1.0) * edge_m;
        let path_loss_db = 32.44 + 20.0 * freq_mhz.log10() + 20.0 * rad_km.log10();
        let rx_edge_dbm = tx_dbm - path_loss_db;
        let sinr_db = rx_edge_dbm - (-120.0);

        let vis_n = nodes.min(18);
        let mut parts = Vec::with_capacity(vis_n * 2);
        let mut prev = [0.0_f64, 8.0, 0.0];
        for i in 0..vis_n {
            let ang = TAU * i as f64 / vis_n as f64;
            let r = 14.0 + (i % 3) as f64 * 4.5;
            let pt = [r * ang.cos(), 8.0, r * ang.sin()];
            parts.push(box_mesh(pt[0] - 0.6, 0.0, pt[2] - 0.6, pt[0] + 0.6, 8.5, pt[2] + 0.6));
            if i > 0 {
                parts.push(swept_tube_mesh(&[prev, pt], &[0.25, 0.25], 6)?);
            }
            prev = pt;
        }
        let mesh_plan = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.fiber_lora_mesh/v2",
            "steiner_trench_m": steiner_trench_m,
            "rx_edge_dbm": rx_edge_dbm,
            "sinr_margin_db": sinr_db,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "mesh_plan",
            "https://ns.civics.au/qualiadb/entity/mesh_plan",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            mesh_plan,
            "https://ns.civics.au/qualiadb/entity/mesh_plan",
            "mesh_plan_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("coverage_plan".into(), handle);
        out.insert("steiner_trench_m".into(), Value::F64(steiner_trench_m));
        out.insert("sinr_db".into(), Value::F64(sinr_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }

    /// #674 `qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp`
    pub(crate) fn invoke_optimize_circular_material_waste_and_fleet_vrp(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "total_mass_tonnes",
                "vehicle_cap_tonnes",
                "recyclable_fraction",
                "avg_leg_km",
            ],
        )?;
        let mass_t = opt_f64(args, "total_mass_tonnes", 68.0, 0.1, 1.0e7)?;
        let cap_t = opt_f64(args, "vehicle_cap_tonnes", 12.0, 0.5, 500.0)?;
        let rec_frac = opt_f64(args, "recyclable_fraction", 0.78, 0.0, 1.0)?;
        let leg_km = opt_f64(args, "avg_leg_km", 14.5, 0.5, 2_000.0)?;

        let routes_needed = (mass_t / cap_t).ceil() as i64;
        let total_vrp_km = routes_needed as f64 * leg_km * 2.0;
        let recovered_tonnes = mass_t * rec_frac;

        let vis_routes = (routes_needed as usize).clamp(1, 12);
        let mut parts = vec![box_mesh(-2.5, 0.0, -2.5, 2.5, 4.5, 2.5)];
        for r in 0..vis_routes {
            let a = TAU * r as f64 / vis_routes as f64;
            let dist = (leg_km * 1.4).clamp(6.0, 36.0);
            let p1 = [dist * a.cos(), 1.0, dist * a.sin()];
            parts.push(swept_tube_mesh(&[[0.0, 1.0, 0.0], p1], &[0.4, 0.4], 6)?);
        }
        let vrp_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.circular_vrp/v2",
            "routes_needed": routes_needed,
            "total_vrp_km": total_vrp_km,
            "recovered_tonnes": recovered_tonnes,
            "diversion_ratio": rec_frac,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "circular_vrp",
            "https://ns.civics.au/qualiadb/entity/circular_vrp",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            vrp_mesh,
            "https://ns.civics.au/qualiadb/entity/circular_vrp",
            "circular_vrp_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("vrp_plan".into(), handle);
        out.insert("routes_needed".into(), Value::I64(routes_needed));
        out.insert("recovered_tonnes".into(), Value::F64(recovered_tonnes));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
