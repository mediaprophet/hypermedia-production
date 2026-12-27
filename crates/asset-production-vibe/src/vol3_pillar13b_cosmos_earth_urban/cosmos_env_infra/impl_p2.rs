// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
#![allow(unused_imports, dead_code)]

//! Cosmos Morphisms (`#657–#662`):
//! Velocity-Verlet symplectic 2-body + secular J2 ephemeris (`qualia-core-db`),
//! multi-crater airless regolith & Hapke opposition surge (`terrain-erosion-solvers`),
//! Chapman-Ferraro magnetosphere bowshock & auroral oval shell, exoplanet transit/RV
//! light-curve & atmospheric transmission, Gaia astrometric proper-motion starfield,
//! and reaction-wheel ADCS slew + radiative thermal spacecraft equilibrium.

use crate::{Args, AssetHost};
use qualia_core_db::domains::geospatial::geodesy::ephemeris_orbit::{
    propagate_orbit_j2, KeplerElements,
};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use terrain_erosion_solvers::{apply_crater, generate_craterfield, Crater, CraterfieldConfig};
use vibe::Value;

use super::super::mesh_builders::{
    box_mesh, merge_meshes, solid_grid_mesh, swept_tube_mesh, uv_sphere_mesh,
};
use super::super::{check_fields, commit_verified_10d, opt_f64, opt_i64, sha256_hex};

