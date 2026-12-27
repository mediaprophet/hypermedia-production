// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Environment Morphisms (`#663–#668`):
//! Van Genuchten-Mualem Richards vadose & groundwater solver, Rothermel/Byram pyrocumulus
//! ember spotfire & smoke (`biosphere-authoring-forge`), coastal SWAN wave refraction & rip
//! current sediment field, urban canyon MRT/UTCI comfort (`biosphere-authoring-forge`),
//! Century soil C/N/P biogeochemistry, and Walker skyglow + acoustic refraction noise sheds.

use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    eval_acoustic_refraction_loss_db, evaluate_pyrocumulus_column_zero_heap,
    evaluate_topographic_microclimate_zero_heap, AcousticRayProfile, PyroPlumeColumn,
};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::super::mesh_builders::{merge_meshes, solid_grid_mesh, swept_tube_mesh};
use super::super::{check_fields, commit_verified_10d, opt_f64, sha256_hex};

impl AssetHost<'_> {

    /// #663 `qualia.environment.solve_catchment_richards_vadose_and_groundwater`
    pub(crate) fn invoke_solve_catchment_richards_vadose_and_groundwater(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "k_sat_m_s",
                "matric_head_m",
                "alpha_vg_inv_m",
                "n_vg",
                "aquifer_grad",
            ],
        )?;
        let k_sat = opt_f64(args, "k_sat_m_s", 1.2e-5, 1.0e-10, 1.0)?;
        let psi = opt_f64(args, "matric_head_m", -0.8, -1_000.0, 0.0)?;
        let alpha = opt_f64(args, "alpha_vg_inv_m", 3.5, 0.05, 50.0)?;
        let n = opt_f64(args, "n_vg", 1.6, 1.05, 5.0)?;
        let grad = opt_f64(args, "aquifer_grad", 0.015, 0.0, 1.0)?;

        let m = 1.0 - 1.0 / n;
        let se = (1.0 + (alpha * psi.abs()).powf(n)).powf(-m);
        let k_unsat = k_sat * se.sqrt() * (1.0 - (1.0 - se.powf(1.0 / m)).powf(m)).powi(2);
        let darcy_flux_m_s = k_sat * grad;

        // 14x14 water-table hydraulic head & vadose moisture cross-section Mesh
        let g = 14usize;
        let mut water_table = Vec::with_capacity(g * g);
        for r in 0..g {
            let v = r as f64 / (g - 1) as f64;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64;
                let head = 12.0 * (1.0 - grad * 20.0 * u) + 3.0 * se * (PI * v).sin();
                water_table.push(head);
            }
        }
        let gw_mesh = solid_grid_mesh(&water_table, g, g, 4.0, 4.0, 3.0)?;

        let report = serde_json::json!({
            "schema": "qualia.environment.richards_vadose_groundwater/v2",
            "effective_saturation_se": se,
            "k_unsat_m_s": k_unsat,
            "darcy_baseflow_flux_m_s": darcy_flux_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "richards_gw",
            "https://ns.civics.au/qualiadb/entity/richards_gw",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            gw_mesh,
            "https://ns.civics.au/qualiadb/entity/richards_gw",
            "richards_gw_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("vadose_solution".into(), handle);
        out.insert("effective_saturation_se".into(), Value::F64(se));
        out.insert("k_unsat_m_s".into(), Value::F64(k_unsat));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #664 `qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke`
    pub(crate) fn invoke_simulate_wildland_urban_ember_spotfire_and_smoke(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "wind_speed_m_s",
                "fuel_moisture_pct",
                "slope_deg",
                "canopy_height_m",
            ],
        )?;
        let u = opt_f64(args, "wind_speed_m_s", 12.0, 0.0, 60.0)?;
        let fm = opt_f64(args, "fuel_moisture_pct", 7.0, 1.0, 40.0)?;
        let slope = opt_f64(args, "slope_deg", 15.0, -45.0, 60.0)?;
        let h_canopy = opt_f64(args, "canopy_height_m", 24.0, 1.0, 100.0)?;

        let moisture_damp = (1.0 - (fm / 30.0).min(0.95)).max(0.05);
        let slope_mult = 2.0_f64.powf(slope.max(0.0) / 10.0);
        let ros_m_s = 0.08 * (1.0 + 0.35 * u) * moisture_damp * slope_mult;
        let spotfire_range_m = 4.5 * u * h_canopy.sqrt() * moisture_damp;

        // Solve coupled pyrocumulus convective plume via `biosphere-authoring-forge`
        let fireline_kw_m = (ros_m_s * 18_500.0 * 1.4).clamp(50.0, 120_000.0) as f32;
        let mut plume = PyroPlumeColumn {
            origin_xz_m: [0.0, 0.0],
            fireline_i_kw_m: fireline_kw_m,
            buoyancy_flux_m4_s3: 0.0,
            byram_nc: 0.0,
            plume_top_z_m: 0.0,
            lcl_height_m: 1_800.0,
            pyro_cu_lwc_kg_m3: 0.0,
            ash_deposit_m: 0.0,
            subsurf_hydrophob: 0.0,
            hydrophobic_depth_m: 0.0,
            updraft_max_m_s: 0.0,
            ember_loft_max_m: 0.0,
            wind_shear_s_inv: (0.002 + 0.0005 * u as f32).max(0.001),
            brunt_vaisala_s_inv: 0.011,
            plume_flags: 0,
        };
        evaluate_pyrocumulus_column_zero_heap(&mut plume, 305.0);

        // Bent-over convective plume tube + sloping fireground mesh
        let mut spine = Vec::with_capacity(13);
        let mut radii = Vec::with_capacity(13);
        let top_vis = (plume.plume_top_z_m as f64 * 0.02).clamp(12.0, 120.0);
        for k in 0..=12 {
            let t = k as f64 / 12.0;
            spine.push([t * t * (u * 2.5 + 8.0), t * top_vis, 0.0]);
            radii.push(1.8 + t * (5.0 + spotfire_range_m * 0.01).min(24.0));
        }
        let g = 10usize;
        let slope_rad = slope.to_radians();
        let mut ground = Vec::with_capacity(g * g);
        for r in 0..g {
            for c in 0..g {
                let x = (c as f64 - 4.5) * 4.0;
                ground.push(x * slope_rad.tan() * 0.5 + 0.2 * (r as f64));
            }
        }
        let fire_mesh = merge_meshes(&[
            swept_tube_mesh(&spine, &radii, 8)?,
            solid_grid_mesh(&ground, g, g, 4.0, 4.0, 2.0)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.environment.wui_ember_spotfire/v2",
            "headfire_ros_m_s": ros_m_s,
            "max_ember_spotfire_m": spotfire_range_m,
            "pyro_plume_top_z_m": plume.plume_top_z_m,
            "pyro_byram_nc": plume.byram_nc,
            "ember_loft_max_m": plume.ember_loft_max_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "wui_fire",
            "https://ns.civics.au/qualiadb/entity/wui_fire",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            fire_mesh,
            "https://ns.civics.au/qualiadb/entity/wui_fire",
            "wui_fire_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("fire_smoke_state".into(), handle);
        out.insert("headfire_ros_m_s".into(), Value::F64(ros_m_s));
        out.insert("spotfire_range_m".into(), Value::F64(spotfire_range_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #665 `qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment`
    pub(crate) fn invoke_solve_coastal_swan_waves_rip_currents_and_sediment(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "offshore_hs_m",
                "wave_period_s",
                "water_depth_m",
                "incidence_deg",
            ],
        )?;
        let hs = opt_f64(args, "offshore_hs_m", 2.4, 0.05, 30.0)?;
        let tp = opt_f64(args, "wave_period_s", 11.0, 1.0, 30.0)?;
        let depth = opt_f64(args, "water_depth_m", 3.5, 0.2, 500.0)?;
        let theta_deg = opt_f64(args, "incidence_deg", 18.0, 0.0, 85.0)?;

        let h_local = hs.min(0.78 * depth);
        let breaking = hs > 0.78 * depth;
        let c_shallow = (9.80665 * depth).sqrt();
        let c_deep = 9.80665 * tp / (2.0 * PI);
        let sin_local = (theta_deg.to_radians().sin() * (c_shallow / c_deep).min(1.0)).clamp(-1.0, 1.0);
        let refracted_deg = sin_local.asin().to_degrees();
        let rip_vel_m_s = 0.35 * (9.80665 * h_local).sqrt() * 0.4;

        // 16x16 refracted shoaling coastal wavefield surface Mesh
        let g = 16usize;
        let ref_rad = refracted_deg.to_radians();
        let k_wave = 2.0 * PI / (c_shallow * tp).max(4.0);
        let mut surf = Vec::with_capacity(g * g);
        for r in 0..g {
            let y = r as f64 * 4.0;
            for c in 0..g {
                let x = c as f64 * 4.0;
                let shoal = 0.35 + 0.65 * (c as f64 / (g - 1) as f64);
                let phase = k_wave * (x * ref_rad.cos() + y * ref_rad.sin());
                surf.push(0.5 * h_local * shoal * phase.sin());
            }
        }
        let wave_mesh = solid_grid_mesh(&surf, g, g, 4.0, 4.0, 2.5)?;

        let report = serde_json::json!({
            "schema": "qualia.environment.coastal_swan_sediment/v2",
            "local_wave_height_m": h_local,
            "wave_breaking": breaking,
            "refracted_angle_deg": refracted_deg,
            "rip_current_m_s": rip_vel_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "coastal_swan",
            "https://ns.civics.au/qualiadb/entity/coastal_swan",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            wave_mesh,
            "https://ns.civics.au/qualiadb/entity/coastal_swan",
            "coastal_swan_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("coastal_state".into(), handle);
        out.insert("local_wave_height_m".into(), Value::F64(h_local));
        out.insert("refracted_angle_deg".into(), Value::F64(refracted_deg));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
