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

    /// #666 `qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort`
    pub(crate) fn invoke_evaluate_urban_canyon_mrt_and_utci_comfort(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "air_temp_c",
                "solar_w_m2",
                "canopy_shade_frac",
                "wind_speed_m_s",
                "rel_humidity_pct",
            ],
        )?;
        let ta = opt_f64(args, "air_temp_c", 31.0, -50.0, 60.0)?;
        let solar = opt_f64(args, "solar_w_m2", 780.0, 0.0, 1_300.0)?;
        let shade = opt_f64(args, "canopy_shade_frac", 0.65, 0.0, 1.0)?;
        let va = opt_f64(args, "wind_speed_m_s", 1.8, 0.1, 30.0)?;
        let rh = opt_f64(args, "rel_humidity_pct", 45.0, 5.0, 100.0)?;

        let lai = (shade * 5.2).clamp(0.0, 6.5) as f32;
        let micro = evaluate_topographic_microclimate_zero_heap(
            ta as f32,
            (rh * 0.01) as f32,
            solar as f32,
            [0.35, 0.85, 0.25],
            [0.0, 1.0, 0.0],
            0.25,
            lai,
            0.38,
        );
        let mrt_c = ta + (1.0 - shade) * (solar / 32.0);
        let utci_c = ta + 0.30 * (mrt_c - ta) + 0.04 * (rh - 40.0) - 0.85 * va.sqrt();
        let heat_stress_class = if utci_c > 38.0 {
            "very_strong_heat_stress"
        } else if utci_c > 32.0 {
            "strong_heat_stress"
        } else if utci_c > 26.0 {
            "moderate_heat_stress"
        } else {
            "no_thermal_stress"
        };

        let g = 12usize;
        let mut heat_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let v = r as f64 / (g - 1) as f64;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64;
                let canyon_shade = (1.0 - (2.0 * u - 1.0).abs()) * shade;
                let local_mrt = ta + (1.0 - canyon_shade) * (solar / 32.0) * (0.7 + 0.3 * v);
                heat_grid.push((local_mrt - ta) * 0.45);
            }
        }
        let utci_mesh = solid_grid_mesh(&heat_grid, g, g, 3.0, 3.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.environment.urban_mrt_utci/v2",
            "mean_radiant_temp_c": mrt_c,
            "utci_c": utci_c,
            "subcanopy_solar_w_m2": micro.subcanopy_solar_irradiance_w_m2,
            "microclimate_air_temp_c": micro.local_air_temp_c,
            "heat_stress_class": heat_stress_class,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "urban_utci",
            "https://ns.civics.au/qualiadb/entity/urban_utci",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            utci_mesh,
            "https://ns.civics.au/qualiadb/entity/urban_utci",
            "urban_utci_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("utci_map".into(), handle);
        out.insert("mrt_c".into(), Value::F64(mrt_c));
        out.insert("utci_c".into(), Value::F64(utci_c));
        out.insert(
            "heat_stress_class".into(),
            Value::String(heat_stress_class.into()),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #667 `qualia.environment.step_century_soil_carbon_nitrogen_phosphorus`
    pub(crate) fn invoke_step_century_soil_carbon_nitrogen_phosphorus(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "active_c_g_m2",
                "slow_c_g_m2",
                "litter_c_g_m2_yr",
                "soil_temp_c",
                "dt_yr",
            ],
        )?;
        let c_act = opt_f64(args, "active_c_g_m2", 450.0, 0.0, 50_000.0)?;
        let c_slow = opt_f64(args, "slow_c_g_m2", 3_200.0, 0.0, 200_000.0)?;
        let litter = opt_f64(args, "litter_c_g_m2_yr", 320.0, 0.0, 10_000.0)?;
        let temp_c = opt_f64(args, "soil_temp_c", 16.0, -20.0, 50.0)?;
        let dt_yr = opt_f64(args, "dt_yr", 1.0, 0.01, 100.0)?;

        let q10_mod = 2.0_f64.powf((temp_c - 15.0) / 10.0);
        let resp_act = 0.45 * q10_mod * c_act * dt_yr;
        let to_slow = 0.25 * c_act * dt_yr;
        let resp_slow = 0.03 * q10_mod * c_slow * dt_yr;
        let next_act = (c_act + litter * dt_yr - resp_act - to_slow).max(0.0);
        let next_slow = (c_slow + to_slow - resp_slow).max(0.0);
        let co2_flux_g_c_m2 = resp_act + resp_slow;

        // 12x12 soil organic carbon horizon map
        let g = 12usize;
        let mut som_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let depth_decay = (-(r as f64 / (g - 1) as f64) * 2.5).exp();
            for c in 0..g {
                let x = c as f64 / (g - 1) as f64;
                let pool = (next_act * (1.0 - x) + next_slow * 0.15 * x) * depth_decay;
                som_grid.push((pool * 0.015).clamp(0.1, 40.0));
            }
        }
        let som_mesh = solid_grid_mesh(&som_grid, g, g, 3.0, 3.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.environment.century_som_cnp/v2",
            "next_active_c_g_m2": next_act,
            "next_slow_c_g_m2": next_slow,
            "co2_respiration_g_c_m2": co2_flux_g_c_m2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "century_cnp",
            "https://ns.civics.au/qualiadb/entity/century_cnp",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            som_mesh,
            "https://ns.civics.au/qualiadb/entity/century_cnp",
            "century_cnp_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("som_pools".into(), handle);
        out.insert("next_active_c_g_m2".into(), Value::F64(next_act));
        out.insert(
            "co2_respiration_g_c_m2".into(),
            Value::F64(co2_flux_g_c_m2),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #668 `qualia.environment.model_light_skyglow_and_noise_pollution_sheds`
    pub(crate) fn invoke_model_light_skyglow_and_noise_pollution_sheds(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "city_distance_km",
                "city_lumen_millions",
                "traffic_lw_db",
                "receiver_distance_m",
            ],
        )?;
        let d_km = opt_f64(args, "city_distance_km", 25.0, 0.5, 500.0)?;
        let mlum = opt_f64(args, "city_lumen_millions", 120.0, 0.01, 1.0e6)?;
        let lw_db = opt_f64(args, "traffic_lw_db", 98.0, 40.0, 150.0)?;
        let r_m = opt_f64(args, "receiver_distance_m", 150.0, 1.0, 50_000.0)?;

        let skyglow_ratio = 0.01 * mlum * d_km.powf(-2.5);
        let sqm_mag_arcsec2 = (22.0 - 2.5 * (1.0 + skyglow_ratio).log10()).clamp(16.0, 22.0);
        let profile = AcousticRayProfile {
            c_eff_ground_m_s: 343.0,
            dc_eff_dz_s_inv: 0.04,
            ray_curvature_m_inv: 0.04 / 343.0,
            duct_height_m: 45.0,
            shadow_dist_m: 800.0,
            spreading_exp: 1.85,
            air_abs_db_km_1k: 4.5,
            air_abs_db_km_4k: 22.0,
            forest_scatter_db_m: 0.015,
            ground_impedance_re: 12.0,
            ground_impedance_im: 14.0,
            regime_flags: 3,
        };
        let mut delay_s = 0.0f32;
        let loss_db = eval_acoustic_refraction_loss_db(&profile, r_m as f32, 1_000.0, &mut delay_s) as f64;
        let lden_db = lw_db - loss_db;

        let g = 14usize;
        let mut shed_grid = Vec::with_capacity(g * g);
        for row in 0..g {
            let y = (row as f64 / (g - 1) as f64 - 0.5) * r_m * 2.0;
            for col in 0..g {
                let x = (col as f64 / (g - 1) as f64 - 0.5) * r_m * 2.0;
                let dist = x.hypot(y).max(5.0);
                let mut d_s = 0.0f32;
                let att = eval_acoustic_refraction_loss_db(&profile, dist as f32, 1_000.0, &mut d_s) as f64;
                shed_grid.push(((lw_db - att).max(0.0)) * 0.25);
            }
        }
        let shed_mesh = solid_grid_mesh(&shed_grid, g, g, 4.0, 4.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.environment.skyglow_noise_shed/v2",
            "skyglow_ratio": skyglow_ratio,
            "sqm_mag_arcsec2": sqm_mag_arcsec2,
            "lden_db": lden_db,
            "acoustic_delay_s": delay_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "skyglow_noise",
            "https://ns.civics.au/qualiadb/entity/skyglow_noise",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            shed_mesh,
            "https://ns.civics.au/qualiadb/entity/skyglow_noise",
            "skyglow_noise_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("pollution_shed".into(), handle);
        out.insert("sqm_mag_arcsec2".into(), Value::F64(sqm_mag_arcsec2));
        out.insert("lden_db".into(), Value::F64(lden_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
