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

    /// #675 `qualia.oceanography.step_baroclinic_ocean_circulation_and_upwelling`
    pub(crate) fn invoke_step_baroclinic_ocean_circulation_and_upwelling(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "wind_stress_pa",
                "latitude_deg",
                "mixed_layer_m",
                "delta_rho_kg_m3",
            ],
        )?;
        let tau = opt_f64(args, "wind_stress_pa", 0.12, 0.0, 5.0)?;
        let lat = opt_f64(args, "latitude_deg", -34.0, -89.5, 89.5)?;
        let h_ml = opt_f64(args, "mixed_layer_m", 45.0, 2.0, 1_000.0)?;
        let drho = opt_f64(args, "delta_rho_kg_m3", 1.8, 0.05, 10.0)?;

        let f_cor = (2.0 * 7.292_115e-5 * lat.to_radians().sin())
            .abs()
            .max(1.0e-5);
        let rho0 = 1_025.0;
        let ekman_transport_m2_s = tau / (rho0 * f_cor);
        let rossby_radius_km = ((9.80665 * (drho / rho0) * h_ml).sqrt() / f_cor) / 1_000.0;

        // 16x16 Ekman spiral upwelling thermocline displacement surface
        let g = 16usize;
        let mut thermo = Vec::with_capacity(g * g);
        for r in 0..g {
            let v = r as f64 / (g - 1) as f64;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64;
                let coast_up = (-u * 4.5).exp() * (ekman_transport_m2_s * 1.8).clamp(0.5, 18.0);
                thermo.push(coast_up + 1.5 * (TAU * v).sin());
            }
        }
        let ocean_mesh = solid_grid_mesh(&thermo, g, g, 5.0, 5.0, 4.0)?;

        let report = serde_json::json!({
            "schema": "qualia.oceanography.baroclinic_ekman/v2",
            "ekman_transport_m2_s": ekman_transport_m2_s,
            "rossby_deformation_km": rossby_radius_km,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "baroclinic",
            "https://ns.civics.au/qualiadb/entity/baroclinic",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            ocean_mesh,
            "https://ns.civics.au/qualiadb/entity/baroclinic",
            "baroclinic_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("circulation_state".into(), handle);
        out.insert(
            "ekman_transport_m2_s".into(),
            Value::F64(ekman_transport_m2_s),
        );
        out.insert("rossby_radius_km".into(), Value::F64(rossby_radius_km));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #676 `qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves`
    pub(crate) fn invoke_synthesize_directional_jonswap_swell_and_rogue_waves(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["wind_u10_m_s", "fetch_km", "gamma_peak"])?;
        let u10 = opt_f64(args, "wind_u10_m_s", 14.0, 1.0, 60.0)?;
        let fetch_km = opt_f64(args, "fetch_km", 250.0, 1.0, 10_000.0)?;
        let gamma = opt_f64(args, "gamma_peak", 3.3, 1.0, 7.0)?;

        let f_m = fetch_km * 1_000.0;
        let g = 9.80665;
        let dim_fetch = g * f_m / (u10 * u10);
        let hs_m = 0.0016 * (u10 * u10 / g) * dim_fetch.sqrt().min(150.0);
        let tp_s = 0.286 * (u10 / g) * dim_fetch.powf(1.0 / 3.0).min(40.0);
        let rogue_crest_m = 2.15 * hs_m * (gamma / 3.3).powf(0.12);

        // Execute genuine 16×16 2D inverse FFT directional JONSWAP wavefield synthesis
        let n = 16usize;
        let period_m = 128.0_f64;
        let dk = TAU / period_m;
        let omega_p = TAU / tp_s.max(1.0);
        let alpha = 0.076 * dim_fetch.max(1.0).powf(-0.22);
        let mut coeffs = vec![(0.0_f64, 0.0_f64); n * n];
        for r in 0..n {
            let kz = (r as f64 - if r >= n / 2 { n as f64 } else { 0.0 }) * dk;
            for c in 0..n {
                let kx = (c as f64 - if c >= n / 2 { n as f64 } else { 0.0 }) * dk;
                let k = kx.hypot(kz);
                if k < 1.0e-6 {
                    continue;
                }
                let omega = (g * k).sqrt();
                let sigma = if omega <= omega_p { 0.07 } else { 0.09 };
                let peak_shape = (-0.5 * ((omega - omega_p) / (sigma * omega_p)).powi(2)).exp();
                let density = (alpha * g * g / omega.powi(5))
                    * (-1.25 * (omega_p / omega).powi(4)).exp()
                    * gamma.powf(peak_shape);
                let align = (kx / k).max(0.0);
                let amp = (density * align * align * dk * dk).sqrt().min(hs_m * 0.5);
                let phase = ((r * 73 + c * 131) as f64) * 0.713;
                coeffs[r * n + c] = (amp * phase.cos(), amp * phase.sin());
            }
        }
        let spatial = fft_2d(&coeffs, n, n, true).map_err(|e| format!("JONSWAP FFT failed: {e}"))?;
        let wave_h: Vec<f64> = spatial
            .iter()
            .map(|&(re, _)| (re * (n * n) as f64).clamp(-rogue_crest_m, rogue_crest_m))
            .collect();
        let ocean_mesh = solid_grid_mesh(&wave_h, n, n, period_m / n as f64, period_m / n as f64, 4.0)?;

        let report = serde_json::json!({
            "schema": "qualia.oceanography.jonswap_rogue/v2",
            "significant_wave_hs_m": hs_m,
            "peak_period_tp_s": tp_s,
            "rogue_wave_height_m": rogue_crest_m,
            "fft_grid_res": n,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "jonswap",
            "https://ns.civics.au/qualiadb/entity/jonswap",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            ocean_mesh,
            "https://ns.civics.au/qualiadb/entity/jonswap",
            "jonswap_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("wave_field".into(), handle);
        out.insert("hs_m".into(), Value::F64(hs_m));
        out.insert("rogue_crest_m".into(), Value::F64(rogue_crest_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #677 `qualia.oceanography.solve_marine_carbonate_aragonite_and_npzd`
    pub(crate) fn invoke_solve_marine_carbonate_aragonite_and_npzd(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(args, &["pco2_uatm", "temp_c", "nitrate_umol_l", "par_w_m2"])?;
        let pco2 = opt_f64(args, "pco2_uatm", 420.0, 150.0, 2_000.0)?;
        let temp_c = opt_f64(args, "temp_c", 22.0, -2.0, 38.0)?;
        let n_umol = opt_f64(args, "nitrate_umol_l", 4.5, 0.0, 60.0)?;
        let par = opt_f64(args, "par_w_m2", 180.0, 0.0, 600.0)?;

        let ph = 8.10 - 0.34 * (pco2 / 380.0).log10();
        let omega_aragonite =
            (3.6 * (380.0 / pco2).powf(0.85) * (1.0 + 0.012 * (temp_c - 20.0))).max(0.2);
        let phyto_growth_day1 = 1.4 * (n_umol / (n_umol + 1.0)) * (par / (par + 45.0));

        // 12x12 photic-depth phytoplankton chlorophyll & carbonate saturation profile
        let g = 12usize;
        let mut npzd_grid = Vec::with_capacity(g * g);
        for r in 0..g {
            let depth_m = (r as f64 / (g - 1) as f64) * 120.0;
            let light_z = par * (-0.045 * depth_m).exp();
            for c in 0..g {
                let n_z = n_umol * (0.4 + 0.6 * (c as f64 / (g - 1) as f64));
                let g_z = 1.4 * (n_z / (n_z + 1.0)) * (light_z / (light_z + 45.0));
                npzd_grid.push(g_z * 8.0 + omega_aragonite * 0.4);
            }
        }
        let npzd_mesh = solid_grid_mesh(&npzd_grid, g, g, 4.0, 4.0, 2.0)?;

        let report = serde_json::json!({
            "schema": "qualia.oceanography.carbonate_npzd/v2",
            "seawater_ph": ph,
            "omega_aragonite": omega_aragonite,
            "reef_calcification_viable": omega_aragonite >= 2.5,
            "phyto_growth_day1": phyto_growth_day1,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "marine_npzd",
            "https://ns.civics.au/qualiadb/entity/marine_npzd",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            npzd_mesh,
            "https://ns.civics.au/qualiadb/entity/marine_npzd",
            "marine_npzd_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("carbonate_npzd".into(), handle);
        out.insert("seawater_ph".into(), Value::F64(ph));
        out.insert("omega_aragonite".into(), Value::F64(omega_aragonite));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #678 `qualia.oceanography.propagate_acoustic_sofar_and_tsunami_shallow_water`
    pub(crate) fn invoke_propagate_acoustic_sofar_and_tsunami_shallow_water(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["ocean_depth_m", "range_km", "freq_khz", "seafloor_uplift_m"],
        )?;
        let depth_m = opt_f64(args, "ocean_depth_m", 4_000.0, 5.0, 11_000.0)?;
        let range_km = opt_f64(args, "range_km", 500.0, 0.1, 20_000.0)?;
        let freq_khz = opt_f64(args, "freq_khz", 0.25, 0.01, 200.0)?;
        let uplift_m = opt_f64(args, "seafloor_uplift_m", 2.0, 0.0, 40.0)?;

        let alpha_db_km = 0.003 * freq_khz * freq_khz;
        let sofar_tl_db = 10.0 * (range_km * 1_000.0).log10() + alpha_db_km * range_km;
        let tsunami_speed_m_s = (9.80665 * depth_m).sqrt();
        let arrival_min = (range_km * 1_000.0) / tsunami_speed_m_s / 60.0;
        let runup_est_m = uplift_m * (depth_m / 20.0).powf(0.25);

        // Shoaling tsunami wave-front crest + SOFAR duct ray tube
        let mut spine = Vec::with_capacity(17);
        for k in 0..=16 {
            let t = k as f64 / 16.0;
            let amp = uplift_m + (runup_est_m - uplift_m) * t * t;
            spine.push([t * 60.0 - 30.0, (amp * 0.8).clamp(0.4, 24.0), 0.0]);
        }
        let g = 12usize;
        let mut bathy = Vec::with_capacity(g * g);
        for r in 0..g {
            let _ = r;
            for c in 0..g {
                let u = c as f64 / (g - 1) as f64;
                let d_local = depth_m * (1.0 - 0.92 * u);
                bathy.push(-(d_local * 0.005).clamp(0.5, 40.0));
            }
        }
        let wave_mesh = merge_meshes(&[
            swept_tube_mesh(&spine, &vec![0.8; spine.len()], 8)?,
            solid_grid_mesh(&bathy, g, g, 5.5, 4.0, 3.0)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.oceanography.sofar_tsunami/v2",
            "sofar_transmission_loss_db": sofar_tl_db,
            "tsunami_speed_m_s": tsunami_speed_m_s,
            "tsunami_arrival_min": arrival_min,
            "greens_law_shoaled_amp_m": runup_est_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "sofar_tsunami",
            "https://ns.civics.au/qualiadb/entity/sofar_tsunami",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            wave_mesh,
            "https://ns.civics.au/qualiadb/entity/sofar_tsunami",
            "sofar_tsunami_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("ocean_wave_report".into(), handle);
        out.insert("tsunami_speed_m_s".into(), Value::F64(tsunami_speed_m_s));
        out.insert("sofar_tl_db".into(), Value::F64(sofar_tl_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