impl AssetHost<'_> {

    /// #660 `hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum`
    pub(crate) fn invoke_model_exoplanet_transit_rv_and_transmission_spectrum(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "planet_radius_rearth",
                "star_radius_rsun",
                "planet_mass_mearth",
                "star_mass_msun",
                "period_days",
                "atmo_scale_height_km",
            ],
        )?;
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
        let transmission_ppm =
            (2.0 * (rp_re * RE_KM) * (5.0 * h_km)) / (rs_rs * RS_KM).powi(2) * 1.0e6;
        let rv_k_m_s = 0.0895 * mp_me * ms_ms.powf(-2.0 / 3.0) * (p_days / 365.25).powf(-1.0 / 3.0);

        // Build 3D transit light-curve + host-star/planet geometry
        let mut spine = Vec::with_capacity(25);
        for k in 0..=24 {
            let phase = (k as f64 / 24.0) - 0.5;
            let dip = if phase.abs() < 0.14 {
                let u = phase / 0.14;
                -(1.0 - u * u).max(0.0).sqrt() * (transit_depth_ppm * 0.002).clamp(0.4, 8.0)
            } else {
                0.0
            };
            spine.push([phase * 40.0, dip, 0.0]);
        }
        let exo_mesh = merge_meshes(&[
            swept_tube_mesh(&spine, &vec![0.4; spine.len()], 6)?,
            uv_sphere_mesh((rp_re * 0.6).clamp(0.6, 5.0), 12, 8),
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.exoplanet_transit_rv_emf/v2",
            "transit_depth_ppm": transit_depth_ppm,
            "transmission_signal_ppm": transmission_ppm,
            "rv_semi_amplitude_m_s": rv_k_m_s,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "exoplanet",
            "https://ns.civics.au/qualiadb/entity/exoplanet",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            exo_mesh,
            "https://ns.civics.au/qualiadb/entity/exoplanet",
            "exoplanet_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("transit_spectrum".into(), handle);
        out.insert("transit_depth_ppm".into(), Value::F64(transit_depth_ppm));
        out.insert("rv_semi_amplitude_m_s".into(), Value::F64(rv_k_m_s));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #661 `hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations`
    pub(crate) fn invoke_project_gaia_hipparcos_starfield_and_constellations(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "parallax_mas",
                "pm_ra_mas_yr",
                "pm_dec_mas_yr",
                "epoch_delta_yr",
                "apparent_mag_v",
            ],
        )?;
        let plx = opt_f64(args, "parallax_mas", 379.21, 0.01, 1_000.0)?;
        let pm_ra = opt_f64(args, "pm_ra_mas_yr", -546.0, -20_000.0, 20_000.0)?;
        let pm_dec = opt_f64(args, "pm_dec_mas_yr", -1_223.1, -20_000.0, 20_000.0)?;
        let dt_yr = opt_f64(args, "epoch_delta_yr", 1_000.0, -100_000.0, 100_000.0)?;
        let m_v = opt_f64(args, "apparent_mag_v", -1.46, -27.0, 25.0)?;

        let distance_pc = 1_000.0 / plx;
        let abs_mag_v = m_v - 5.0 * (distance_pc.log10() - 1.0);
        let angular_drift_arcsec =
            ((pm_ra * pm_ra + pm_dec * pm_dec).sqrt() * dt_yr.abs()) / 1_000.0;

        // Build proper-motion constellation drift vector + celestial marker sphere
        let drift_len = (angular_drift_arcsec * 0.015).clamp(2.0, 40.0);
        let pm_norm = (pm_ra * pm_ra + pm_dec * pm_dec).sqrt().max(1.0);
        let dx = drift_len * pm_ra / pm_norm;
        let dz = drift_len * pm_dec / pm_norm;
        let star_mesh = merge_meshes(&[
            uv_sphere_mesh((2.2 - abs_mag_v * 0.15).clamp(0.6, 4.0), 12, 8),
            swept_tube_mesh(&[[0.0, 0.0, 0.0], [dx, 0.0, dz]], &[0.25, 0.12], 6)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.gaia_starfield_10d/v2",
            "distance_pc": distance_pc,
            "absolute_mag_v": abs_mag_v,
            "proper_motion_drift_arcsec": angular_drift_arcsec,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "gaia_sky",
            "https://ns.civics.au/qualiadb/entity/gaia_sky",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            star_mesh,
            "https://ns.civics.au/qualiadb/entity/gaia_sky",
            "gaia_sky_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("starfield_projection".into(), handle);
        out.insert("distance_pc".into(), Value::F64(distance_pc));
        out.insert("abs_mag_v".into(), Value::F64(abs_mag_v));
        out.insert(
            "angular_drift_arcsec".into(),
            Value::F64(angular_drift_arcsec),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #662 `hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal`
    pub(crate) fn invoke_solve_orbital_attitude_reaction_wheels_and_thermal(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "inertia_kg_m2",
                "slew_angle_deg",
                "slew_time_s",
                "absorptivity_alpha",
                "emissivity_eps",
                "solar_flux_w_m2",
            ],
        )?;
        let moi = opt_f64(args, "inertia_kg_m2", 18.0, 0.01, 1.0e7)?;
        let angle_deg = opt_f64(args, "slew_angle_deg", 45.0, 0.1, 360.0)?;
        let t_slew = opt_f64(args, "slew_time_s", 30.0, 0.5, 10_000.0)?;
        let alpha = opt_f64(args, "absorptivity_alpha", 0.35, 0.02, 0.99)?;
        let eps = opt_f64(args, "emissivity_eps", 0.85, 0.02, 0.99)?;
        let s_flux = opt_f64(args, "solar_flux_w_m2", 1_361.0, 1.0, 1.0e5)?;

        let theta_rad = angle_deg.to_radians();
        let rw_torque_nm = 4.0 * moi * theta_rad / (t_slew * t_slew);
        let peak_momentum_nms = rw_torque_nm * (0.5 * t_slew);
        let eq_temp_k = (alpha * s_flux / (4.0 * eps * 5.670_374_419e-8)).powf(0.25);

        // Build spacecraft bus + twin solar array panels + slew arc indicator
        let bus_half = (0.45 * moi.cbrt()).clamp(0.6, 5.0);
        let wing_span = bus_half * 3.8;
        let mut arc = Vec::with_capacity(13);
        for k in 0..=12 {
            let a = theta_rad * (k as f64 / 12.0);
            arc.push([
                (bus_half * 2.2) * a.cos(),
                bus_half * 1.4,
                (bus_half * 2.2) * a.sin(),
            ]);
        }
        let sat_mesh = merge_meshes(&[
            box_mesh(-bus_half, -bus_half, -bus_half, bus_half, bus_half, bus_half),
            box_mesh(-wing_span, -0.08, -bus_half * 0.7, -bus_half, 0.08, bus_half * 0.7),
            box_mesh(bus_half, -0.08, -bus_half * 0.7, wing_span, 0.08, bus_half * 0.7),
            swept_tube_mesh(&arc, &vec![0.12; arc.len()], 6)?,
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.spacecraft_adcs_thermal/v2",
            "rw_slew_torque_nm": rw_torque_nm,
            "peak_wheel_momentum_nms": peak_momentum_nms,
            "node_equilibrium_temp_k": eq_temp_k,
            "slew_arc_samples": arc.len(),
            "tau_rad_s": TAU / t_slew.max(1.0),
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "adcs_thermal",
            "https://ns.civics.au/qualiadb/entity/adcs_thermal",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            sat_mesh,
            "https://ns.civics.au/qualiadb/entity/adcs_thermal",
            "adcs_thermal_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("adcs_telemetry".into(), handle);
        out.insert("rw_torque_nm".into(), Value::F64(rw_torque_nm));
        out.insert("node_equilibrium_temp_k".into(), Value::F64(eq_temp_k));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
