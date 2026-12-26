#![allow(unused_imports)]
use super::*;
use crate::{Args, Artifact, AssetHost, Resource};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    /// #581 `hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames`
    /// IAU 2000/2006 1PN frame & time-scale transforms (BCRS/TCB/TDB, GCRS/TCG/TT/TAI,
    /// selenocentric, areocentric, spacecraft proper time tau) + Shapiro gravitational delay.
    pub(crate) fn invoke_transform_relativistic_barycentric_proper_time_frames(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "source_frame",
                "target_frame",
                "orbital_radius_m",
                "velocity_m_s",
                "duration_s",
                "shapiro_impact_param_m",
            ],
        )?;
        let src = opt_str(args, "source_frame", "GCRS_TT")?;
        let dst = opt_str(args, "target_frame", "BCRS_TDB")?;
        let radius_m = opt_f64(args, "orbital_radius_m", 6_778_137.0, 1.0e5, 1.0e16)?;
        let velocity_m_s = opt_f64(args, "velocity_m_s", 7_660.0, 0.0, 0.99 * C_LIGHT)?;
        let duration_s = opt_f64(args, "duration_s", 86_400.0, 1.0e-3, 3.15576e9)?;
        let impact_m = opt_f64(args, "shapiro_impact_param_m", 7.0e8, 1.0e5, 1.0e14)?;

        let (gm_body, body_name) = match src.as_str() {
            "GCRS_TT" | "GCRS_TCG" | "GCRS_TAI" => (3.986_004_418e14, "Earth"),
            "BCRS_TCB" | "BCRS_TDB" => (1.327_124_400_18e20, "SolarSystemBarycenter"),
            "SELENOCENTRIC" => (4.902_800_066e12, "Moon"),
            "AREOCENTRIC" => (4.282_837e13, "Mars"),
            _ => {
                return Err(format!(
                    "unsupported source_frame '{src}'; expected GCRS_TT, GCRS_TCG, GCRS_TAI, BCRS_TCB, BCRS_TDB, SELENOCENTRIC, or AREOCENTRIC"
                ));
            }
        };
        let valid_dst = matches!(
            dst.as_str(),
            "GCRS_TT" | "GCRS_TCG" | "GCRS_TAI" | "BCRS_TCB" | "BCRS_TDB" | "SELENOCENTRIC" | "AREOCENTRIC" | "SPACECRAFT_PROPER"
        );
        if !valid_dst {
            return Err(format!("unsupported target_frame '{dst}'"));
        }

        // IAU 2000/2006 defining rate constants
        const L_G: f64 = 6.969_290_134e-10; // 1 - dTT/dTCG
        const L_B: f64 = 1.550_519_768e-8; // 1 - dTDB/dTCB
        let c2 = C_LIGHT * C_LIGHT;
        let grav_term = gm_body / (radius_m * c2);
        let kin_term = 0.5 * (velocity_m_s * velocity_m_s) / c2;
        let dtau_dt = 1.0 - grav_term - kin_term;

        let scale_rate_offset = match (src.as_str(), dst.as_str()) {
            ("GCRS_TT", "BCRS_TDB") => L_B - L_G,
            ("BCRS_TDB", "GCRS_TT") => L_G - L_B,
            ("GCRS_TCG", "GCRS_TT") => -L_G,
            ("GCRS_TT", "GCRS_TCG") => L_G,
            ("BCRS_TCB", "BCRS_TDB") => -L_B,
            ("BCRS_TDB", "BCRS_TCB") => L_B,
            _ => -(grav_term + kin_term),
        };
        let proper_time_drift_s = (dtau_dt - 1.0) * duration_s;
        let frame_scale_offset_s = scale_rate_offset * duration_s;

        // 1PN Shapiro gravitational light-time delay across a Solar/body conjunction ray
        // Delta t_Shapiro = (2 GM / c^3) * ln((r1 + r2 + R) / (r1 + r2 - R)) ~ (2 GM / c^3) * ln(4 r1 r2 / b^2)
        let r_link = 1.495_978_707e11_f64.max(impact_m * 2.0);
        let shapiro_delay_s =
            (2.0 * 1.327_124_400_18e20 / (C_LIGHT * c2)) * ((4.0 * r_link * r_link) / (impact_m * impact_m)).ln();

        // 1PN Lorentz-boosted state vector (x = radius_m, vx = 0, vy = velocity_m_s)
        let beta = velocity_m_s / C_LIGHT;
        let gamma = 1.0 / (1.0 - beta * beta).sqrt();
        let transformed_pos_m = radius_m * (1.0 - grav_term);
        let transformed_vel_m_s = velocity_m_s / gamma;

        let report = serde_json::json!({
            "schema": "qualia.cosmos.relativistic_frame_transform/v1",
            "source_frame": src,
            "target_frame": dst,
            "primary_body": body_name,
            "iau_constants": { "L_G": L_G, "L_B": L_B, "c_m_s": C_LIGHT },
            "dtau_dt": dtau_dt,
            "gravitational_dilation_term": grav_term,
            "kinematic_dilation_term": kin_term,
            "proper_time_drift_s": proper_time_drift_s,
            "frame_scale_offset_s": frame_scale_offset_s,
            "shapiro_delay_s": shapiro_delay_s,
            "lorentz_gamma": gamma,
            "transformed_state": {
                "radial_m": transformed_pos_m,
                "tangential_velocity_m_s": transformed_vel_m_s
            }
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("rel_frame_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("transform_report".into(), handle);
        out.insert("dtau_dt".into(), Value::F64(dtau_dt));
        out.insert("proper_time_drift_s".into(), Value::F64(proper_time_drift_s));
        out.insert("shapiro_delay_s".into(), Value::F64(shapiro_delay_s));
        out.insert("lorentz_gamma".into(), Value::F64(gamma));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #582 `hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds`
    /// CR3BP L1–L5 equilibrium solver, Jacobi constant conservation check, RK4 periodic Halo/NRHO/DRO
    /// integration, stable/unstable invariant-manifold departure, and NAIF SPICE kernel summary.
    pub(crate) fn invoke_compute_cr3bp_lagrange_halo_and_invariant_manifolds(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "system",
                "mass_ratio_mu",
                "lagrange_point",
                "orbit_family",
                "z_amplitude_nd",
                "integration_steps",
            ],
        )?;
        let system = opt_str(args, "system", "earth_moon")?;
        let default_mu = match system.as_str() {
            "earth_moon" => 0.012_150_585_6,
            "sun_earth" => 3.003_48e-6,
            "sun_mars" => 3.227_15e-7,
            "custom" => 0.012_150_585_6,
            _ => {
                return Err(format!(
                    "unsupported system '{system}'; expected earth_moon, sun_earth, sun_mars, or custom"
                ));
            }
        };
        let mu = opt_f64(args, "mass_ratio_mu", default_mu, 1.0e-7, 0.5)?;
        let lpt = opt_str(args, "lagrange_point", "L2")?;
        let family = opt_str(args, "orbit_family", "NRHO")?;
        let z_amp = opt_f64(args, "z_amplitude_nd", 0.04, 0.0, 0.35)?;
        let steps = opt_i64(args, "integration_steps", 240, 16, 2000)? as usize;

        let (lx, ly) = match lpt.as_str() {
            "L1" | "L2" | "L3" => (solve_collinear_lagrange_x(mu, &lpt), 0.0),
            "L4" => (0.5 - mu, 0.5 * 3.0_f64.sqrt()),
            "L5" => (0.5 - mu, -0.5 * 3.0_f64.sqrt()),
            _ => return Err(format!("invalid lagrange_point '{lpt}'; expected L1..L5")),
        };
        if !matches!(family.as_str(), "Halo" | "NRHO" | "Lyapunov" | "DRO") {
            return Err(format!(
                "invalid orbit_family '{family}'; expected Halo, NRHO, Lyapunov, or DRO"
            ));
        }

        // Compute linearised collinear stability parameter c2 and characteristic frequencies
        let r1 = ((lx + mu).powi(2) + ly * ly).sqrt().max(1e-9);
        let r2 = ((lx - (1.0 - mu)).powi(2) + ly * ly).sqrt().max(1e-9);
        let c2 = (1.0 - mu) / r1.powi(3) + mu / r2.powi(3);
        let disc = (9.0 * c2 * c2 - 8.0 * c2).max(0.0).sqrt();
        let lambda_unstable = (0.5 * (c2 - 2.0 + disc)).max(0.0).sqrt();
        let omega_inplane = (0.5 * (2.0 - c2 + disc)).max(1e-6).sqrt();
        let period_nd = 2.0 * PI / omega_inplane;

        // Initial seed state near the selected Lagrange point / family
        let x_offset = match family.as_str() {
            "DRO" => 0.08,
            "NRHO" => 0.012,
            "Halo" => 0.015,
            _ => 0.01,
        };
        let vy_seed = -omega_inplane * x_offset * ((omega_inplane * omega_inplane + 1.0 + 2.0 * c2) / (2.0 * omega_inplane));
        let z_seed = if family == "Lyapunov" || family == "DRO" { 0.0 } else { z_amp };
        let mut state = [lx + x_offset, ly, z_seed, 0.0, vy_seed, 0.0];

        let jacobi_0 = 2.0 * cr3bp_omega(state[0], state[1], state[2], mu)
            - (state[3] * state[3] + state[4] * state[4] + state[5] * state[5]);
        let dt = (period_nd / steps as f64).min(0.02);
        let mut max_jacobi_drift = 0.0_f64;
        for _ in 0..steps {
            state = rk4_cr3bp(state, dt, mu);
            let cj = 2.0 * cr3bp_omega(state[0], state[1], state[2], mu)
                - (state[3] * state[3] + state[4] * state[4] + state[5] * state[5]);
            max_jacobi_drift = max_jacobi_drift.max((cj - jacobi_0).abs());
        }

        // Trace unstable & stable invariant-manifold departure offsets (1e-5 perturbation)
        let eps = 1.0e-5;
        let mut s_unstable = [lx + x_offset + eps, ly, z_seed, eps * lambda_unstable, vy_seed, 0.0];
        let mut s_stable = [lx + x_offset - eps, ly, z_seed, -eps * lambda_unstable, vy_seed, 0.0];
        for _ in 0..32 {
            s_unstable = rk4_cr3bp(s_unstable, dt, mu);
            s_stable = rk4_cr3bp(s_stable, -dt, mu);
        }
        let manifold_separation = ((s_unstable[0] - s_stable[0]).powi(2)
            + (s_unstable[1] - s_stable[1]).powi(2)
            + (s_unstable[2] - s_stable[2]).powi(2))
        .sqrt();

        // NAIF SPICE-compatible text planetary constants / trajectory kernel summary
        let spice_tpc = format!(
            "KPL/TPC\n\\begindata\nBODY_SYSTEM = '{system}'\nCR3BP_MU = {mu:.12e}\nLAGRANGE_PT = '{lpt}'\nLAGRANGE_XYZ_ND = ({lx:.10}, {ly:.10}, 0.0)\nJACOBI_C0 = {jacobi_0:.10}\nORBIT_FAMILY = '{family}'\nPERIOD_ND = {period_nd:.10}\n\\begintext\n"
        );
        let spice_digest = sha256_hex(spice_tpc.as_bytes());
        let spice_handle = store_encoded(
            self,
            format!("cr3bp_{lpt}_{}.tpc", &spice_digest[..12]),
            "spice-tpc",
            spice_tpc.into_bytes(),
        )?;

        let mut out = BTreeMap::new();
        out.insert("spice_kernel".into(), spice_handle);
        out.insert("lagrange_x_nd".into(), Value::F64(lx));
        out.insert("lagrange_y_nd".into(), Value::F64(ly));
        out.insert("jacobi_constant_c".into(), Value::F64(jacobi_0));
        out.insert("max_jacobi_drift".into(), Value::F64(max_jacobi_drift));
        out.insert("unstable_eigenvalue".into(), Value::F64(lambda_unstable));
        out.insert("period_nd".into(), Value::F64(period_nd));
        out.insert("manifold_separation_nd".into(), Value::F64(manifold_separation));
        out.insert("receipt_sha256".into(), Value::String(spice_digest));
        Ok(Value::Record(out))
    }

    /// #583 `qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks`
    /// Relativistic Minkowski light-cone causality & deterministic NQuin48 branch reconciliation:
    /// classifies delayed events via ds^2 = -c^2 dt^2 + |dx|^2 into timelike past, null, spacelike
    /// concurrent branches, or rejected acausal future assertions.
    pub(crate) fn invoke_reconcile_minkowski_lightcone_causal_nquin_forks(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "observer_time_s",
                "inbound_delay_s",
                "spatial_separation_m",
                "concurrent_peer_separation_m",
                "concurrent_peer_delay_s",
                "reject_future_timelike",
            ],
        )?;
        let t_obs = opt_f64(args, "observer_time_s", 10_000.0, 0.0, 1.0e15)?;
        let dt_past = opt_f64(args, "inbound_delay_s", 780.0, -1.0e9, 1.0e9)?; // ~13 min Mars light-time
        let dx_past = opt_f64(args, "spatial_separation_m", 2.25e11, 0.0, 1.0e18)?; // ~1.5 AU
        let dx_conc = opt_f64(args, "concurrent_peer_separation_m", 2.25e11, 0.0, 1.0e18)?;
        let dt_conc = opt_f64(args, "concurrent_peer_delay_s", 120.0, -1.0e9, 1.0e9)?;
        let reject_future = match args.get("reject_future_timelike") {
            None => true,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err("argument 'reject_future_timelike' must be a boolean".into()),
        };

        let classify = |dt: f64, dx: f64| -> (&'static str, f64) {
            let ct = C_LIGHT * dt;
            let ds2 = -(ct * ct) + dx * dx;
            let eps = 1.0e-6 * (ct * ct + dx * dx).max(1.0);
            if ds2.abs() <= eps && dt >= 0.0 {
                ("lightlike_null_past", ds2)
            } else if ds2 < 0.0 && dt > 0.0 {
                ("timelike_causal_past", ds2)
            } else if ds2 < 0.0 && dt < 0.0 {
                ("timelike_future_acausal", ds2)
            } else {
                ("spacelike_concurrent", ds2)
            }
        };

        let (class_a, ds2_a) = classify(dt_past, dx_past);
        let (class_b, ds2_b) = classify(dt_conc, dx_conc);
        let light_time_a_s = dx_past / C_LIGHT;
        let light_time_b_s = dx_conc / C_LIGHT;

        let mut merged_causal_count: i64 = 0;
        let mut concurrent_branch_count: i64 = 0;
        let mut rejected_acausal_count: i64 = 0;
        for cls in [class_a, class_b] {
            match cls {
                "timelike_causal_past" | "lightlike_null_past" => merged_causal_count += 1,
                "spacelike_concurrent" => concurrent_branch_count += 1,
                "timelike_future_acausal" => {
                    if reject_future {
                        rejected_acausal_count += 1;
                    } else {
                        concurrent_branch_count += 1;
                    }
                }
                _ => {}
            }
        }

        let report = serde_json::json!({
            "schema": "qualia.relativity.minkowski_lightcone_reconciliation/v1",
            "observer_time_s": t_obs,
            "events": [
                {
                    "id": "inbound_primary",
                    "dt_s": dt_past,
                    "dx_m": dx_past,
                    "one_way_light_time_s": light_time_a_s,
                    "minkowski_ds2_m2": ds2_a,
                    "causal_class": class_a,
                },
                {
                    "id": "inbound_peer",
                    "dt_s": dt_conc,
                    "dx_m": dx_conc,
                    "one_way_light_time_s": light_time_b_s,
                    "minkowski_ds2_m2": ds2_b,
                    "causal_class": class_b,
                }
            ],
            "merged_causal_nquins": merged_causal_count,
            "spacelike_concurrent_branches": concurrent_branch_count,
            "rejected_acausal_future": rejected_acausal_count,
            "central_clock_arbitration": false,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("lightcone_{}.q42.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("reconciliation_vault".into(), handle);
        out.insert("primary_causal_class".into(), Value::String(class_a.into()));
        out.insert("peer_causal_class".into(), Value::String(class_b.into()));
        out.insert("primary_ds2_m2".into(), Value::F64(ds2_a));
        out.insert("peer_ds2_m2".into(), Value::F64(ds2_b));
        out.insert("merged_causal_count".into(), Value::I64(merged_causal_count));
        out.insert("concurrent_branch_count".into(), Value::I64(concurrent_branch_count));
        out.insert("rejected_acausal_count".into(), Value::I64(rejected_acausal_count));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #584 `qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf`
    /// Relativistic aberration, Terrell-Penrose rotation, Doppler frequency shift nu' = D nu,
    /// relativistic headlight beaming I' = D^4 I, and Rindler apparent horizon c^2 / a.
    pub(crate) fn invoke_transform_observer_worldline_aberration_and_doppler_emf(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "beta_v_over_c",
                "source_angle_deg",
                "rest_wavelength_nm",
                "proper_acceleration_m_s2",
            ],
        )?;
        let beta = opt_f64(args, "beta_v_over_c", 0.5, 0.0, 0.9999)?;
        let theta_deg = opt_f64(args, "source_angle_deg", 60.0, 0.0, 180.0)?;
        let lambda_rest_nm = opt_f64(args, "rest_wavelength_nm", 550.0, 0.01, 1.0e9)?;
        let a_prop = opt_f64(args, "proper_acceleration_m_s2", 9.80665, 1.0e-6, 1.0e12)?;

        let gamma = 1.0 / (1.0 - beta * beta).sqrt();
        let theta = theta_deg.to_radians();
        let cos_t = theta.cos();
        // Relativistic aberration for incoming photons viewed by observer moving at +beta
        let cos_t_prime = ((cos_t + beta) / (1.0 + beta * cos_t)).clamp(-1.0, 1.0);
        let aberrated_angle_deg = cos_t_prime.acos().to_degrees();
        // Terrell-Penrose apparent rotation angle alpha = arcsin(beta)
        let terrell_penrose_deg = beta.asin().to_degrees();
        // Relativistic Doppler factor D = gamma * (1 + beta * cos(theta)) for approaching/forward source
        let doppler_factor = gamma * (1.0 + beta * cos_t);
        let shifted_wavelength_nm = lambda_rest_nm / doppler_factor;
        let beaming_intensity_ratio = doppler_factor.powi(4);
        let rindler_horizon_m = (C_LIGHT * C_LIGHT) / a_prop;

        let report = serde_json::json!({
            "schema": "qualia.relativity.worldline_aberration_doppler_emf/v1",
            "beta": beta,
            "lorentz_gamma": gamma,
            "source_angle_deg": theta_deg,
            "aberrated_angle_deg": aberrated_angle_deg,
            "terrell_penrose_rotation_deg": terrell_penrose_deg,
            "doppler_factor_d": doppler_factor,
            "rest_wavelength_nm": lambda_rest_nm,
            "shifted_wavelength_nm": shifted_wavelength_nm,
            "beaming_intensity_ratio_d4": beaming_intensity_ratio,
            "rindler_horizon_m": rindler_horizon_m,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("rel_emf_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("relativistic_emf_report".into(), handle);
        out.insert("lorentz_gamma".into(), Value::F64(gamma));
        out.insert("aberrated_angle_deg".into(), Value::F64(aberrated_angle_deg));
        out.insert("terrell_penrose_deg".into(), Value::F64(terrell_penrose_deg));
        out.insert("doppler_factor".into(), Value::F64(doppler_factor));
        out.insert("shifted_wavelength_nm".into(), Value::F64(shifted_wavelength_nm));
        out.insert("beaming_intensity_ratio".into(), Value::F64(beaming_intensity_ratio));
        out.insert("rindler_horizon_m".into(), Value::F64(rindler_horizon_m));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}
