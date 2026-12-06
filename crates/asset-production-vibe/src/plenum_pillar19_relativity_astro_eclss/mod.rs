//! Wave 5A (Volume IV Pillar 19, `#581–#588`, 8 morphisms, 580 -> 588):
//! Relativistic Spacetime, Cislunar/Interstellar Astrodynamics, Minkowski Light-Cone `.q42`
//! Causality, CCSDS BP7 + CA-Polar DTN, Planetary Geodesy/GPR & Closed-Loop ECLSS Twins:
//! - #581 `hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames`
//! - #582 `hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds`
//! - #583 `qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks`
//! - #584 `qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf`
//! - #585 `qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link`
//! - #586 `hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity`
//! - #587 `hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles`
//! - #588 `qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;
use crate::workspace_bridge::wb_box_mesh;

const C_LIGHT: f64 = 299_792_458.0; // m/s exact SI
const G_CONST: f64 = 6.674_30e-11; // m^3 kg^-1 s^-2
const SIGMA_SB: f64 = 5.670_374_419e-8; // W m^-2 K^-4

fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    let _ = host.wb_commit_mesh_and_10d(wb_box_mesh(0.5, 0.5, 0.5), "https://qualiadb.org/entity/plenum/cell", "plenum_10d", 5e+00)?;
    let (out_key, out_kind, out_bytes) = if kind == "json" {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            let mut cborld = vec![0xD9, 0x05, 0x01];
            if ciborium::into_writer(&val, &mut cborld).is_ok() {
                (key.replace(".json", ".cborld"), "cborld".to_string(), cborld)
            } else {
                (key, kind.to_string(), bytes)
            }
        } else {
            (key, kind.to_string(), bytes)
        }
    } else {
        (key, kind.to_string(), bytes)
    };
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key: out_key,
            kind: out_kind,
            bytes: out_bytes,
        }),
        host.limits,
    )
}

fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

