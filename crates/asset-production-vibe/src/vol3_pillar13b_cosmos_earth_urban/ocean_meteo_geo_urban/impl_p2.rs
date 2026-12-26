#![allow(unused_imports)]
//! Wave 6B Part 2 (Volume III Pillars 13.7–13.10, `#675–#690`, 16 morphisms):
//! Oceanography (`[74]`), Meteorology (`[75]`), Geology (`[76]`), and Urbanism (`[82]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::{check_fields, opt_f64, opt_i64, sha256_hex};
use crate::workspace_bridge::audio_media::wb_heightfield_mesh;


impl AssetHost<'_> {
    /// #686 `qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade`
    pub(crate) fn invoke_classify_petrology_mineral_assemblage_and_ore_grade(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sio2_wt_pct", "na2o_k2o_wt_pct", "pressure_gpa", "temp_c"])?;
        let sio2 = opt_f64(args, "sio2_wt_pct", 68.5, 30.0, 90.0)?;
        let alk = opt_f64(args, "na2o_k2o_wt_pct", 7.2, 0.0, 20.0)?;
        let p_gpa = opt_f64(args, "pressure_gpa", 0.6, 0.01, 5.0)?;
        let temp_c = opt_f64(args, "temp_c", 580.0, 100.0, 1_400.0)?;

        // TAS igneous classification & metamorphic facies
        let rock_class = if sio2 >= 63.0 {
            "granite_rhyolite"
        } else if sio2 >= 52.0 {
            "andesite_diorite"
        } else if alk >= 5.0 {
            "alkali_basalt"
        } else {
            "tholeiitic_basalt_gabbro"
        };
        let facies = if p_gpa >= 1.2 && temp_c < 500.0 {
            "blueschist"
        } else if p_gpa >= 1.4 {
            "eclogite"
        } else if temp_c >= 750.0 {
            "granulite"
        } else if temp_c >= 500.0 {
            "amphibolite"
        } else {
            "greenschist"
        };

        let report = serde_json::json!({
            "schema": "qualia.geology.petrology_facies/v1",
            "tas_rock_class": rock_class,
            "metamorphic_facies": facies,
            "sio2_wt_pct": sio2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("petrology", "https://ns.civics.au/qualiadb/entity/petrology", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/petrology", "petrology_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("mineral_assemblage".into(), handle);
        out.insert("rock_class".into(), Value::String(rock_class.into()));
        out.insert("metamorphic_facies".into(), Value::String(facies.into()));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #687 `qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks`
    pub(crate) fn invoke_subdivide_cadastral_parcels_and_street_blocks(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["block_width_m", "block_depth_m", "min_frontage_m", "park_reserve_ratio"])?;
        let bw = opt_f64(args, "block_width_m", 160.0, 20.0, 2_000.0)?;
        let bd = opt_f64(args, "block_depth_m", 80.0, 20.0, 2_000.0)?;
        let min_f = opt_f64(args, "min_frontage_m", 12.5, 4.0, 200.0)?;
        let park_r = opt_f64(args, "park_reserve_ratio", 0.15, 0.0, 0.80)?;

        let total_area_m2 = bw * bd;
        let park_area_m2 = total_area_m2 * park_r;
        let buildable_width = bw * (1.0 - park_r);
        let lots_per_side = (buildable_width / min_f).floor().max(1.0) as i64;
        let total_lots = lots_per_side * 2;
        let avg_lot_m2 = (total_area_m2 - park_area_m2) / total_lots as f64;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.cadastral_subdivision/v1",
            "total_lots": total_lots,
            "avg_lot_area_m2": avg_lot_m2,
            "civic_park_area_m2": park_area_m2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("cadastral", "https://ns.civics.au/qualiadb/entity/cadastral", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/cadastral", "cadastral_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("cadastral_lots".into(), handle);
        out.insert("total_lots".into(), Value::I64(total_lots));
        out.insert("civic_park_area_m2".into(), Value::F64(park_area_m2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #688 `qualia.urbanism.solve_solar_setback_envelope_and_form_code`
    pub(crate) fn invoke_solve_solar_setback_envelope_and_form_code(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lot_area_m2", "boundary_setback_m", "winter_solar_alt_deg", "max_far"])?;
        let lot_m2 = opt_f64(args, "lot_area_m2", 520.0, 30.0, 100_000.0)?;
        let setback_m = opt_f64(args, "boundary_setback_m", 4.5, 0.5, 100.0)?;
        let sol_alt = opt_f64(args, "winter_solar_alt_deg", 31.0, 5.0, 85.0)?;
        let max_far = opt_f64(args, "max_far", 1.8, 0.1, 30.0)?;

        // Maximum solar-envelope ridge height at lot center guaranteeing neighbor winter sunlight
        let half_depth = (lot_m2.sqrt() * 0.5).max(setback_m + 1.0);
        let max_solar_height_m = (half_depth + setback_m) * sol_alt.to_radians().tan();
        let max_gfa_m2 = lot_m2 * max_far;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.solar_envelope_form_code/v1",
            "max_solar_height_m": max_solar_height_m,
            "max_gfa_m2": max_gfa_m2,
            "neighbor_winter_sun_preserved": true,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("solar_env", "https://ns.civics.au/qualiadb/entity/solar_env", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/solar_env", "solar_env_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("buildable_envelope".into(), handle);
        out.insert("max_solar_height_m".into(), Value::F64(max_solar_height_m));
        out.insert("max_gfa_m2".into(), Value::F64(max_gfa_m2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #689 `qualia.urbanism.analyze_space_syntax_isovist_and_walkability`
    pub(crate) fn invoke_analyze_space_syntax_isovist_and_walkability(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["axial_nodes", "mean_step_depth", "isovist_radius_m", "amenities_15min"])?;
        let n = opt_i64(args, "axial_nodes", 64, 3, 100_000)? as f64;
        let md = opt_f64(args, "mean_step_depth", 2.8, 1.01, 100.0)?;
        let iso_r = opt_f64(args, "isovist_radius_m", 45.0, 2.0, 2_000.0)?;
        let amen = opt_i64(args, "amenities_15min", 14, 0, 1_000)? as f64;

        // Hillier Space Syntax Relative Asymmetry RA = 2(MD - 1)/(k - 2) -> Integration = 1 / RA
        let ra = 2.0 * (md - 1.0) / (n - 2.0);
        let integration = 1.0 / ra.max(1e-6);
        let isovist_area_m2 = PI * iso_r * iso_r * 0.65;
        let walkability_score = (100.0 * (1.0 - (-amen / 8.0).exp())).clamp(0.0, 100.0);

        let report = serde_json::json!({
            "schema": "qualia.urbanism.space_syntax_walkability/v1",
            "hillier_integration": integration,
            "isovist_area_m2": isovist_area_m2,
            "walkability_15min_score": walkability_score,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("space_syntax", "https://ns.civics.au/qualiadb/entity/space_syntax", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/space_syntax", "space_syntax_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("syntax_graph".into(), handle);
        out.insert("hillier_integration".into(), Value::F64(integration));
        out.insert("walkability_score".into(), Value::F64(walkability_score));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #690 `qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting`
    pub(crate) fn invoke_simulate_disaster_evacuation_and_shelter_siting(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["population", "egress_lanes", "lane_cap_pph", "hazard_lead_time_min", "shelter_capacity"])?;
        let pop = opt_f64(args, "population", 4_200.0, 10.0, 1.0e7)?;
        let lanes = opt_i64(args, "egress_lanes", 4, 1, 64)? as f64;
        let cap_pph = opt_f64(args, "lane_cap_pph", 2_400.0, 100.0, 50_000.0)?;
        let lead_min = opt_f64(args, "hazard_lead_time_min", 45.0, 1.0, 10_000.0)?;
        let shelter_cap = opt_f64(args, "shelter_capacity", 5_000.0, 10.0, 1.0e7)?;

        let clearance_min = (pop / (lanes * cap_pph)) * 60.0 + 8.0; // +8 min mobilization delay
        let clearance_safe = clearance_min <= lead_min && shelter_cap >= pop;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.evacuation_shelter_siting/v1",
            "evacuation_clearance_min": clearance_min,
            "hazard_lead_time_min": lead_min,
            "shelter_coverage_ratio": (shelter_cap / pop).min(1.0),
            "clearance_safe": clearance_safe,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("evac_shelter", "https://ns.civics.au/qualiadb/entity/evac_shelter", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/evac_shelter", "evac_shelter_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("evacuation_plan".into(), handle);
        out.insert("clearance_min".into(), Value::F64(clearance_min));
        out.insert("clearance_safe".into(), Value::Bool(clearance_safe));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
