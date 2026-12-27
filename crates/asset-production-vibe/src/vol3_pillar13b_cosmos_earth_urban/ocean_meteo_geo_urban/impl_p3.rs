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

    /// #683 `qualia.geology.build_implicit_3d_stratigraphic_fault_fold_model`
    pub(crate) fn invoke_build_implicit_3d_stratigraphic_fault_fold_model(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["dip_deg", "fault_throw_m", "fold_wavelength_m", "fold_amp_m"],
        )?;
        let dip = opt_f64(args, "dip_deg", 28.0, 0.0, 89.0)?;
        let throw_m = opt_f64(args, "fault_throw_m", 45.0, -2_000.0, 2_000.0)?;
        let wl_m = opt_f64(args, "fold_wavelength_m", 800.0, 10.0, 100_000.0)?;
        let amp_m = opt_f64(args, "fold_amp_m", 60.0, 0.0, 5_000.0)?;

        let eval_z = |x: f64| -> f64 {
            let fault_step = if x >= 0.0 { throw_m } else { 0.0 };
            x * dip.to_radians().tan() + amp_m * (2.0 * PI * x / wl_m).sin() + fault_step
        };
        let z_footwall = eval_z(-100.0);
        let z_hanging = eval_z(100.0);
        let horizon_offset_m = z_hanging - z_footwall;

        // Interpolate sparse stratigraphic borehole samples via `ordinary_kriging_grid`
        let boreholes = vec![
            SamplePoint::new(-100.0, -50.0, eval_z(-100.0)),
            SamplePoint::new(-50.0, 50.0, eval_z(-50.0)),
            SamplePoint::new(-5.0, 0.0, eval_z(-5.0)),
            SamplePoint::new(5.0, 0.0, eval_z(5.0)),
            SamplePoint::new(50.0, -50.0, eval_z(50.0)),
            SamplePoint::new(100.0, 50.0, eval_z(100.0)),
        ];
        let params = VariogramParams::new(VariogramModel::Spherical, 1.0, 4_000.0, 180.0);
        let surf = ordinary_kriging_grid(
            &boreholes,
            Extent::new(-120.0, -80.0, 120.0, 80.0),
            12,
            10,
            &params,
        );
        let elevs: Vec<f64> = surf
            .predictions
            .iter()
            .map(|&v| if v.is_finite() { v * 0.25 } else { 0.0 })
            .collect();
        let strata_mesh = solid_grid_mesh(&elevs, 12, 10, 10.0, 10.0, 8.0)?;

        let report = serde_json::json!({
            "schema": "qualia.geology.implicit_stratigraphy_m64/v2",
            "z_footwall_m": z_footwall,
            "z_hangingwall_m": z_hanging,
            "horizon_offset_m": horizon_offset_m,
            "kriging_samples": boreholes.len(),
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "strata_model",
            "https://ns.civics.au/qualiadb/entity/strata_model",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            strata_mesh,
            "https://ns.civics.au/qualiadb/entity/strata_model",
            "strata_model_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("strata_volume".into(), handle);
        out.insert("horizon_offset_m".into(), Value::F64(horizon_offset_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #684 `qualia.geology.grow_karst_cave_conduits_and_speleothems`
    pub(crate) fn invoke_grow_karst_cave_conduits_and_speleothems(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "initial_aperture_mm",
                "pco2_atm",
                "hydraulic_grad",
                "duration_kyr",
            ],
        )?;
        let a0_mm = opt_f64(args, "initial_aperture_mm", 0.5, 0.02, 50.0)?;
        let pco2 = opt_f64(args, "pco2_atm", 0.02, 0.0003, 0.2)?;
        let grad = opt_f64(args, "hydraulic_grad", 0.02, 0.0001, 1.0)?;
        let kyr = opt_f64(args, "duration_kyr", 50.0, 0.1, 5_000.0)?;

        let dissolution_mm_yr = 0.04 * (pco2 / 0.01).powf(0.33) * (grad / 0.01).powf(0.25);
        let final_diameter_m = (a0_mm + dissolution_mm_yr * kyr * 1_000.0) / 1_000.0;
        let breakthrough = final_diameter_m >= 0.5;

        let mut spine = Vec::with_capacity(17);
        let mut radii = Vec::with_capacity(17);
        for k in 0..=16 {
            let t = k as f64 / 16.0;
            spine.push([
                t * 48.0 - 24.0,
                -t * 6.0 * (grad / 0.02).min(2.0),
                6.0 * (TAU * t).sin(),
            ]);
            radii.push((0.5 * final_diameter_m).clamp(0.4, 8.0) * (0.75 + 0.25 * (PI * t * 3.0).sin().abs()));
        }
        let cave_mesh = swept_tube_mesh(&spine, &radii, 10)?;

        let report = serde_json::json!({
            "schema": "qualia.geology.karst_speleogenesis_10d/v2",
            "dissolution_rate_mm_yr": dissolution_mm_yr,
            "conduit_diameter_m": final_diameter_m,
            "turbulent_breakthrough": breakthrough,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "karst_cave",
            "https://ns.civics.au/qualiadb/entity/karst_cave",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            cave_mesh,
            "https://ns.civics.au/qualiadb/entity/karst_cave",
            "karst_cave_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("cave_manifold".into(), handle);
        out.insert("conduit_diameter_m".into(), Value::F64(final_diameter_m));
        out.insert("breakthrough".into(), Value::Bool(breakthrough));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #685 `qualia.geology.simulate_lahar_debris_flow_and_ash_tephra`
    pub(crate) fn invoke_simulate_lahar_debris_flow_and_ash_tephra(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "slope_deg",
                "voellmy_mu",
                "voellmy_xi_m_s2",
                "flow_depth_m",
                "column_height_km",
            ],
        )?;
        let slope = opt_f64(args, "slope_deg", 18.0, 1.0, 65.0)?;
        let mu = opt_f64(args, "voellmy_mu", 0.15, 0.02, 1.0)?;
        let xi = opt_f64(args, "voellmy_xi_m_s2", 400.0, 20.0, 5_000.0)?;
        let h_m = opt_f64(args, "flow_depth_m", 3.0, 0.1, 100.0)?;
        let col_km = opt_f64(args, "column_height_km", 14.0, 0.5, 55.0)?;

        let th = slope.to_radians();
        let net_drive = (th.sin() - mu * th.cos()).max(0.0);
        let terminal_vel_m_s = (xi * h_m * net_drive).sqrt();
        let eruption_rate_kg_s = (col_km / 2.0).powf(1.0 / 0.241);

        let g = 14usize;
        let mut fan = Vec::with_capacity(g * g);
        for r in 0..g {
            let v = r as f64 / (g - 1) as f64 - 0.5;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64;
                let chute = (-((v * (3.5 - 2.0 * u)).powi(2))).exp() * h_m * (1.2 - 0.7 * u);
                let flank = (1.0 - u) * 28.0 * th.tan();
                fan.push(flank + chute);
            }
        }
        let lahar_mesh = solid_grid_mesh(&fan, g, g, 5.0, 5.0, 3.0)?;

        let report = serde_json::json!({
            "schema": "qualia.geology.voellmy_lahar_tephra/v2",
            "voellmy_terminal_vel_m_s": terminal_vel_m_s,
            "mass_eruption_rate_kg_s": eruption_rate_kg_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "lahar_tephra",
            "https://ns.civics.au/qualiadb/entity/lahar_tephra",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            lahar_mesh,
            "https://ns.civics.au/qualiadb/entity/lahar_tephra",
            "lahar_tephra_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("hazard_runout".into(), handle);
        out.insert("terminal_vel_m_s".into(), Value::F64(terminal_vel_m_s));
        out.insert("eruption_rate_kg_s".into(), Value::F64(eruption_rate_kg_s));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #686 `qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade`
    pub(crate) fn invoke_classify_petrology_mineral_assemblage_and_ore_grade(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["sio2_wt_pct", "na2o_k2o_wt_pct", "pressure_gpa", "temp_c"],
        )?;
        let sio2 = opt_f64(args, "sio2_wt_pct", 68.5, 30.0, 90.0)?;
        let alk = opt_f64(args, "na2o_k2o_wt_pct", 7.2, 0.0, 20.0)?;
        let p_gpa = opt_f64(args, "pressure_gpa", 0.6, 0.01, 5.0)?;
        let temp_c = opt_f64(args, "temp_c", 580.0, 100.0, 1_400.0)?;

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

        // P-T facies diagram surface mesh
        let g = 10usize;
        let mut pt_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let t_norm = r as f64 / (g - 1) as f64;
            for c in 0..g {
                let p_norm = c as f64 / (g - 1) as f64;
                pt_grid.push(2.0 + (sio2 - 30.0) * 0.1 + 8.0 * p_norm + 6.0 * t_norm);
            }
        }
        let pt_mesh = solid_grid_mesh(&pt_grid, g, g, 4.0, 4.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.geology.petrology_facies/v2",
            "tas_rock_class": rock_class,
            "metamorphic_facies": facies,
            "sio2_wt_pct": sio2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "petrology",
            "https://ns.civics.au/qualiadb/entity/petrology",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            pt_mesh,
            "https://ns.civics.au/qualiadb/entity/petrology",
            "petrology_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("mineral_assemblage".into(), handle);
        out.insert("rock_class".into(), Value::String(rock_class.into()));
        out.insert("metamorphic_facies".into(), Value::String(facies.into()));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
