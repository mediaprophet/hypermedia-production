#![allow(unused_imports)]
//! Wave 6A Part 2 (Volume III Pillars 13.2 & 13.3, `#645–#656`, 12 `[10] geodesy` & `[17] geospatial` morphisms):
//! - #645 `hypermedia.geodesy.transform_crs_datum_and_geoid_undulation`
//! - #646 `hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry`
//! - #647 `hypermedia.geodesy.compute_multiscale_geomorphometry_landforms`
//! - #648 `hypermedia.geodesy.solve_gravity_anomaly_and_magnetic_igrf`
//! - #649 `hypermedia.geodesy.evolve_alluvial_meander_and_coastal_cliff`
//! - #650 `hypermedia.geodesy.synthesize_procedural_tectonic_continent`
//! - #651 `qualia.geospatial.ingest_stac_cog_netcdf_zarr_datacube`
//! - #652 `qualia.geospatial.build_pmtiles_mvt_vector_pyramid`
//! - #653 `qualia.geospatial.compute_viewshed_solar_horizon_and_fresnel`
//! - #654 `qualia.geospatial.delineate_watershed_strahler_and_flood_inundation`
//! - #655 `qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor`
//! - #656 `qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_f64, opt_i64, opt_str, sha256_hex, store_encoded};
use crate::workspace_bridge::audio_media::wb_heightfield_mesh;


impl AssetHost<'_> {
    /// #654 `qualia.geospatial.delineate_watershed_strahler_and_flood_inundation`
    pub(crate) fn invoke_delineate_watershed_strahler_and_flood_inundation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["basin_area_km2", "rainfall_mm_hr", "runoff_coeff", "channel_slope", "manning_n"])?;
        let area_km2 = opt_f64(args, "basin_area_km2", 42.0, 0.01, 1.0e7)?;
        let rain = opt_f64(args, "rainfall_mm_hr", 45.0, 0.1, 500.0)?;
        let c_runoff = opt_f64(args, "runoff_coeff", 0.55, 0.05, 0.99)?;
        let slope = opt_f64(args, "channel_slope", 0.008, 1.0e-5, 0.5)?;
        let manning_n = opt_f64(args, "manning_n", 0.045, 0.01, 0.30)?;

        // Rational peak discharge Q = 0.278 * C * i * A [m^3/s]
        let peak_q_m3_s = 0.278 * c_runoff * rain * area_km2;
        // Manning wide-channel HAND flood depth: h = (Q * n / (W * sqrt(S)))^(3/5)
        let width_m = (8.0 * area_km2.sqrt()).max(4.0);
        let flood_depth_m = (peak_q_m3_s * manning_n / (width_m * slope.sqrt())).powf(0.6);
        let strahler_order = (1.0 + (area_km2.max(1.0)).log(4.0)).round().clamp(1.0, 12.0) as i64;

        let report = serde_json::json!({
            "schema": "qualia.geospatial.watershed_strahler_hand/v1",
            "peak_discharge_m3_s": peak_q_m3_s,
            "flood_depth_hand_m": flood_depth_m,
            "strahler_order": strahler_order,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("watershed_hand", "https://ns.civics.au/qualiadb/entity/watershed_hand", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/watershed_hand", "watershed_hand_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("flood_map".into(), handle);
        out.insert("peak_discharge_m3_s".into(), Value::F64(peak_q_m3_s));
        out.insert("flood_depth_m".into(), Value::F64(flood_depth_m));
        out.insert("strahler_order".into(), Value::I64(strahler_order));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #655 `qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor`
    pub(crate) fn invoke_solve_circuitscape_habitat_and_least_cost_corridor(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["corridor_length_m", "slope_ratio", "r_path_a_ohm", "r_path_b_ohm"])?;
        let dist_m = opt_f64(args, "corridor_length_m", 3_200.0, 10.0, 500_000.0)?;
        let slope = opt_f64(args, "slope_ratio", 0.08, -1.0, 1.0)?;
        let r_a = opt_f64(args, "r_path_a_ohm", 12.0, 0.01, 1.0e6)?;
        let r_b = opt_f64(args, "r_path_b_ohm", 18.0, 0.01, 1.0e6)?;

        // Exact Tobler hiking function speed [km/h]: W = 6 * exp(-3.5 * |slope + 0.05|)
        let tobler_km_h = 6.0 * (-3.5 * (slope + 0.05).abs()).exp();
        let travel_time_min = (dist_m / 1_000.0) / tobler_km_h.max(0.1) * 60.0;
        // McRae Circuitscape parallel effective resistance R_eff = (R_a * R_b) / (R_a + R_b)
        let r_eff = (r_a * r_b) / (r_a + r_b);
        let pinch_share_a = r_b / (r_a + r_b);

        let report = serde_json::json!({
            "schema": "qualia.geospatial.circuitscape_tobler/v1",
            "tobler_speed_km_h": tobler_km_h,
            "travel_time_min": travel_time_min,
            "circuit_effective_resistance": r_eff,
            "pinch_current_share_a": pinch_share_a,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("circuitscape", "https://ns.civics.au/qualiadb/entity/circuitscape", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/circuitscape", "circuitscape_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("corridor_connectivity".into(), handle);
        out.insert("tobler_speed_km_h".into(), Value::F64(tobler_km_h));
        out.insert("effective_resistance".into(), Value::F64(r_eff));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #656 `qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism`
    pub(crate) fn invoke_map_match_gps_trajectories_and_spacetime_prism(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["gnss_sigma_m", "cross_track_err_m", "max_speed_m_s", "time_budget_s", "anchor_dist_m"])?;
        let sigma = opt_f64(args, "gnss_sigma_m", 4.5, 0.1, 200.0)?;
        let err = opt_f64(args, "cross_track_err_m", 3.2, 0.0, 5_000.0)?;
        let v_max = opt_f64(args, "max_speed_m_s", 14.0, 0.1, 300.0)?;
        let t_bud = opt_f64(args, "time_budget_s", 1_800.0, 1.0, 86_400.0)?;
        let d_anc = opt_f64(args, "anchor_dist_m", 12_000.0, 0.0, 1.0e6)?;

        // HMM Gaussian emission likelihood for Viterbi road snapping
        let emission_prob = (-0.5 * (err / sigma).powi(2)).exp();
        // Hagerstrand space-time prism PPA ellipse area: semi-major a = v_max*T/2, c = d_anc/2
        let semi_a = 0.5 * v_max * t_bud;
        let semi_c = 0.5 * d_anc;
        let feasible = semi_a >= semi_c;
        let ppa_area_km2 = if feasible {
            let semi_b = (semi_a * semi_a - semi_c * semi_c).sqrt();
            (PI * semi_a * semi_b) / 1.0e6
        } else {
            0.0
        };

        let report = serde_json::json!({
            "schema": "qualia.geospatial.viterbi_spacetime_prism/v1",
            "hmm_emission_likelihood": emission_prob,
            "prism_feasible": feasible,
            "potential_path_area_km2": ppa_area_km2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("spacetime_prism", "https://ns.civics.au/qualiadb/entity/spacetime_prism", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/spacetime_prism", "spacetime_prism_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("matched_prism".into(), handle);
        out.insert("hmm_emission_likelihood".into(), Value::F64(emission_prob));
        out.insert("prism_feasible".into(), Value::Bool(feasible));
        out.insert("ppa_area_km2".into(), Value::F64(ppa_area_km2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
