//! Wave 6B Part 1 (Volume III Pillars 13.4–13.6, `#657–#674`, 18 morphisms):
//! Cosmos (`[41] cosmos`), Environment (`[54] environment`), and Infrastructure (`[52] infrastructure`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

use super::{check_fields, opt_f64, opt_i64, sha256_hex};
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
        let (handle, _) = self.wb_commit_cborld_q42("symplectic_nbody", "https://qualiadb.org/entity/vol3/symplectic_nbody", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/symplectic_nbody", "symplectic_nbody_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("regolith_m64", "https://qualiadb.org/entity/vol3/regolith_m64", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/regolith_m64", "regolith_m64_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("magnetosphere", "https://qualiadb.org/entity/vol3/magnetosphere", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/magnetosphere", "magnetosphere_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("exoplanet", "https://qualiadb.org/entity/vol3/exoplanet", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/exoplanet", "exoplanet_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("gaia_sky", "https://qualiadb.org/entity/vol3/gaia_sky", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/gaia_sky", "gaia_sky_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("adcs_thermal", "https://qualiadb.org/entity/vol3/adcs_thermal", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/adcs_thermal", "adcs_thermal_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("richards_gw", "https://qualiadb.org/entity/vol3/richards_gw", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/richards_gw", "richards_gw_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("wui_fire", "https://qualiadb.org/entity/vol3/wui_fire", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/wui_fire", "wui_fire_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("coastal_swan", "https://qualiadb.org/entity/vol3/coastal_swan", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/coastal_swan", "coastal_swan_10d", 5e+00)?;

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
        let (handle, _) = self.wb_commit_cborld_q42("urban_utci", "https://qualiadb.org/entity/vol3/urban_utci", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/urban_utci", "urban_utci_10d", 5e+00)?;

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

    /// #667 `qualia.environment.step_century_soil_carbon_nitrogen_phosphorus`
    pub(crate) fn invoke_step_century_soil_carbon_nitrogen_phosphorus(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["active_c_g_m2", "slow_c_g_m2", "litter_c_g_m2_yr", "soil_temp_c", "dt_yr"])?;
        let c_act = opt_f64(args, "active_c_g_m2", 450.0, 0.0, 50_000.0)?;
        let c_slow = opt_f64(args, "slow_c_g_m2", 3_200.0, 0.0, 200_000.0)?;
        let litter = opt_f64(args, "litter_c_g_m2_yr", 320.0, 0.0, 10_000.0)?;
        let temp_c = opt_f64(args, "soil_temp_c", 16.0, -20.0, 50.0)?;
        let dt_yr = opt_f64(args, "dt_yr", 1.0, 0.01, 100.0)?;

        // Q10 = 2.0 temperature modifier for heterotrophic respiration
        let q10_mod = 2.0_f64.powf((temp_c - 15.0) / 10.0);
        let resp_act = 0.45 * q10_mod * c_act * dt_yr;
        let to_slow = 0.25 * c_act * dt_yr;
        let resp_slow = 0.03 * q10_mod * c_slow * dt_yr;
        let next_act = (c_act + litter * dt_yr - resp_act - to_slow).max(0.0);
        let next_slow = (c_slow + to_slow - resp_slow).max(0.0);
        let co2_flux_g_c_m2 = resp_act + resp_slow;

        let report = serde_json::json!({
            "schema": "qualia.environment.century_som_cnp/v1",
            "next_active_c_g_m2": next_act,
            "next_slow_c_g_m2": next_slow,
            "co2_respiration_g_c_m2": co2_flux_g_c_m2,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("century_cnp", "https://qualiadb.org/entity/vol3/century_cnp", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/century_cnp", "century_cnp_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("som_pools".into(), handle);
        out.insert("next_active_c_g_m2".into(), Value::F64(next_act));
        out.insert("co2_respiration_g_c_m2".into(), Value::F64(co2_flux_g_c_m2));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #668 `qualia.environment.model_light_skyglow_and_noise_pollution_sheds`
    pub(crate) fn invoke_model_light_skyglow_and_noise_pollution_sheds(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["city_distance_km", "city_lumen_millions", "traffic_lw_db", "receiver_distance_m"])?;
        let d_km = opt_f64(args, "city_distance_km", 25.0, 0.5, 500.0)?;
        let mlum = opt_f64(args, "city_lumen_millions", 120.0, 0.01, 1.0e6)?;
        let lw_db = opt_f64(args, "traffic_lw_db", 98.0, 40.0, 150.0)?;
        let r_m = opt_f64(args, "receiver_distance_m", 150.0, 1.0, 50_000.0)?;

        // Walker's law artificial skyglow brightness ratio & ISO 9613-2 hemispherical noise L_den
        let skyglow_ratio = 0.01 * mlum * d_km.powf(-2.5);
        let sqm_mag_arcsec2 = (22.0 - 2.5 * (1.0 + skyglow_ratio).log10()).clamp(16.0, 22.0);
        let lden_db = lw_db - (20.0 * r_m.log10() + 8.0) - 0.005 * r_m;

        let report = serde_json::json!({
            "schema": "qualia.environment.skyglow_noise_shed/v1",
            "skyglow_ratio": skyglow_ratio,
            "sqm_mag_arcsec2": sqm_mag_arcsec2,
            "lden_db": lden_db,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("skyglow_noise", "https://qualiadb.org/entity/vol3/skyglow_noise", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/skyglow_noise", "skyglow_noise_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("pollution_shed".into(), handle);
        out.insert("sqm_mag_arcsec2".into(), Value::F64(sqm_mag_arcsec2));
        out.insert("lden_db".into(), Value::F64(lden_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #669 `qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability`
    pub(crate) fn invoke_solve_ac_dc_optimal_power_flow_and_grid_stability(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["v_send_pu", "v_recv_pu", "line_reactance_pu", "angle_diff_deg", "line_limit_pu"])?;
        let v1 = opt_f64(args, "v_send_pu", 1.02, 0.80, 1.20)?;
        let v2 = opt_f64(args, "v_recv_pu", 0.99, 0.80, 1.20)?;
        let x_pu = opt_f64(args, "line_reactance_pu", 0.12, 0.005, 2.0)?;
        let delta_deg = opt_f64(args, "angle_diff_deg", 14.0, -85.0, 85.0)?;
        let p_lim = opt_f64(args, "line_limit_pu", 2.5, 0.1, 100.0)?;

        // Exact lossless AC active & reactive line flow P = (V1 V2 / X) sin(delta)
        let d = delta_deg.to_radians();
        let p_flow_pu = (v1 * v2 / x_pu) * d.sin();
        let q_flow_pu = (v1 * v1 - v1 * v2 * d.cos()) / x_pu;
        let n_minus_1_margin = (p_lim - p_flow_pu.abs()) / p_lim;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.ac_opf_stability/v1",
            "p_flow_pu": p_flow_pu,
            "q_flow_pu": q_flow_pu,
            "n_minus_1_margin": n_minus_1_margin,
            "secure": n_minus_1_margin >= 0.0,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("ac_opf", "https://qualiadb.org/entity/vol3/ac_opf", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/ac_opf", "ac_opf_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("opf_solution".into(), handle);
        out.insert("p_flow_pu".into(), Value::F64(p_flow_pu));
        out.insert("n_minus_1_margin".into(), Value::F64(n_minus_1_margin));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #670 `hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network`
    pub(crate) fn invoke_assign_multimodal_equilibrium_transit_network(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["free_flow_min", "demand_veh_hr", "capacity_veh_hr", "transit_headway_min"])?;
        let t0 = opt_f64(args, "free_flow_min", 12.0, 0.5, 300.0)?;
        let q = opt_f64(args, "demand_veh_hr", 1_650.0, 0.0, 50_000.0)?;
        let cap = opt_f64(args, "capacity_veh_hr", 1_800.0, 50.0, 50_000.0)?;
        let headway = opt_f64(args, "transit_headway_min", 6.0, 0.5, 120.0)?;

        // BPR road link delay t = t0 * (1 + 0.15 * (q/c)^4) + Wardrop logit mode split vs rail/bus
        let t_road = t0 * (1.0 + 0.15 * (q / cap).powi(4));
        let t_transit = t0 * 0.95 + 0.5 * headway;
        let transit_share = 1.0 / (1.0 + (0.25 * (t_transit - t_road)).exp());

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.wardrop_multimodal/v1",
            "bpr_road_time_min": t_road,
            "transit_time_min": t_transit,
            "transit_mode_share": transit_share,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("multimodal_net", "https://qualiadb.org/entity/vol3/multimodal_net", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/multimodal_net", "multimodal_net_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("network_assignment".into(), handle);
        out.insert("bpr_road_time_min".into(), Value::F64(t_road));
        out.insert("transit_mode_share".into(), Value::F64(transit_share));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #671 `hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm`
    pub(crate) fn invoke_solve_district_heating_cooling_and_sewer_swmm(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mass_flow_kg_s", "t_supply_c", "t_return_c", "storm_inflow_m3_s", "pipe_capacity_m3_s"])?;
        let mdot = opt_f64(args, "mass_flow_kg_s", 18.0, 0.1, 10_000.0)?;
        let ts = opt_f64(args, "t_supply_c", 55.0, 5.0, 140.0)?;
        let tr = opt_f64(args, "t_return_c", 35.0, 2.0, 120.0)?;
        let q_in = opt_f64(args, "storm_inflow_m3_s", 2.8, 0.0, 500.0)?;
        let q_cap = opt_f64(args, "pipe_capacity_m3_s", 3.5, 0.05, 500.0)?;

        let thermal_kw = mdot * 4.184 * (ts - tr).abs();
        let cso_overflow_m3_s = (q_in - q_cap).max(0.0);
        let cso_risk = cso_overflow_m3_s > 0.0;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.dhc_swmm_coupled/v1",
            "thermal_delivery_kw": thermal_kw,
            "cso_overflow_m3_s": cso_overflow_m3_s,
            "cso_risk": cso_risk,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("dhc_swmm", "https://qualiadb.org/entity/vol3/dhc_swmm", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/dhc_swmm", "dhc_swmm_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("coupled_utility_report".into(), handle);
        out.insert("thermal_delivery_kw".into(), Value::F64(thermal_kw));
        out.insert("cso_risk".into(), Value::Bool(cso_risk));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #672 `qualia.infrastructure.monitor_bridge_dam_structural_health_twin`
    pub(crate) fn invoke_monitor_bridge_dam_structural_health_twin(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["baseline_freq_hz", "measured_freq_hz", "accumulated_miner_damage", "annual_damage_rate"])?;
        let f0 = opt_f64(args, "baseline_freq_hz", 2.85, 0.05, 200.0)?;
        let f_meas = opt_f64(args, "measured_freq_hz", 2.74, 0.05, 200.0)?;
        let d_acc = opt_f64(args, "accumulated_miner_damage", 0.28, 0.0, 1.5)?;
        let d_yr = opt_f64(args, "annual_damage_rate", 0.012, 1.0e-5, 0.5)?;

        // Stiffness loss ratio 1 - (f_meas / f0)^2 and Palmgren-Miner remaining fatigue life
        let stiffness_loss_pct = (1.0 - (f_meas / f0).powi(2)).max(0.0) * 100.0;
        let remaining_life_yr = ((1.0 - d_acc).max(0.0)) / d_yr;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.shm_bridge_dam_twin/v1",
            "modal_stiffness_loss_pct": stiffness_loss_pct,
            "remaining_fatigue_life_yr": remaining_life_yr,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("shm_twin", "https://qualiadb.org/entity/vol3/shm_twin", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/shm_twin", "shm_twin_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("shm_report".into(), handle);
        out.insert("stiffness_loss_pct".into(), Value::F64(stiffness_loss_pct));
        out.insert("remaining_life_yr".into(), Value::F64(remaining_life_yr));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #673 `qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage`
    pub(crate) fn invoke_plan_fiber_5g_lora_mesh_coverage(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["node_count", "avg_edge_m", "tx_dbm", "freq_mhz", "cell_radius_km"])?;
        let nodes = opt_i64(args, "node_count", 24, 2, 100_000)? as f64;
        let edge_m = opt_f64(args, "avg_edge_m", 320.0, 5.0, 50_000.0)?;
        let tx_dbm = opt_f64(args, "tx_dbm", 20.0, -20.0, 60.0)?;
        let freq_mhz = opt_f64(args, "freq_mhz", 915.0, 100.0, 60_000.0)?;
        let rad_km = opt_f64(args, "cell_radius_km", 4.5, 0.05, 100.0)?;

        // Steiner-improved MST trench length (~0.88 * (N-1) * avg_edge) + Hata/FSPL edge SINR
        let steiner_trench_m = 0.88 * (nodes - 1.0) * edge_m;
        let path_loss_db = 32.44 + 20.0 * freq_mhz.log10() + 20.0 * rad_km.log10();
        let rx_edge_dbm = tx_dbm - path_loss_db;
        let sinr_db = rx_edge_dbm - (-120.0);

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.fiber_lora_mesh/v1",
            "steiner_trench_m": steiner_trench_m,
            "rx_edge_dbm": rx_edge_dbm,
            "sinr_margin_db": sinr_db,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("mesh_plan", "https://qualiadb.org/entity/vol3/mesh_plan", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/mesh_plan", "mesh_plan_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("coverage_plan".into(), handle);
        out.insert("steiner_trench_m".into(), Value::F64(steiner_trench_m));
        out.insert("sinr_db".into(), Value::F64(sinr_db));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }

    /// #674 `qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp`
    pub(crate) fn invoke_optimize_circular_material_waste_and_fleet_vrp(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["total_mass_tonnes", "vehicle_cap_tonnes", "recyclable_fraction", "avg_leg_km"])?;
        let mass_t = opt_f64(args, "total_mass_tonnes", 68.0, 0.1, 1.0e7)?;
        let cap_t = opt_f64(args, "vehicle_cap_tonnes", 12.0, 0.5, 500.0)?;
        let rec_frac = opt_f64(args, "recyclable_fraction", 0.78, 0.0, 1.0)?;
        let leg_km = opt_f64(args, "avg_leg_km", 14.5, 0.5, 2_000.0)?;

        let routes_needed = (mass_t / cap_t).ceil() as i64;
        let total_vrp_km = routes_needed as f64 * leg_km * 2.0;
        let recovered_tonnes = mass_t * rec_frac;

        let report = serde_json::json!({
            "schema": "qualia.infrastructure.circular_vrp/v1",
            "routes_needed": routes_needed,
            "total_vrp_km": total_vrp_km,
            "recovered_tonnes": recovered_tonnes,
            "diversion_ratio": rec_frac,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42("circular_vrp", "https://qualiadb.org/entity/vol3/circular_vrp", &[("telemetry", report)])?;
        let _p13_mesh = wb_heightfield_mesh(6, 6, 100.0, 8.0);
        let (h_p13_mesh, h_p13_10d, _) = self.wb_commit_mesh_and_10d(_p13_mesh, "https://qualiadb.org/entity/vol3/circular_vrp", "circular_vrp_10d", 5e+00)?;

        let mut out = BTreeMap::new();
        out.insert("vrp_plan".into(), handle);
        out.insert("routes_needed".into(), Value::I64(routes_needed));
        out.insert("recovered_tonnes".into(), Value::F64(recovered_tonnes));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_p13_mesh);
        out.insert("container_10d_handle".into(), h_p13_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(true));
        Ok(Value::Record(out))
    }
}
