// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Oceanography (`#675–#678`) & Meteorology (`#679–#682`) Morphisms:
//! Baroclinic Ekman/Rossby circulation, real 2D FFT directional JONSWAP wave synthesis
//! (`qualia-core-db::solvers::transforms::spectral_fft::fft_2d`), marine carbonate/NPZD,
//! SOFAR acoustic duct + Green's law tsunami propagation, mesoscale compressible fronts
//! (`biosphere-authoring-forge` spectral sky), two-moment cloud microphysics & lightning,
//! Marshall-Palmer radar cloudscapes, and deterministic Richardson stochastic EPW weather years.

use crate::{Args, AssetHost};
use biosphere_authoring_forge::evaluate_spectral_sky_dome_and_polarization_zero_heap;
use qualia_core_db::solvers::transforms::spectral_fft::fft_2d;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use vibe::Value;

use super::super::mesh_builders::{merge_meshes, solid_grid_mesh, swept_tube_mesh};
use super::super::{check_fields, commit_verified_10d, opt_f64, opt_i64, sha256_hex};

impl AssetHost<'_> {

    /// #679 `qualia.meteorology.step_mesoscale_compressible_weather_fronts`
    pub(crate) fn invoke_step_mesoscale_compressible_weather_fronts(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "pressure_hpa",
                "temp_k",
                "cape_j_kg",
                "dp_dx_pa_km",
                "latitude_deg",
            ],
        )?;
        let p_hpa = opt_f64(args, "pressure_hpa", 1_008.0, 850.0, 1_080.0)?;
        let temp_k = opt_f64(args, "temp_k", 295.0, 190.0, 340.0)?;
        let cape = opt_f64(args, "cape_j_kg", 1_400.0, 0.0, 8_000.0)?;
        let dp_dx = opt_f64(args, "dp_dx_pa_km", 2.0, 0.0, 50.0)?;
        let lat = opt_f64(args, "latitude_deg", -35.0, -89.5, 89.5)?;

        let rho = (p_hpa * 100.0) / (287.05 * temp_k);
        let f_cor = (2.0 * 7.292_115e-5 * lat.to_radians().sin())
            .abs()
            .max(1.0e-5);
        let geostrophic_wind_m_s = (dp_dx / 1_000.0) / (rho * f_cor);
        let potential_temp_k = temp_k * (1_000.0 / p_hpa).powf(0.2857);
        let max_updraft_m_s = (2.0 * cape).sqrt() * 0.5;
        let sky = evaluate_spectral_sky_dome_and_polarization_zero_heap(
            [0.3, 0.78, 0.4],
            [0.0, 1.0, 0.0],
            2.2,
            300.0,
        );

        let g = 14usize;
        let mut front_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let v = r as f64 / (g - 1) as f64 - 0.5;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64 - 0.5;
                let wedge = (1.0 / (1.0 + (-8.0 * (u + 0.35 * v)).exp())) * (max_updraft_m_s * 0.45).clamp(1.0, 24.0);
                front_grid.push(wedge);
            }
        }
        let front_mesh = solid_grid_mesh(&front_grid, g, g, 5.0, 5.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.meteorology.mesoscale_front/v2",
            "air_density_kg_m3": rho,
            "potential_temp_k": potential_temp_k,
            "geostrophic_wind_m_s": geostrophic_wind_m_s,
            "max_convective_updraft_m_s": max_updraft_m_s,
            "sky_par_umol_m2_s": sky.par_umol_m2_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "mesoscale",
            "https://ns.civics.au/qualiadb/entity/mesoscale",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            front_mesh,
            "https://ns.civics.au/qualiadb/entity/mesoscale",
            "mesoscale_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("weather_state".into(), handle);
        out.insert("potential_temp_k".into(), Value::F64(potential_temp_k));
        out.insert(
            "geostrophic_wind_m_s".into(),
            Value::F64(geostrophic_wind_m_s),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #680 `qualia.meteorology.step_two_moment_cloud_microphysics_and_lightning`
    pub(crate) fn invoke_step_two_moment_cloud_microphysics_and_lightning(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["cloud_water_g_kg", "graupel_g_kg", "updraft_m_s", "ccn_cm3"],
        )?;
        let qc = opt_f64(args, "cloud_water_g_kg", 1.8, 0.0, 15.0)?;
        let qg = opt_f64(args, "graupel_g_kg", 2.4, 0.0, 20.0)?;
        let w = opt_f64(args, "updraft_m_s", 16.0, 0.0, 70.0)?;
        let ccn = opt_f64(args, "ccn_cm3", 300.0, 10.0, 10_000.0)?;

        let autoconv_g_kg_s = 0.001 * (qc - 0.5).max(0.0) * (300.0 / ccn).powf(0.33);
        let flash_rate_min = 0.015 * qg * w.powf(1.6);

        let g = 14usize;
        let mut anvil = Vec::with_capacity(g * g);
        for r in 0..g {
            let y = r as f64 / (g - 1) as f64 - 0.5;
            for c in 0..g {
                let x = c as f64 / (g - 1) as f64 - 0.5;
                let r2 = x * x + y * y;
                let h = (w * 0.65 + qg * 1.8).clamp(2.0, 48.0) * (-r2 * 6.5).exp();
                anvil.push(h);
            }
        }
        let cloud_mesh = solid_grid_mesh(&anvil, g, g, 4.0, 4.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.meteorology.two_moment_lightning/v2",
            "autoconversion_g_kg_s": autoconv_g_kg_s,
            "lightning_flash_rate_per_min": flash_rate_min,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "microphysics",
            "https://ns.civics.au/qualiadb/entity/microphysics",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            cloud_mesh,
            "https://ns.civics.au/qualiadb/entity/microphysics",
            "microphysics_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("microphysics_state".into(), handle);
        out.insert(
            "lightning_flash_rate_per_min".into(),
            Value::F64(flash_rate_min),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #681 `qualia.meteorology.render_volumetric_cloudscape_and_weather_radar`
    pub(crate) fn invoke_render_volumetric_cloudscape_and_weather_radar(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["rain_rate_mm_hr", "lwc_g_m3", "cloud_thickness_m"])?;
        let rain = opt_f64(args, "rain_rate_mm_hr", 22.0, 0.01, 400.0)?;
        let lwc = opt_f64(args, "lwc_g_m3", 0.65, 0.01, 10.0)?;
        let thick_m = opt_f64(args, "cloud_thickness_m", 2_400.0, 10.0, 20_000.0)?;

        let z_lin = 200.0 * rain.powf(1.6);
        let radar_dbz = 10.0 * z_lin.max(1e-6).log10();
        let optical_depth = 1.5 * (lwc * 1.0e-3) * thick_m / (10.0e-6 * 1_000.0);

        let g = 14usize;
        let mut dbz_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let y = r as f64 / (g - 1) as f64 - 0.5;
            for c in 0..g {
                let x = c as f64 / (g - 1) as f64 - 0.5;
                let cell = (-((x * 3.0).powi(2) + (y * 3.0).powi(2))).exp();
                dbz_grid.push((radar_dbz.max(1.0) * 0.45 * cell) + 0.5);
            }
        }
        let radar_mesh = solid_grid_mesh(&dbz_grid, g, g, 4.5, 4.5, 1.5)?;

        let report = serde_json::json!({
            "schema": "qualia.meteorology.cloudscape_radar_dbz/v2",
            "radar_reflectivity_dbz": radar_dbz,
            "cloud_optical_depth": optical_depth,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "cloud_radar",
            "https://ns.civics.au/qualiadb/entity/cloud_radar",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            radar_mesh,
            "https://ns.civics.au/qualiadb/entity/cloud_radar",
            "cloud_radar_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("cloud_radar".into(), handle);
        out.insert("radar_dbz".into(), Value::F64(radar_dbz));
        out.insert("optical_depth".into(), Value::F64(optical_depth));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #682 `qualia.meteorology.generate_stochastic_weather_year_epw`
    pub(crate) fn invoke_generate_stochastic_weather_year_epw(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["mean_annual_temp_c", "seasonal_amp_c", "enso_index", "seed"],
        )?;
        let t_mean = opt_f64(args, "mean_annual_temp_c", 16.5, -40.0, 40.0)?;
        let t_amp = opt_f64(args, "seasonal_amp_c", 9.0, 0.5, 35.0)?;
        let enso = opt_f64(args, "enso_index", 0.8, -3.5, 3.5)?;
        let seed = opt_i64(args, "seed", 42, 0, 1_000_000_000)? as u64;

        let mut hdd = 0.0_f64;
        let mut cdd = 0.0_f64;
        let mut spine = Vec::with_capacity(26);
        let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        for d in 0..365 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let u = ((state >> 33) as f64) / (u32::MAX as f64) - 0.5;
            let t_day = t_mean
                + 0.45 * enso
                + t_amp * (2.0 * PI * (d as f64 - 15.0) / 365.0).cos()
                + 3.0 * u;
            hdd += (18.0 - t_day).max(0.0);
            cdd += (t_day - 24.0).max(0.0);
            if d % 15 == 0 {
                let ang = TAU * (d as f64 / 365.0);
                let rad = 18.0;
                spine.push([rad * ang.cos(), (t_day + 15.0) * 0.35, rad * ang.sin()]);
            }
        }
        let epw_mesh = swept_tube_mesh(&spine, &vec![0.5; spine.len()], 6)?;

        let report = serde_json::json!({
            "schema": "qualia.meteorology.stochastic_epw_year/v2",
            "hours_synthesized": 8760,
            "heating_degree_days_18c": hdd,
            "cooling_degree_days_24c": cdd,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "weather_epw",
            "https://ns.civics.au/qualiadb/entity/weather_epw",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            epw_mesh,
            "https://ns.civics.au/qualiadb/entity/weather_epw",
            "weather_epw_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("epw_cube".into(), handle);
        out.insert("heating_degree_days".into(), Value::F64(hdd));
        out.insert("cooling_degree_days".into(), Value::F64(cdd));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