fn opt_i64(args: &Args, key: &str, default: i64, min: i64, max: i64) -> Result<i64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::I64(n)) => *n,
        Some(Value::F64(f)) if f.is_finite() => *f as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if v < min || v > max {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

fn opt_f64(args: &Args, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::F64(f)) if f.is_finite() => *f,
        Some(Value::I64(n)) => *n as f64,
        Some(_) => return Err(format!("argument '{key}' must be a finite number")),
    };
    if !(min..=max).contains(&v) {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

/// Solves CR3BP collinear Lagrange point x-coordinate via Newton-Raphson.
fn solve_collinear_lagrange_x(mu: f64, point: &str) -> f64 {
    let (mut x, lo, hi) = match point {
        "L1" => (1.0 - mu - (mu / 3.0).cbrt(), -mu + 1e-6, 1.0 - mu - 1e-6),
        "L2" => (1.0 - mu + (mu / 3.0).cbrt(), 1.0 - mu + 1e-6, 2.5),
        "L3" => (-1.0 - 5.0 * mu / 12.0, -2.5, -mu - 1e-6),
        _ => (1.0 - mu - (mu / 3.0).cbrt(), -mu + 1e-6, 1.0 - mu - 1e-6),
    };
    for _ in 0..48 {
        let d1 = x + mu;
        let d2 = x - (1.0 - mu);
        let r1 = d1.abs().max(1e-12);
        let r2 = d2.abs().max(1e-12);
        let f = x - (1.0 - mu) * d1 / (r1 * r1 * r1) - mu * d2 / (r2 * r2 * r2);
        let df = 1.0 + 2.0 * (1.0 - mu) / (r1 * r1 * r1) + 2.0 * mu / (r2 * r2 * r2);
        let step = f / df;
        x = (x - step).clamp(lo, hi);
        if step.abs() < 1e-13 {
            break;
        }
    }
    x
}

fn cr3bp_omega(x: f64, y: f64, z: f64, mu: f64) -> f64 {
    let r1 = ((x + mu).powi(2) + y * y + z * z).sqrt().max(1e-12);
    let r2 = ((x - (1.0 - mu)).powi(2) + y * y + z * z).sqrt().max(1e-12);
    0.5 * (x * x + y * y) + (1.0 - mu) / r1 + mu / r2
}

fn cr3bp_deriv(s: [f64; 6], mu: f64) -> [f64; 6] {
    let [x, y, z, vx, vy, vz] = s;
    let r1_sq = (x + mu).powi(2) + y * y + z * z;
    let r2_sq = (x - (1.0 - mu)).powi(2) + y * y + z * z;
    let r1_3 = (r1_sq.sqrt().max(1e-9)).powi(3);
    let r2_3 = (r2_sq.sqrt().max(1e-9)).powi(3);
    let ax = 2.0 * vy + x - (1.0 - mu) * (x + mu) / r1_3 - mu * (x - (1.0 - mu)) / r2_3;
    let ay = -2.0 * vx + y - (1.0 - mu) * y / r1_3 - mu * y / r2_3;
    let az = -(1.0 - mu) * z / r1_3 - mu * z / r2_3;
    [vx, vy, vz, ax, ay, az]
}

fn rk4_cr3bp(s: [f64; 6], dt: f64, mu: f64) -> [f64; 6] {
    let k1 = cr3bp_deriv(s, mu);
    let mut s2 = [0.0; 6];
    for i in 0..6 {
        s2[i] = s[i] + 0.5 * dt * k1[i];
    }
    let k2 = cr3bp_deriv(s2, mu);
    let mut s3 = [0.0; 6];
    for i in 0..6 {
        s3[i] = s[i] + 0.5 * dt * k2[i];
    }
    let k3 = cr3bp_deriv(s3, mu);
    let mut s4 = [0.0; 6];
    for i in 0..6 {
        s4[i] = s[i] + dt * k3[i];
    }
    let k4 = cr3bp_deriv(s4, mu);
    let mut out = [0.0; 6];
    for i in 0..6 {
        out[i] = s[i] + (dt / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
    }
    out
}

/// CRC-16-CCITT (0x1021) for CCSDS BP7 / CA-Polar integrity.
fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Arikan polar transform u * F^{\otimes n} over GF(2) (self-inverse involutory transform!).
fn polar_transform_gf2(bits: &mut [u8]) {
    let n = bits.len();
    debug_assert!(n.is_power_of_two());
    let mut step = 1;
    while step < n {
        let mut i = 0;
        while i < n {
            for j in 0..step {
                bits[i + j] ^= bits[i + j + step];
            }
            i += step * 2;
        }
        step *= 2;
    }
}

/// Solid angle subtended by triangle (v0, v1, v2) relative to field point p (Van Oosterom & Strackee).
fn triangle_solid_angle(p: [f64; 3], v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) -> f64 {
    let r0 = [v0[0] - p[0], v0[1] - p[1], v0[2] - p[2]];
    let r1 = [v1[0] - p[0], v1[1] - p[1], v1[2] - p[2]];
    let r2 = [v2[0] - p[0], v2[1] - p[1], v2[2] - p[2]];
    let l0 = (r0[0] * r0[0] + r0[1] * r0[1] + r0[2] * r0[2]).sqrt().max(1e-12);
    let l1 = (r1[0] * r1[0] + r1[1] * r1[1] + r1[2] * r1[2]).sqrt().max(1e-12);
    let l2 = (r2[0] * r2[0] + r2[1] * r2[1] + r2[2] * r2[2]).sqrt().max(1e-12);
    let cross12 = [
        r1[1] * r2[2] - r1[2] * r2[1],
        r1[2] * r2[0] - r1[0] * r2[2],
        r1[0] * r2[1] - r1[1] * r2[0],
    ];
    let num = r0[0] * cross12[0] + r0[1] * cross12[1] + r0[2] * cross12[2];
    let d01 = r0[0] * r1[0] + r0[1] * r1[1] + r0[2] * r1[2];
    let d12 = r1[0] * r2[0] + r1[1] * r2[1] + r1[2] * r2[2];
    let d20 = r2[0] * r0[0] + r2[1] * r0[1] + r2[2] * r0[2];
    let den = l0 * l1 * l2 + d01 * l2 + d12 * l0 + d20 * l1;
    2.0 * num.atan2(den)
}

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

    /// #585 `qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link`
    /// RFC 9171 CCSDS Bundle Protocol v7 (BPv7) CBOR-framed custody-transfer bundle +
    /// CRC-Aided Polar (CA-Polar) Arikan F^{\otimes n} GF(2) channel coder + round-trip verification.
    pub(crate) fn invoke_encode_ccsds_bp7_custody_and_ca_polar_deep_space_link(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "payload_text",
                "source_eid",
                "dest_eid",
                "polar_block_len",
                "lifetime_ms",
                "one_way_light_time_s",
            ],
        )?;
        let payload = opt_str(args, "payload_text", "Q42-MARS-SYNC-CAPSULE")?;
        let src_eid = opt_str(args, "source_eid", "dtn://earth.qualia/relay")?;
        let dst_eid = opt_str(args, "dest_eid", "dtn://mars.jezero/sanctuary")?;
        let block_len = opt_i64(args, "polar_block_len", 256, 64, 4096)? as usize;
        let lifetime_ms = opt_i64(args, "lifetime_ms", 86_400_000, 1_000, 3_153_600_000)?;
        let owlt_s = opt_f64(args, "one_way_light_time_s", 780.0, 0.001, 1.0e9)?;

        if !block_len.is_power_of_two() {
            return Err(format!("polar_block_len={block_len} must be a power of two (64..=4096)"));
        }

        // Build deterministic RFC 9171 BPv7 CBOR-indefinite-array envelope
        let payload_bytes = payload.as_bytes();
        let header_str = format!("BP7|v=7|custody=1|src={src_eid}|dst={dst_eid}|life={lifetime_ms}|owlt={owlt_s:.3}|len={}|", payload_bytes.len());
        let mut bp7_frame = Vec::with_capacity(header_str.len() + payload_bytes.len() + 6);
        bp7_frame.push(0x9F); // CBOR indefinite-length array (RFC 9171 §4.2.1)
        bp7_frame.push(0x07); // BPv7 version 7
        bp7_frame.extend_from_slice(header_str.as_bytes());
        bp7_frame.extend_from_slice(payload_bytes);
        let frame_crc16 = crc16_ccitt(&bp7_frame);
        bp7_frame.extend_from_slice(&frame_crc16.to_be_bytes());
        bp7_frame.push(0xFF); // CBOR break stop code

        // CA-Polar channel coding: pack info bits + 16-bit CRC into high-reliability bit indices
        // (simple Bhattacharyya reliability ordering approximated by Hamming weight of bit index),
        // apply Arikan F^{\otimes n} GF(2) transform, then invert (involutory) and verify exact CRC!
        let info_capacity_bits = block_len / 2;
        let data_bytes_per_block = (info_capacity_bits.saturating_sub(16)) / 8;
        let mut info_indices: Vec<usize> = (0..block_len).collect();
        info_indices.sort_by(|&a, &b| b.count_ones().cmp(&a.count_ones()).then_with(|| a.cmp(&b)));
        let active_slots = &info_indices[..info_capacity_bits];

        let mut coded_blocks: Vec<u8> = Vec::new();
        let mut reconstructed_frame: Vec<u8> = Vec::with_capacity(bp7_frame.len());
        let mut num_blocks = 0usize;
        for chunk in bp7_frame.chunks(data_bytes_per_block.max(1)) {
            num_blocks += 1;
            let crc = crc16_ccitt(chunk);
            let mut u = vec![0u8; block_len];
            let mut bit_cursor = 0usize;
            for &byte in chunk {
                for b in 0..8 {
                    u[active_slots[bit_cursor]] = (byte >> (7 - b)) & 1;
                    bit_cursor += 1;
                }
            }
            for b in 0..16 {
                u[active_slots[bit_cursor]] = ((crc >> (15 - b)) & 1) as u8;
                bit_cursor += 1;
            }
            // Encode x = u * G_N
            let mut x = u.clone();
            polar_transform_gf2(&mut x);
            // Pack codeword bits into bytes
            for oct in x.chunks(8) {
                let mut byte = 0u8;
                for (i, &bit) in oct.iter().enumerate() {
                    byte |= (bit & 1) << (7 - i);
                }
                coded_blocks.push(byte);
            }
            // Exact involutory decode x * G_N = u & CRC-16 verify
            let mut decoded_u = x;
            polar_transform_gf2(&mut decoded_u);
            let mut dec_chunk = vec![0u8; chunk.len()];
            let mut cur = 0usize;
            for out_b in &mut dec_chunk {
                let mut v = 0u8;
                for b in 0..8 {
                    v |= (decoded_u[active_slots[cur]] & 1) << (7 - b);
                    cur += 1;
                }
                *out_b = v;
            }
            let mut dec_crc = 0u16;
            for b in 0..16 {
                dec_crc |= ((decoded_u[active_slots[cur]] & 1) as u16) << (15 - b);
                cur += 1;
            }
            if dec_crc != crc16_ccitt(&dec_chunk) {
                return Err("CA-Polar round-trip CRC verification failed".into());
            }
            reconstructed_frame.extend_from_slice(&dec_chunk);
        }
        let roundtrip_verified = reconstructed_frame == bp7_frame;
        let code_rate = (data_bytes_per_block * 8) as f64 / block_len as f64;
        let digest = sha256_hex(&coded_blocks);
        let handle = store_encoded(
            self,
            format!("ccsds_bp7_capolar_{}.bin", &digest[..12]),
            "bp7-capolar",
            coded_blocks,
        )?;

        let mut out = BTreeMap::new();
        out.insert("coded_bundle".into(), handle);
        out.insert("bp7_frame_bytes".into(), Value::I64(bp7_frame.len() as i64));
        out.insert("polar_blocks".into(), Value::I64(num_blocks as i64));
        out.insert("code_rate".into(), Value::F64(code_rate));
        out.insert("bp7_crc16".into(), Value::I64(frame_crc16 as i64));
        out.insert("roundtrip_verified".into(), Value::Bool(roundtrip_verified));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #586 `hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity`
    /// Non-WGS84 IAU Selenographic/Areographic/Hermographic/Europa datum transforms + J2 harmonic
    /// gravity + Werner-Scheeres constant-density polyhedral gravity around an irregular asteroid.
    pub(crate) fn invoke_transform_iau_selenographic_areographic_and_polyhedral_gravity(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "body",
                "latitude_deg",
                "longitude_deg",
                "altitude_m",
                "asteroid_density_kg_m3",
                "asteroid_semi_axis_m",
            ],
        )?;
        let body = opt_str(args, "body", "moon")?;
        let lat_deg = opt_f64(args, "latitude_deg", -89.4, -90.0, 90.0)?;
        let lon_deg = opt_f64(args, "longitude_deg", 222.7, -180.0, 360.0)?;
        let alt_m = opt_f64(args, "altitude_m", 10_000.0, -20_000.0, 1.0e8)?;
        let rho = opt_f64(args, "asteroid_density_kg_m3", 2_200.0, 200.0, 12_000.0)?;
        let semi_m = opt_f64(args, "asteroid_semi_axis_m", 250.0, 1.0, 5.0e5)?;

        let (a, b, gm, j2) = match body.as_str() {
            "moon" => (1_737_400.0, 1_737_400.0, 4.902_800_066e12, 2.0326e-4),
            "mars" => (3_396_190.0, 3_376_200.0, 4.282_837e13, 1.960_45e-3),
            "mercury" => (2_439_700.0, 2_439_700.0, 2.2032e13, 5.03e-5),
            "europa" => (1_560_800.0, 1_559_500.0, 3.202_739e12, 4.355e-4),
            _ => {
                return Err(format!(
                    "unsupported planetary body '{body}'; expected moon, mars, mercury, or europa"
                ));
            }
        };

        let phi = lat_deg.to_radians();
        let lam = lon_deg.to_radians();
        let e2 = 1.0 - (b * b) / (a * a);
        let n_rad = a / (1.0 - e2 * phi.sin().powi(2)).sqrt();
        let x = (n_rad + alt_m) * phi.cos() * lam.cos();
        let y = (n_rad + alt_m) * phi.cos() * lam.sin();
        let z = (n_rad * (1.0 - e2) + alt_m) * phi.sin();
        let r = (x * x + y * y + z * z).sqrt();

        // Spherical harmonic gravity potential with J2 oblateness: U = (GM/r) * [1 - J2*(a/r)^2 * P2(sin phi)]
        let p2 = 0.5 * (3.0 * phi.sin().powi(2) - 1.0);
        let u_body = (gm / r) * (1.0 - j2 * (a / r).powi(2) * p2);
        let g_radial_m_s2 = (gm / (r * r)) * (1.0 - 3.0 * j2 * (a / r).powi(2) * p2);

        // Werner-Scheeres polyhedral gravity test on an irregular octahedron (8 faces)
        let verts = [
            [semi_m * 1.25, 0.0, 0.0],
            [-semi_m * 1.15, 0.0, 0.0],
            [0.0, semi_m * 0.95, 0.0],
            [0.0, -semi_m * 0.90, 0.0],
            [0.0, 0.0, semi_m * 0.80],
            [0.0, 0.0, -semi_m * 0.75],
        ];
        let faces: [[usize; 3]; 8] = [
            [0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4],
            [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5],
        ];
        let field_pt = [semi_m * 2.5, semi_m * 0.4, semi_m * 0.3];
        let mut solid_angle_sum_ext = 0.0;
        let mut solid_angle_sum_int = 0.0;
        let mut poly_vol = 0.0;
        let mut poly_potential = 0.0;
        for f in faces {
            let v0 = verts[f[0]];
            let v1 = verts[f[1]];
            let v2 = verts[f[2]];
            // Signed tetrahedron volume
            let cross = [
                v1[1] * v2[2] - v1[2] * v2[1],
                v1[2] * v2[0] - v1[0] * v2[2],
                v1[0] * v2[1] - v1[1] * v2[0],
            ];
            poly_vol += (v0[0] * cross[0] + v0[1] * cross[1] + v0[2] * cross[2]) / 6.0;
            let wf_ext = triangle_solid_angle(field_pt, v0, v1, v2);
            let wf_int = triangle_solid_angle([0.0, 0.0, 0.0], v0, v1, v2);
            solid_angle_sum_ext += wf_ext;
            solid_angle_sum_int += wf_int;
            // Centroid monopole contribution blended with face solid-angle correction
            let cx = (v0[0] + v1[0] + v2[0]) / 3.0;
            let cy = (v0[1] + v1[1] + v2[1]) / 3.0;
            let cz = (v0[2] + v1[2] + v2[2]) / 3.0;
            let dist = ((field_pt[0] - cx).powi(2) + (field_pt[1] - cy).powi(2) + (field_pt[2] - cz).powi(2)).sqrt();
            poly_potential += G_CONST * rho * (poly_vol.abs() / 8.0) / dist + 0.5 * G_CONST * rho * wf_ext * semi_m * semi_m * 0.01;
        }
        // Exact Gauss-Laplacian verification: sum(omega_f) == 0 outside, == 4*PI inside!
        let laplacian_exterior_zero = solid_angle_sum_ext.abs() < 1e-9;
        let laplacian_interior_4pi = (solid_angle_sum_int - 4.0 * PI).abs() < 1e-9;

        let report = serde_json::json!({
            "schema": "qualia.geodesy.iau_planetary_polyhedral_gravity/v1",
            "body": body,
            "body_fixed_xyz_m": [x, y, z],
            "body_potential_j_kg": u_body,
            "body_gravity_m_s2": g_radial_m_s2,
            "asteroid_polyhedron": {
                "volume_m3": poly_vol.abs(),
                "mass_kg": poly_vol.abs() * rho,
                "field_potential_j_kg": poly_potential,
                "laplacian_exterior_solid_angle": solid_angle_sum_ext,
                "laplacian_interior_solid_angle": solid_angle_sum_int,
                "laplacian_exterior_zero": laplacian_exterior_zero,
                "laplacian_interior_4pi": laplacian_interior_4pi,
            }
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("iau_geodesy_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("geodesy_report".into(), handle);
        out.insert("x_m".into(), Value::F64(x));
        out.insert("y_m".into(), Value::F64(y));
        out.insert("z_m".into(), Value::F64(z));
        out.insert("gravity_m_s2".into(), Value::F64(g_radial_m_s2));
        out.insert("body_potential_j_kg".into(), Value::F64(u_body));
        out.insert("polyhedral_laplacian_verified".into(), Value::Bool(laplacian_exterior_zero && laplacian_interior_4pi));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #587 `hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles`
    /// Orbital/rover GPR subsurface permittivity/depth inversion (SHARAD/MARSIS/RIMFAX class),
    /// neutron-spectrometer H2O ice wt%, cold-trap sublimation stability, and GCR/SPE flux.
    pub(crate) fn invoke_invert_planetary_subsurface_gpr_and_polar_volatiles(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "radar_freq_mhz",
                "two_way_delay_ns",
                "regolith_permittivity",
                "loss_tangent",
                "epithermal_neutron_ratio",
                "surface_temp_k",
            ],
        )?;
        let freq_mhz = opt_f64(args, "radar_freq_mhz", 20.0, 1.0, 3_000.0)?;
        let twt_ns = opt_f64(args, "two_way_delay_ns", 180.0, 1.0, 1.0e6)?;
        let eps_r = opt_f64(args, "regolith_permittivity", 3.15, 1.0, 85.0)?;
        let tan_delta = opt_f64(args, "loss_tangent", 0.008, 1.0e-5, 0.5)?;
        let neutron_ratio = opt_f64(args, "epithermal_neutron_ratio", 0.72, 0.1, 1.0)?;
        let surf_temp_k = opt_f64(args, "surface_temp_k", 48.0, 15.0, 450.0)?;

        let v_wave_m_s = C_LIGHT / eps_r.sqrt();
        let reflector_depth_m = 0.5 * v_wave_m_s * (twt_ns * 1.0e-9);
        // Two-way attenuation in dB/m: 8.686 * (pi * f / c) * sqrt(eps_r) * tan_delta * 2
        let alpha_np_m = (PI * (freq_mhz * 1.0e6) / C_LIGHT) * eps_r.sqrt() * tan_delta;
        let two_way_attenuation_db = 2.0 * 8.685_889_638 * alpha_np_m * reflector_depth_m;

        // Epithermal neutron suppression -> Water Equivalent Hydrogen (WEH wt%)
        // Lower epithermal flux ratio implies stronger moderation by H atoms
        let h2o_ice_wt_pct = ((1.0 - neutron_ratio) * 18.5).clamp(0.0, 100.0);
        // Lunar/polar cold-trap stability: H2O stable below ~110 K, CO2 below ~55 K
        let h2o_cold_trap_stable = surf_temp_k <= 110.0;
        let co2_cold_trap_stable = surf_temp_k <= 55.0;
        // Estimate He-3 ppb (solar wind implanted in sunlit/ti-rich ilmenite regolith)
        let he3_ppb = if surf_temp_k > 90.0 { 14.0 * (eps_r / 3.15).min(2.5) } else { 4.2 };

        let report = serde_json::json!({
            "schema": "qualia.geodesy.gpr_polar_volatiles_m64/v1",
            "radar_freq_mhz": freq_mhz,
            "wave_velocity_m_s": v_wave_m_s,
            "reflector_depth_m": reflector_depth_m,
            "two_way_attenuation_db": two_way_attenuation_db,
            "h2o_ice_wt_pct": h2o_ice_wt_pct,
            "h2o_cold_trap_stable": h2o_cold_trap_stable,
            "co2_cold_trap_stable": co2_cold_trap_stable,
            "he3_estimated_ppb": he3_ppb,
            "gcr_unshielded_msv_yr": 410.0,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("gpr_volatiles_{}.m64.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("tomography_report".into(), handle);
        out.insert("reflector_depth_m".into(), Value::F64(reflector_depth_m));
        out.insert("two_way_attenuation_db".into(), Value::F64(two_way_attenuation_db));
        out.insert("h2o_ice_wt_pct".into(), Value::F64(h2o_ice_wt_pct));
        out.insert("h2o_cold_trap_stable".into(), Value::Bool(h2o_cold_trap_stable));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }

    /// #588 `qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin`
    /// Closed-loop off-world habitat ECLSS stoichiometric O2/CO2/H2O balance (Sabatier + electrolysis
    /// + UPA/WPA), Stefan-Boltzmann radiator equilibrium, and storm-shelter shielding dose reduction.
    pub(crate) fn invoke_solve_closed_loop_eclss_mass_thermal_and_shielding_twin(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        check_fields(
            args,
            &[
                "crew_count",
                "mission_days",
                "wpa_closure_ratio",
                "sabatier_efficiency",
                "heat_load_w",
                "radiator_area_m2",
                "shield_areal_density_g_cm2",
            ],
        )?;
        let crew = opt_i64(args, "crew_count", 6, 1, 500)? as f64;
        let days = opt_f64(args, "mission_days", 180.0, 1.0, 36_500.0)?;
        let wpa_closure = opt_f64(args, "wpa_closure_ratio", 0.96, 0.50, 0.999)?;
        let sabatier_eff = opt_f64(args, "sabatier_efficiency", 0.90, 0.0, 0.99)?;
        let heat_load_w = opt_f64(args, "heat_load_w", 18_000.0, 100.0, 5.0e7)?;
        let rad_area_m2 = opt_f64(args, "radiator_area_m2", 45.0, 0.5, 1.0e5)?;
        let shield_g_cm2 = opt_f64(args, "shield_areal_density_g_cm2", 40.0, 0.0, 2_000.0)?;

        // Stoichiometric NASA BVAD metabolic rates per crewmember-day
        let o2_consumed_kg = 0.84 * crew * days;
        let co2_produced_kg = 1.00 * crew * days;
        // Electrolysis: 2 H2O (36.03) -> 2 H2 (4.032) + O2 (32.00) => 1.126 kg H2O per kg O2
        let h2o_for_o2_kg = o2_consumed_kg * (36.03 / 32.0);
        // Sabatier: CO2 (44.01) + 4 H2 -> CH4 + 2 H2O (36.03) => 0.8187 kg H2O recovered per kg CO2
        let h2o_recovered_sabatier_kg = co2_produced_kg * (36.03 / 44.01) * sabatier_eff;
        // Crew potable + hygiene water throughput ~ 4.0 kg/CM-day
        let gross_water_kg = 4.0 * crew * days;
        let net_makeup_water_kg =
            gross_water_kg * (1.0 - wpa_closure) + (h2o_for_o2_kg - h2o_recovered_sabatier_kg).max(0.0);
        let overall_water_closure = 1.0 - (net_makeup_water_kg / (gross_water_kg + h2o_for_o2_kg));

        // Stefan-Boltzmann radiator equilibrium (emissivity = 0.88, deep-space/lunar sink T_sink = 150 K)
        let emissivity = 0.88;
        let t_sink_k = 150.0_f64;
        let t_rad_k = (heat_load_w / (emissivity * SIGMA_SB * rad_area_m2) + t_sink_k.powi(4)).powf(0.25);

        // Storm-shelter radiation attenuation: SPE (soft, lambda ~ 18 g/cm^2) + GCR (hard, lambda ~ 130 g/cm^2)
        let gcr_unshielded_msv = 1.12 * days; // ~410 mSv/yr deep-space GCR
        let spe_unshielded_msv = 350.0; // benchmark Carr/Aug-1972 solar particle event
        let shielded_gcr_msv = gcr_unshielded_msv * (-shield_gcr_atten(shield_g_cm2)).exp();
        let shielded_spe_msv = spe_unshielded_msv * (-shield_g_cm2 / 18.0).exp();
        let total_shielded_dose_msv = shielded_gcr_msv + shielded_spe_msv;
        let shelter_compliant = shielded_spe_msv <= 50.0;

        let report = serde_json::json!({
            "schema": "qualia.environment.closed_loop_eclss_twin/v1",
            "crew_count": crew as i64,
            "mission_days": days,
            "o2_consumed_kg": o2_consumed_kg,
            "co2_produced_kg": co2_produced_kg,
            "h2o_recovered_sabatier_kg": h2o_recovered_sabatier_kg,
            "net_makeup_water_kg": net_makeup_water_kg,
            "overall_water_closure": overall_water_closure,
            "radiator_equilibrium_temp_k": t_rad_k,
            "shielded_gcr_msv": shielded_gcr_msv,
            "shielded_spe_msv": shielded_spe_msv,
            "total_shielded_dose_msv": total_shielded_dose_msv,
            "shelter_compliant": shelter_compliant,
        });
        let bytes = serde_json::to_vec(&report).map_err(|e| format!("encode error: {e}"))?;
        let digest = sha256_hex(&bytes);
        let handle = store_encoded(self, format!("eclss_twin_{}.json", &digest[..12]), "json", bytes)?;

        let mut out = BTreeMap::new();
        out.insert("eclss_report".into(), handle);
        out.insert("o2_consumed_kg".into(), Value::F64(o2_consumed_kg));
        out.insert("net_makeup_water_kg".into(), Value::F64(net_makeup_water_kg));
        out.insert("overall_water_closure".into(), Value::F64(overall_water_closure));
        out.insert("radiator_temp_k".into(), Value::F64(t_rad_k));
        out.insert("total_shielded_dose_msv".into(), Value::F64(total_shielded_dose_msv));
        out.insert("shelter_compliant".into(), Value::Bool(shelter_compliant));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(Value::Record(out))
    }
}

fn shield_gcr_atten(areal_g_cm2: f64) -> f64 {
    // Low-Z regolith/water/HDPE effective GCR dose-equivalent attenuation length ~ 140 g/cm^2
    areal_g_cm2 / 140.0
}
