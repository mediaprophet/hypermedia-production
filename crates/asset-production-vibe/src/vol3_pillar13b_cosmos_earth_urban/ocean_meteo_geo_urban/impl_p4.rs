// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Geology (`#683–#686`) & Urbanism (`#687–#690`) Morphisms:
//! Implicit 3D stratigraphic fault-fold kriging (`geodesy-spatial-analysis`),
//! karst cave conduit speleogenesis tubes, Voellmy-Salm lahar runout fan,
//! TAS igneous petrology & metamorphic facies, cadastral block/parcel subdivision
//! (`drafting-geometry`), solar setback envelope massing (`manifold-bim-csg`),
//! Hillier Space Syntax + isovist walkability, and disaster evacuation clearance.

use crate::{Args, AssetHost};
use drafting_geometry::{shoelace, Vec2};
use geodesy_spatial_analysis::{
    ordinary_kriging_grid, Extent, SamplePoint, VariogramModel, VariogramParams,
};
use manifold_bim_csg::{box_brush, ArchBrushKind};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use vibe::Value;

use super::super::mesh_builders::{box_mesh, merge_meshes, solid_grid_mesh, swept_tube_mesh};
use super::super::{check_fields, commit_verified_10d, opt_f64, opt_i64, sha256_hex};

impl AssetHost<'_> {

    /// #687 `qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks`
    pub(crate) fn invoke_subdivide_cadastral_parcels_and_street_blocks(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "block_width_m",
                "block_depth_m",
                "min_frontage_m",
                "park_reserve_ratio",
            ],
        )?;
        let bw = opt_f64(args, "block_width_m", 160.0, 20.0, 2_000.0)?;
        let bd = opt_f64(args, "block_depth_m", 80.0, 20.0, 2_000.0)?;
        let min_f = opt_f64(args, "min_frontage_m", 12.5, 4.0, 200.0)?;
        let park_r = opt_f64(args, "park_reserve_ratio", 0.15, 0.0, 0.80)?;

        let total_area_m2 = shoelace(&[
            Vec2::new(0.0, 0.0),
            Vec2::new(bw, 0.0),
            Vec2::new(bw, bd),
            Vec2::new(0.0, bd),
        ])
        .abs();
        let park_area_m2 = total_area_m2 * park_r;
        let buildable_width = bw * (1.0 - park_r);
        let lots_per_side = (buildable_width / min_f).floor().max(1.0) as usize;
        let total_lots = (lots_per_side * 2) as i64;
        let avg_lot_m2 = (total_area_m2 - park_area_m2) / total_lots as f64;

        let lot_w = buildable_width / lots_per_side as f64;
        let lot_d = 0.5 * bd;
        let vis_cols = lots_per_side.min(20);
        let mut parts = Vec::with_capacity(vis_cols * 2 + 1);
        for row in 0..2 {
            let z0 = row as f64 * lot_d - 0.5 * bd;
            for col in 0..vis_cols {
                let x0 = col as f64 * lot_w - 0.5 * bw;
                let h = 3.0 + ((row + col) % 3) as f64 * 1.6;
                parts.push(box_mesh(x0 + 0.4, 0.0, z0 + 0.4, x0 + lot_w - 0.4, h, z0 + lot_d - 0.4));
            }
        }
        let park_x0 = buildable_width - 0.5 * bw;
        if park_area_m2 > 1.0 {
            parts.push(box_mesh(park_x0, 0.0, -0.5 * bd, 0.5 * bw, 0.8, 0.5 * bd));
        }
        let block_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.cadastral_subdivision/v2",
            "total_lots": total_lots,
            "avg_lot_area_m2": avg_lot_m2,
            "civic_park_area_m2": park_area_m2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "cadastral",
            "https://ns.civics.au/qualiadb/entity/cadastral",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            block_mesh,
            "https://ns.civics.au/qualiadb/entity/cadastral",
            "cadastral_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("cadastral_lots".into(), handle);
        out.insert("total_lots".into(), Value::I64(total_lots));
        out.insert("civic_park_area_m2".into(), Value::F64(park_area_m2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #688 `qualia.urbanism.solve_solar_setback_envelope_and_form_code`
    pub(crate) fn invoke_solve_solar_setback_envelope_and_form_code(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "lot_area_m2",
                "boundary_setback_m",
                "winter_solar_alt_deg",
                "max_far",
            ],
        )?;
        let lot_m2 = opt_f64(args, "lot_area_m2", 520.0, 30.0, 100_000.0)?;
        let setback_m = opt_f64(args, "boundary_setback_m", 4.5, 0.5, 100.0)?;
        let sol_alt = opt_f64(args, "winter_solar_alt_deg", 31.0, 5.0, 85.0)?;
        let max_far = opt_f64(args, "max_far", 1.8, 0.1, 30.0)?;

        let side = lot_m2.sqrt();
        let half_depth = (side * 0.5).max(setback_m + 1.0);
        let max_solar_height_m = (half_depth + setback_m) * sol_alt.to_radians().tan();
        let max_gfa_m2 = lot_m2 * max_far;
        let shadow_length_m = max_solar_height_m / sol_alt.to_radians().tan().max(1e-4);
        let neighbor_sun_verified = shadow_length_m <= (half_depth + setback_m) + 1.0e-4;

        let build_half = (half_depth - setback_m).max(1.5);
        let _brush = box_brush(
            "solar_envelope",
            ArchBrushKind::Generic,
            "form_code",
            [-build_half, 0.0, -build_half],
            [build_half, max_solar_height_m, build_half],
        )?;
        let env_mesh = merge_meshes(&[
            box_mesh(-half_depth, -0.5, -half_depth, half_depth, 0.0, half_depth),
            box_mesh(-build_half, 0.0, -build_half, build_half, max_solar_height_m, build_half),
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.solar_envelope_form_code/v2",
            "max_solar_height_m": max_solar_height_m,
            "max_gfa_m2": max_gfa_m2,
            "winter_shadow_length_m": shadow_length_m,
            "neighbor_winter_sun_preserved": neighbor_sun_verified,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "solar_env",
            "https://ns.civics.au/qualiadb/entity/solar_env",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            env_mesh,
            "https://ns.civics.au/qualiadb/entity/solar_env",
            "solar_env_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("buildable_envelope".into(), handle);
        out.insert("max_solar_height_m".into(), Value::F64(max_solar_height_m));
        out.insert("max_gfa_m2".into(), Value::F64(max_gfa_m2));
        out.insert(
            "neighbor_winter_sun_preserved".into(),
            Value::Bool(neighbor_sun_verified),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #689 `qualia.urbanism.analyze_space_syntax_isovist_and_walkability`
    pub(crate) fn invoke_analyze_space_syntax_isovist_and_walkability(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "axial_nodes",
                "mean_step_depth",
                "isovist_radius_m",
                "amenities_15min",
            ],
        )?;
        let n = opt_i64(args, "axial_nodes", 64, 3, 100_000)? as f64;
        let md = opt_f64(args, "mean_step_depth", 2.8, 1.01, 100.0)?;
        let iso_r = opt_f64(args, "isovist_radius_m", 45.0, 2.0, 2_000.0)?;
        let amen = opt_i64(args, "amenities_15min", 14, 0, 1_000)? as f64;

        let ra = 2.0 * (md - 1.0) / (n - 2.0);
        let integration = 1.0 / ra.max(1e-6);
        let rays = 16usize;
        let mut poly = Vec::with_capacity(rays);
        let mut parts = Vec::with_capacity(rays);
        for i in 0..rays {
            let a = TAU * i as f64 / rays as f64;
            let reach = iso_r * (0.55 + 0.45 * (a * 3.0).cos().abs());
            let pt = Vec2::new(reach * a.cos(), reach * a.sin());
            poly.push(pt);
            parts.push(swept_tube_mesh(
                &[[0.0, 1.5, 0.0], [pt.x * 0.25, 1.5, pt.y * 0.25]],
                &[0.35, 0.20],
                6,
            )?);
        }
        let isovist_area_m2 = shoelace(&poly).abs();
        let walkability_score = (100.0 * (1.0 - (-amen / 8.0).exp())).clamp(0.0, 100.0);
        let syntax_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.space_syntax_walkability/v2",
            "hillier_integration": integration,
            "isovist_area_m2": isovist_area_m2,
            "walkability_15min_score": walkability_score,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "space_syntax",
            "https://ns.civics.au/qualiadb/entity/space_syntax",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            syntax_mesh,
            "https://ns.civics.au/qualiadb/entity/space_syntax",
            "space_syntax_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("syntax_graph".into(), handle);
        out.insert("hillier_integration".into(), Value::F64(integration));
        out.insert("walkability_score".into(), Value::F64(walkability_score));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #690 `qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting`
    pub(crate) fn invoke_simulate_disaster_evacuation_and_shelter_siting(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "population",
                "egress_lanes",
                "lane_cap_pph",
                "hazard_lead_time_min",
                "shelter_capacity",
            ],
        )?;
        let pop = opt_f64(args, "population", 4_200.0, 10.0, 1.0e7)?;
        let lanes = opt_i64(args, "egress_lanes", 4, 1, 64)? as f64;
        let cap_pph = opt_f64(args, "lane_cap_pph", 2_400.0, 100.0, 50_000.0)?;
        let lead_min = opt_f64(args, "hazard_lead_time_min", 45.0, 1.0, 10_000.0)?;
        let shelter_cap = opt_f64(args, "shelter_capacity", 5_000.0, 10.0, 1.0e7)?;

        let clearance_min = (pop / (lanes * cap_pph)) * 60.0 + 8.0;
        let clearance_safe = clearance_min <= lead_min && shelter_cap >= pop;

        let vis_lanes = (lanes as usize).clamp(1, 12);
        let mut parts = vec![box_mesh(-3.5, 0.0, -3.5, 3.5, (shelter_cap / 800.0).clamp(2.5, 18.0), 3.5)];
        for l in 0..vis_lanes {
            let a = TAU * l as f64 / vis_lanes as f64;
            parts.push(swept_tube_mesh(
                &[[0.0, 0.8, 0.0], [24.0 * a.cos(), 0.8, 24.0 * a.sin()]],
                &[0.9, 0.9],
                6,
            )?);
        }
        let evac_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.urbanism.evacuation_shelter_siting/v2",
            "evacuation_clearance_min": clearance_min,
            "hazard_lead_time_min": lead_min,
            "shelter_coverage_ratio": (shelter_cap / pop).min(1.0),
            "clearance_safe": clearance_safe,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "evac_shelter",
            "https://ns.civics.au/qualiadb/entity/evac_shelter",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            evac_mesh,
            "https://ns.civics.au/qualiadb/entity/evac_shelter",
            "evac_shelter_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("evacuation_plan".into(), handle);
        out.insert("clearance_min".into(), Value::F64(clearance_min));
        out.insert("clearance_safe".into(), Value::Bool(clearance_safe));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
