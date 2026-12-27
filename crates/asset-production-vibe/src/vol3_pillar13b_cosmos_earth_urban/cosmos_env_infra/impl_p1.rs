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

    /// #657 `hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris`
    pub(crate) fn invoke_integrate_symplectic_nbody_and_spice_ephemeris(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &["semi_major_au", "eccentricity", "transfer_target_au", "steps"],
        )?;
        let a1_au = opt_f64(args, "semi_major_au", 1.0, 0.1, 100.0)?;
        let ecc = opt_f64(args, "eccentricity", 0.0167, 0.0, 0.95)?;
        let a2_au = opt_f64(args, "transfer_target_au", 1.524, 0.1, 100.0)?;
        let steps = opt_i64(args, "steps", 360, 16, 4_000)? as usize;

        let gm = 4.0 * PI * PI;
        let mut x = a1_au * (1.0 - ecc);
        let mut y = 0.0_f64;
        let mut vx = 0.0_f64;
        let mut vy = (gm * (1.0 + ecc) / (a1_au * (1.0 - ecc))).sqrt();
        let e0 = 0.5 * (vx * vx + vy * vy) - gm / (x * x + y * y).sqrt();
        let period_yr = a1_au.powf(1.5);
        let dt = period_yr / steps as f64;
        let mut max_de = 0.0_f64;
        let stride = (steps / 32).max(1);
        let mut orbit_spine = Vec::with_capacity(34);
        let vis_scale = 20.0 / a1_au.max(a2_au).max(0.5);
        for s in 0..steps {
            if s % stride == 0 {
                orbit_spine.push([x * vis_scale, 0.0, y * vis_scale]);
            }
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
        orbit_spine.push(orbit_spine[0]);

        // Also validate secular Earth J2 reference orbit state via QualiaDB ephemeris propagator
        let j2_state = propagate_orbit_j2(
            &KeplerElements {
                semi_major_axis_m: 6_778_137.0,
                eccentricity: ecc.min(0.25),
                inclination_deg: 51.64,
                raan_deg: 0.0,
                arg_perigee_deg: 0.0,
                mean_anomaly_epoch_deg: 0.0,
                epoch_unix_s: 1_766_827_200.0,
            },
            1_766_827_200.0 + 300.0,
        );

        const GM_SUN_SI: f64 = 1.327_124_400_18e20;
        const AU_M: f64 = 1.495_978_707e11;
        let r1 = a1_au * AU_M;
        let r2 = a2_au * AU_M;
        let dv1 = (GM_SUN_SI / r1).sqrt() * ((2.0 * r2 / (r1 + r2)).sqrt() - 1.0).abs();
        let dv2 = (GM_SUN_SI / r2).sqrt() * (1.0 - (2.0 * r1 / (r1 + r2)).sqrt()).abs();
        let hohmann_dv_m_s = dv1 + dv2;
        let rel_drift = max_de / e0.abs().max(1e-9);

        let radii = vec![0.45; orbit_spine.len()];
        let orbit_mesh = merge_meshes(&[
            swept_tube_mesh(&orbit_spine, &radii, 6)?,
            uv_sphere_mesh(1.8, 12, 8),
        ])?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.symplectic_nbody_porkchop/v2",
            "period_yr": period_yr,
            "max_energy_drift_rel": rel_drift,
            "hohmann_delta_v_m_s": hohmann_dv_m_s,
            "earth_j2_altitude_m": j2_state.altitude_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "symplectic_nbody",
            "https://ns.civics.au/qualiadb/entity/symplectic_nbody",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            orbit_mesh,
            "https://ns.civics.au/qualiadb/entity/symplectic_nbody",
            "symplectic_nbody_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("trajectory_bundle".into(), handle);
        out.insert("hohmann_delta_v_m_s".into(), Value::F64(hohmann_dv_m_s));
        out.insert("max_energy_drift_rel".into(), Value::F64(rel_drift));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #658 `hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere`
    pub(crate) fn invoke_synthesize_cratered_airless_regolith_and_exosphere(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "crater_diameter_m",
                "surface_gravity_m_s2",
                "phase_angle_deg",
                "single_scatter_albedo",
            ],
        )?;
        let d_m = opt_f64(args, "crater_diameter_m", 1_200.0, 1.0, 2.5e6)?;
        let g = opt_f64(args, "surface_gravity_m_s2", 1.62, 0.001, 50.0)?;
        let phase_deg = opt_f64(args, "phase_angle_deg", 12.0, 0.0, 180.0)?;
        let w_alb = opt_f64(args, "single_scatter_albedo", 0.24, 0.01, 0.99)?;

        let d_sc_m = 15_000.0 * (1.62 / g);
        let depth_m = if d_m < d_sc_m {
            0.20 * d_m
        } else {
            0.20 * d_sc_m * (d_m / d_sc_m).powf(0.30)
        };
        let rim_height_m = 0.04 * d_m.min(d_sc_m);
        let b_surge = 1.0 / (1.0 + (0.5 * phase_deg.to_radians()).tan() / 0.06);
        let hapke_reflectance = (w_alb / 4.0) * (1.0 + b_surge);

        // Synthesize genuine cratered regolith tile using `terrain-erosion-solvers`
        let n = 24usize;
        let mut h_f32 = vec![0.6_f32; n * n];
        apply_crater(
            &mut h_f32,
            n,
            n,
            &Crater {
                x: 0.5 * (n - 1) as f32,
                y: 0.5 * (n - 1) as f32,
                radius: 7.5,
                depth: ((depth_m / d_m.max(1.0)) * 2.2).clamp(0.15, 0.55) as f32,
            },
            0.35,
            0.22,
        );
        generate_craterfield(
            &mut h_f32,
            n,
            n,
            &CraterfieldConfig {
                seed: (d_m.round() as u32).wrapping_add(13),
                count: 6,
                min_radius: 1.5,
                max_radius: 3.8,
                rim_height_factor: 0.30,
                floor_smoothness: 0.2,
            },
        );
        let vis_scale = (d_m * 0.04).clamp(12.0, 200.0);
        let elev_f64: Vec<f64> = h_f32.iter().map(|&z| z as f64 * vis_scale * 0.25).collect();
        let regolith_mesh = solid_grid_mesh(&elev_f64, n, n, vis_scale / n as f64, vis_scale / n as f64, 4.0)?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.cratered_regolith_hapke/v2",
            "crater_depth_m": depth_m,
            "rim_height_m": rim_height_m,
            "complex_transition_m": d_sc_m,
            "hapke_reflectance": hapke_reflectance,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "regolith_m64",
            "https://ns.civics.au/qualiadb/entity/regolith_m64",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            regolith_mesh,
            "https://ns.civics.au/qualiadb/entity/regolith_m64",
            "regolith_m64_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("regolith_tile".into(), handle);
        out.insert("crater_depth_m".into(), Value::F64(depth_m));
        out.insert("hapke_reflectance".into(), Value::F64(hapke_reflectance));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }


    /// #659 `hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval`
    pub(crate) fn invoke_step_magnetosphere_bowshock_and_aurora_oval(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "solar_wind_v_km_s",
                "proton_density_cm3",
                "imf_bz_nt",
                "dipole_b0_nt",
            ],
        )?;
        let v_sw = opt_f64(args, "solar_wind_v_km_s", 450.0, 200.0, 3_000.0)?;
        let n_p = opt_f64(args, "proton_density_cm3", 6.0, 0.1, 200.0)?;
        let bz_nt = opt_f64(args, "imf_bz_nt", -5.0, -100.0, 100.0)?;
        let b0_nt = opt_f64(args, "dipole_b0_nt", 31_000.0, 100.0, 1.0e7)?;

        let p_dyn_npa = 1.6726e-6 * n_p * v_sw * v_sw;
        let b0_t = b0_nt * 1.0e-9;
        let mu0 = 4.0 * PI * 1.0e-7;
        let r_mp_rp = ((2.0 * b0_t * b0_t) / (mu0 * (p_dyn_npa * 1.0e-9).max(1e-12))).powf(1.0 / 6.0);
        let auroral_lat_deg = (71.0 - 0.55 * (-bz_nt).max(0.0) - 0.25 * p_dyn_npa).clamp(45.0, 82.0);
        let green_557nm_kr = (2.0 + 3.5 * (-bz_nt).max(0.0)).min(250.0);

        // Build planet dipole sphere + Shue magnetopause parabolic bowshock ribs
        let r0 = r_mp_rp.clamp(2.5, 25.0);
        let mut parts = vec![uv_sphere_mesh(1.0, 14, 10)];
        for az in 0..4 {
            let phi = az as f64 * (PI * 0.5);
            let mut rib = Vec::with_capacity(13);
            for k in 0..=12 {
                let th = (k as f64 / 12.0) * (0.82 * PI);
                let r_shue = r0 * (2.0 / (1.0 + th.cos())).powf(0.55);
                let x = r_shue * th.cos();
                let rho = r_shue * th.sin();
                rib.push([x, rho * phi.cos(), rho * phi.sin()]);
            }
            parts.push(swept_tube_mesh(&rib, &vec![0.18; rib.len()], 6)?);
        }
        let mag_mesh = merge_meshes(&parts)?;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.magnetosphere_aurora_emf/v2",
            "dynamic_pressure_npa": p_dyn_npa,
            "magnetopause_standoff_rp": r_mp_rp,
            "auroral_oval_lat_deg": auroral_lat_deg,
            "oi_557_7nm_kilorayleigh": green_557nm_kr,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let (handle, _) = self.wb_commit_cborld_q42(
            "magnetosphere",
            "https://ns.civics.au/qualiadb/entity/magnetosphere",
            &[("telemetry", report)],
        )?;
        let (h_mesh, h_10d, _, holo_ok) = commit_verified_10d(
            self,
            mag_mesh,
            "https://ns.civics.au/qualiadb/entity/magnetosphere",
            "magnetosphere_10d",
            5.0,
        )?;

        let mut out = BTreeMap::new();
        out.insert("magnetosphere_emf".into(), handle);
        out.insert("magnetopause_standoff_rp".into(), Value::F64(r_mp_rp));
        out.insert("auroral_oval_lat_deg".into(), Value::F64(auroral_lat_deg));
        out.insert("receipt_sha256".into(), Value::String(digest));
        out.insert("mesh_handle".into(), h_mesh);
        out.insert("container_10d_handle".into(), h_10d);
        out.insert("holo_v2_sealed".into(), Value::Bool(holo_ok));
        Ok(Value::Record(out))
    }
}
