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
    /// #657 `hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris`
    pub(crate) fn invoke_integrate_symplectic_nbody_and_spice_ephemeris(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["semi_major_au", "eccentricity", "transfer_target_au", "steps"])?;
        let a1_au = opt_f64(args, "semi_major_au", 1.0, 0.1, 100.0)?;
        let ecc = opt_f64(args, "eccentricity", 0.0167, 0.0, 0.95)?;
        let a2_au = opt_f64(args, "transfer_target_au", 1.524, 0.1, 100.0)?;
        let steps = opt_i64(args, "steps", 360, 16, 4_000)? as usize;

        // Velocity-Verlet symplectic 2-body Kepler integration in AU / yr (GM = 4*pi^2)
        let gm = 4.0 * PI * PI;
        let mut x = a1_au * (1.0 - ecc);
        let mut y = 0.0_f64;
        let mut vx = 0.0_f64;
        let mut vy = (gm * (1.0 + ecc) / (a1_au * (1.0 - ecc))).sqrt();
        let e0 = 0.5 * (vx * vx + vy * vy) - gm / (x * x + y * y).sqrt();
        let period_yr = a1_au.powf(1.5);
        let dt = period_yr / steps as f64;
        let mut max_de = 0.0_f64;
        for _ in 0..steps {
            let r3 = (x * x + y * y).sqrt().powi(3);
            let (ax0, ay0) = (-gm * x / r3, -gm * y / r3);
            x += vx * dt + 0.5 * ax0 * dt * dt;
            y += vy * dt + 0.5 * ay0 * dt * dt;
            let r3n = (x * x + y * y).sqrt().powi(3);
            let (ax1, ay1) = (-gm * x / r3n, -gm * y / r3n);
            vx += 0.5 * (ax0 + ax1) * dt;
            vy += 0.5 * (ay0 + ay1) * dt;
            let e = 0.5 * (vx * vx + vy * vy) - gm / (x * x + y * y).sqrt();
            max_de = max_de.max((e - e0).abs());
        }
        // Hohmann transfer delta-V (m/s)
        const GM_SUN_SI: f64 = 1.327_124_400_18e20;
        const AU_M: f64 = 1.495_978_707e11;
        let r1 = a1_au * AU_M;
        let r2 = a2_au * AU_M;
        let dv1 = (GM_SUN_SI / r1).sqrt() * ((2.0 * r2 / (r1 + r2)).sqrt() - 1.0).abs();
        let dv2 = (GM_SUN_SI / r2).sqrt() * (1.0 - (2.0 * r1 / (r1 + r2)).sqrt()).abs();
        let hohmann_dv_m_s = dv1 + dv2;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.symplectic_nbody_porkchop/v1",
            "period_yr": period_yr,
            "max_energy_drift_rel": max_de / e0.abs().max(1e-9),
            "hohmann_delta_v_m_s": hohmann_dv_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("symplectic_nbody", "https://ns.civics.au/qualiadb/entity/symplectic_nbody", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/symplectic_nbody", "symplectic_nbody_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("trajectory_bundle".into(), handle);
        out.insert("hohmann_delta_v_m_s".into(), Value::F64(hohmann_dv_m_s));
        out.insert("max_energy_drift_rel".into(), Value::F64(max_de / e0.abs().max(1e-9)));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #658 `hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere`
    pub(crate) fn invoke_synthesize_cratered_airless_regolith_and_exosphere(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["crater_diameter_m", "surface_gravity_m_s2", "phase_angle_deg", "single_scatter_albedo"])?;
        let d_m = opt_f64(args, "crater_diameter_m", 1_200.0, 1.0, 2.5e6)?;
        let g = opt_f64(args, "surface_gravity_m_s2", 1.62, 0.001, 50.0)?;
        let phase_deg = opt_f64(args, "phase_angle_deg", 12.0, 0.0, 180.0)?;
        let w_alb = opt_f64(args, "single_scatter_albedo", 0.24, 0.01, 0.99)?;

        // Simple-to-complex transition diameter scales inversely with gravity (~15 km on Moon)
        let d_sc_m = 15_000.0 * (1.62 / g);
        let depth_m = if d_m < d_sc_m { 0.20 * d_m } else { 0.20 * d_sc_m * (d_m / d_sc_m).powf(0.30) };
        let rim_height_m = 0.04 * d_m.min(d_sc_m);
        // Hapke opposition surge B(g) = B0 / (1 + tan(g/2)/h)
        let b_surge = 1.0 / (1.0 + (0.5 * phase_deg.to_radians()).tan() / 0.06);
        let hapke_reflectance = (w_alb / 4.0) * (1.0 + b_surge);

        let report = serde_json::json!({
            "schema": "qualia.cosmos.cratered_regolith_hapke/v1",
            "crater_depth_m": depth_m,
            "rim_height_m": rim_height_m,
            "complex_transition_m": d_sc_m,
            "hapke_reflectance": hapke_reflectance,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("regolith_m64", "https://ns.civics.au/qualiadb/entity/regolith_m64", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/regolith_m64", "regolith_m64_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("regolith_tile".into(), handle);
        out.insert("crater_depth_m".into(), Value::F64(depth_m));
        out.insert("hapke_reflectance".into(), Value::F64(hapke_reflectance));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #659 `hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval`
    pub(crate) fn invoke_step_magnetosphere_bowshock_and_aurora_oval(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["solar_wind_v_km_s", "proton_density_cm3", "imf_bz_nt", "dipole_b0_nt"])?;
        let v_sw = opt_f64(args, "solar_wind_v_km_s", 450.0, 200.0, 3_000.0)?;
        let n_p = opt_f64(args, "proton_density_cm3", 6.0, 0.1, 200.0)?;
        let bz_nt = opt_f64(args, "imf_bz_nt", -5.0, -100.0, 100.0)?;
        let b0_nt = opt_f64(args, "dipole_b0_nt", 31_000.0, 100.0, 1.0e7)?;

        // Chapman-Ferraro magnetopause standoff radius in planetary radii R_p
        let p_dyn_npa = 1.6726e-6 * n_p * v_sw * v_sw;
        let b0_t = b0_nt * 1.0e-9;
        let mu0 = 4.0 * PI * 1.0e-7;
        let r_mp_rp = ((2.0 * b0_t * b0_t) / (mu0 * (p_dyn_npa * 1.0e-9).max(1e-12))).powf(1.0 / 6.0);
        // Equatorward auroral oval latitude expands with southward IMF Bz < 0
        let auroral_lat_deg = (71.0 - 0.55 * (-bz_nt).max(0.0) - 0.25 * p_dyn_npa).clamp(45.0, 82.0);
        let green_557nm_kr = (2.0 + 3.5 * (-bz_nt).max(0.0)).min(250.0);

        let report = serde_json::json!({
            "schema": "qualia.cosmos.magnetosphere_aurora_emf/v1",
            "dynamic_pressure_npa": p_dyn_npa,
            "magnetopause_standoff_rp": r_mp_rp,
            "auroral_oval_lat_deg": auroral_lat_deg,
            "oi_557_7nm_kilorayleigh": green_557nm_kr,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("magnetosphere", "https://ns.civics.au/qualiadb/entity/magnetosphere", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/magnetosphere", "magnetosphere_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("magnetosphere_emf".into(), handle);
        out.insert("magnetopause_standoff_rp".into(), Value::F64(r_mp_rp));
        out.insert("auroral_oval_lat_deg".into(), Value::F64(auroral_lat_deg));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #660 `hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum`
    pub(crate) fn invoke_model_exoplanet_transit_rv_and_transmission_spectrum(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["planet_radius_rearth", "star_radius_rsun", "planet_mass_mearth", "star_mass_msun", "period_days", "atmo_scale_height_km"])?;
        let rp_re = opt_f64(args, "planet_radius_rearth", 2.1, 0.2, 30.0)?;
        let rs_rs = opt_f64(args, "star_radius_rsun", 1.0, 0.08, 50.0)?;
        let mp_me = opt_f64(args, "planet_mass_mearth", 5.5, 0.01, 5_000.0)?;
        let ms_ms = opt_f64(args, "star_mass_msun", 1.0, 0.08, 30.0)?;
        let p_days = opt_f64(args, "period_days", 12.5, 0.2, 50_000.0)?;
        let h_km = opt_f64(args, "atmo_scale_height_km", 25.0, 0.5, 2_000.0)?;

        const RE_KM: f64 = 6_371.0;
        const RS_KM: f64 = 695_700.0;
        let rp_rs = (rp_re * RE_KM) / (rs_rs * RS_KM);
        let transit_depth_ppm = rp_rs * rp_rs * 1.0e6;
        // Atmospheric transmission signal across ~5 scale heights (ppm)
        let transmission_ppm = (2.0 * (rp_re * RE_KM) * (5.0 * h_km)) / (rs_rs * RS_KM).powi(2) * 1.0e6;
        // RV semi-amplitude K (m/s) for edge-on circular orbit
        let rv_k_m_s = 0.0895 * mp_me * ms_ms.powf(-2.0 / 3.0) * (p_days / 365.25).powf(-1.0 / 3.0);

        let report = serde_json::json!({
            "schema": "qualia.cosmos.exoplanet_transit_rv_emf/v1",
            "transit_depth_ppm": transit_depth_ppm,
            "transmission_signal_ppm": transmission_ppm,
            "rv_semi_amplitude_m_s": rv_k_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("exoplanet", "https://ns.civics.au/qualiadb/entity/exoplanet", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/exoplanet", "exoplanet_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("transit_spectrum".into(), handle);
        out.insert("transit_depth_ppm".into(), Value::F64(transit_depth_ppm));
        out.insert("rv_semi_amplitude_m_s".into(), Value::F64(rv_k_m_s));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #661 `hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations`
    pub(crate) fn invoke_project_gaia_hipparcos_starfield_and_constellations(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["parallax_mas", "pm_ra_mas_yr", "pm_dec_mas_yr", "epoch_delta_yr", "apparent_mag_v"])?;
        let plx = opt_f64(args, "parallax_mas", 379.21, 0.01, 1_000.0)?; // Sirius ~ 2.64 pc
        let pm_ra = opt_f64(args, "pm_ra_mas_yr", -546.0, -20_000.0, 20_000.0)?;
        let pm_dec = opt_f64(args, "pm_dec_mas_yr", -1_223.1, -20_000.0, 20_000.0)?;
        let dt_yr = opt_f64(args, "epoch_delta_yr", 1_000.0, -100_000.0, 100_000.0)?;
        let m_v = opt_f64(args, "apparent_mag_v", -1.46, -27.0, 25.0)?;

        let distance_pc = 1_000.0 / plx;
        let abs_mag_v = m_v - 5.0 * (distance_pc.log10() - 1.0);
        let angular_drift_arcsec = ((pm_ra * pm_ra + pm_dec * pm_dec).sqrt() * dt_yr.abs()) / 1_000.0;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.gaia_starfield_10d/v1",
            "distance_pc": distance_pc,
            "absolute_mag_v": abs_mag_v,
            "proper_motion_drift_arcsec": angular_drift_arcsec,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("gaia_sky", "https://ns.civics.au/qualiadb/entity/gaia_sky", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/gaia_sky", "gaia_sky_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("starfield_projection".into(), handle);
        out.insert("distance_pc".into(), Value::F64(distance_pc));
        out.insert("abs_mag_v".into(), Value::F64(abs_mag_v));
        out.insert("angular_drift_arcsec".into(), Value::F64(angular_drift_arcsec));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #662 `hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal`
    pub(crate) fn invoke_solve_orbital_attitude_reaction_wheels_and_thermal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["inertia_kg_m2", "slew_angle_deg", "slew_time_s", "absorptivity_alpha", "emissivity_eps", "solar_flux_w_m2"])?;
        let moi = opt_f64(args, "inertia_kg_m2", 18.0, 0.01, 1.0e7)?;
        let angle_deg = opt_f64(args, "slew_angle_deg", 45.0, 0.1, 360.0)?;
        let t_slew = opt_f64(args, "slew_time_s", 30.0, 0.5, 10_000.0)?;
        let alpha = opt_f64(args, "absorptivity_alpha", 0.35, 0.02, 0.99)?;
        let eps = opt_f64(args, "emissivity_eps", 0.85, 0.02, 0.99)?;
        let s_flux = opt_f64(args, "solar_flux_w_m2", 1_361.0, 1.0, 1.0e5)?;

        // Bang-bang minimum-torque reaction-wheel slew torque tau = 4 * I * theta / T^2
        let theta_rad = angle_deg.to_radians();
        let rw_torque_nm = 4.0 * moi * theta_rad / (t_slew * t_slew);
        let peak_momentum_nms = rw_torque_nm * (0.5 * t_slew);
        // Radiative equilibrium temperature of spherical spacecraft node T = (alpha * S / (4 * eps * sigma))^(1/4)
        let eq_temp_k = (alpha * s_flux / (4.0 * eps * 5.670_374_419e-8)).powf(0.25);

        let report = serde_json::json!({
            "schema": "qualia.cosmos.spacecraft_adcs_thermal/v1",
            "rw_slew_torque_nm": rw_torque_nm,
            "peak_wheel_momentum_nms": peak_momentum_nms,
            "node_equilibrium_temp_k": eq_temp_k,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("adcs_thermal", "https://ns.civics.au/qualiadb/entity/adcs_thermal", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/adcs_thermal", "adcs_thermal_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("adcs_telemetry".into(), handle);
        out.insert("rw_torque_nm".into(), Value::F64(rw_torque_nm));
        out.insert("node_equilibrium_temp_k".into(), Value::F64(eq_temp_k));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #663 `qualia.environment.solve_catchment_richards_vadose_and_groundwater`
    pub(crate) fn invoke_solve_catchment_richards_vadose_and_groundwater(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["k_sat_m_s", "matric_head_m", "alpha_vg_inv_m", "n_vg", "aquifer_grad"])?;
        let k_sat = opt_f64(args, "k_sat_m_s", 1.2e-5, 1.0e-10, 1.0)?;
        let psi = opt_f64(args, "matric_head_m", -0.8, -1_000.0, 0.0)?;
        let alpha = opt_f64(args, "alpha_vg_inv_m", 3.5, 0.05, 50.0)?;
        let n = opt_f64(args, "n_vg", 1.6, 1.05, 5.0)?;
        let grad = opt_f64(args, "aquifer_grad", 0.015, 0.0, 1.0)?;

        // Van Genuchten-Mualem effective saturation Se & unsaturated hydraulic conductivity K(psi)
        let m = 1.0 - 1.0 / n;
        let se = (1.0 + (alpha * psi.abs()).powf(n)).powf(-m);
        let k_unsat = k_sat * se.sqrt() * (1.0 - (1.0 - se.powf(1.0 / m)).powf(m)).powi(2);
        let darcy_flux_m_s = k_sat * grad;

        let report = serde_json::json!({
            "schema": "qualia.environment.richards_vadose_groundwater/v1",
            "effective_saturation_se": se,
            "k_unsat_m_s": k_unsat,
            "darcy_baseflow_flux_m_s": darcy_flux_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("richards_gw", "https://ns.civics.au/qualiadb/entity/richards_gw", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/richards_gw", "richards_gw_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("vadose_solution".into(), handle);
        out.insert("effective_saturation_se".into(), Value::F64(se));
        out.insert("k_unsat_m_s".into(), Value::F64(k_unsat));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #664 `qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke`
    pub(crate) fn invoke_simulate_wildland_urban_ember_spotfire_and_smoke(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["wind_speed_m_s", "fuel_moisture_pct", "slope_deg", "canopy_height_m"])?;
        let u = opt_f64(args, "wind_speed_m_s", 12.0, 0.0, 60.0)?;
        let fm = opt_f64(args, "fuel_moisture_pct", 7.0, 1.0, 40.0)?;
        let slope = opt_f64(args, "slope_deg", 15.0, -45.0, 60.0)?;
        let h_canopy = opt_f64(args, "canopy_height_m", 24.0, 1.0, 100.0)?;

        // Rothermel-inspired headfire spread rate (m/s) + Albini lofted spotfire range (m)
        let moisture_damp = (1.0 - (fm / 30.0).min(0.95)).max(0.05);
        let slope_mult = 2.0_f64.powf(slope.max(0.0) / 10.0);
        let ros_m_s = 0.08 * (1.0 + 0.35 * u) * moisture_damp * slope_mult;
        let spotfire_range_m = 4.5 * u * h_canopy.sqrt() * moisture_damp;

        let report = serde_json::json!({
            "schema": "qualia.environment.wui_ember_spotfire/v1",
            "headfire_ros_m_s": ros_m_s,
            "max_ember_spotfire_m": spotfire_range_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("wui_fire", "https://ns.civics.au/qualiadb/entity/wui_fire", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/wui_fire", "wui_fire_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("fire_smoke_state".into(), handle);
        out.insert("headfire_ros_m_s".into(), Value::F64(ros_m_s));
        out.insert("spotfire_range_m".into(), Value::F64(spotfire_range_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #665 `qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment`
    pub(crate) fn invoke_solve_coastal_swan_waves_rip_currents_and_sediment(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["offshore_hs_m", "wave_period_s", "water_depth_m", "incidence_deg"])?;
        let hs = opt_f64(args, "offshore_hs_m", 2.4, 0.05, 30.0)?;
        let tp = opt_f64(args, "wave_period_s", 11.0, 1.0, 30.0)?;
        let depth = opt_f64(args, "water_depth_m", 3.5, 0.2, 500.0)?;
        let theta_deg = opt_f64(args, "incidence_deg", 18.0, 0.0, 85.0)?;

        // Depth-limited breaking wave height H_b = 0.78 * d; CERC longshore sediment transport proxy
        let h_local = hs.min(0.78 * depth);
        let breaking = hs > 0.78 * depth;
        let c_shallow = (9.80665 * depth).sqrt();
        let c_deep = 9.80665 * tp / (2.0 * PI);
        let sin_local = (theta_deg.to_radians().sin() * (c_shallow / c_deep).min(1.0)).clamp(-1.0, 1.0);
        let refracted_deg = sin_local.asin().to_degrees();
        let rip_vel_m_s = 0.35 * (9.80665 * h_local).sqrt() * 0.4;

        let report = serde_json::json!({
            "schema": "qualia.environment.coastal_swan_sediment/v1",
            "local_wave_height_m": h_local,
            "wave_breaking": breaking,
            "refracted_angle_deg": refracted_deg,
            "rip_current_m_s": rip_vel_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("coastal_swan", "https://ns.civics.au/qualiadb/entity/coastal_swan", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/coastal_swan", "coastal_swan_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("coastal_state".into(), handle);
        out.insert("local_wave_height_m".into(), Value::F64(h_local));
        out.insert("refracted_angle_deg".into(), Value::F64(refracted_deg));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #666 `qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort`
    pub(crate) fn invoke_evaluate_urban_canyon_mrt_and_utci_comfort(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["air_temp_c", "solar_w_m2", "canopy_shade_frac", "wind_speed_m_s", "rel_humidity_pct"])?;
        let ta = opt_f64(args, "air_temp_c", 31.0, -50.0, 60.0)?;
        let solar = opt_f64(args, "solar_w_m2", 780.0, 0.0, 1_300.0)?;
        let shade = opt_f64(args, "canopy_shade_frac", 0.65, 0.0, 1.0)?;
        let va = opt_f64(args, "wind_speed_m_s", 1.8, 0.1, 30.0)?;
        let rh = opt_f64(args, "rel_humidity_pct", 45.0, 5.0, 100.0)?;

        // Mean Radiant Temperature reduced by urban tree-canopy shade + UTCI thermal comfort proxy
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

        let report = serde_json::json!({
            "schema": "qualia.environment.urban_mrt_utci/v1",
            "mean_radiant_temp_c": mrt_c,
            "utci_c": utci_c,
            "heat_stress_class": heat_stress_class,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("urban_utci", "https://ns.civics.au/qualiadb/entity/urban_utci", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://ns.civics.au/qualiadb/entity/urban_utci", "urban_utci_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("utci_map".into(), handle);
        out.insert("mrt_c".into(), Value::F64(mrt_c));
        out.insert("utci_c".into(), Value::F64(utci_c));
        out.insert("heat_stress_class".into(), Value::String(heat_stress_class.into()));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
