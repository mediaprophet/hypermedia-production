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
mod impl_p1;
mod impl_p2;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use vibe::Value;
use crate::workspace_bridge::wb_box_mesh;

pub(super) const C_LIGHT: f64 = 299_792_458.0; // m/s exact SI
pub(super) const G_CONST: f64 = 6.674_30e-11; // m^3 kg^-1 s^-2
pub(super) const SIGMA_SB: f64 = 5.670_374_419e-8; // W m^-2 K^-4

pub(super) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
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

pub(super) fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    let _ = host.wb_commit_mesh_and_10d(wb_box_mesh(0.5, 0.5, 0.5), "https://ns.civics.au/qualiadb/entity/plenum/cell", "plenum_10d", 5e+00)?;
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

pub(super) fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

pub(super) fn opt_i64(args: &Args, key: &str, default: i64, min: i64, max: i64) -> Result<i64, String> {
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

pub(super) fn opt_f64(args: &Args, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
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
pub(super) fn solve_collinear_lagrange_x(mu: f64, point: &str) -> f64 {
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

pub(super) fn cr3bp_omega(x: f64, y: f64, z: f64, mu: f64) -> f64 {
    let r1 = ((x + mu).powi(2) + y * y + z * z).sqrt().max(1e-12);
    let r2 = ((x - (1.0 - mu)).powi(2) + y * y + z * z).sqrt().max(1e-12);
    0.5 * (x * x + y * y) + (1.0 - mu) / r1 + mu / r2
}

pub(super) fn cr3bp_deriv(s: [f64; 6], mu: f64) -> [f64; 6] {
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

pub(super) fn rk4_cr3bp(s: [f64; 6], dt: f64, mu: f64) -> [f64; 6] {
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
pub(super) fn crc16_ccitt(data: &[u8]) -> u16 {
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
pub(super) fn polar_transform_gf2(bits: &mut [u8]) {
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
pub(super) fn triangle_solid_angle(p: [f64; 3], v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) -> f64 {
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


fn shield_gcr_atten(areal_g_cm2: f64) -> f64 {
    // Low-Z regolith/water/HDPE effective GCR dose-equivalent attenuation length ~ 140 g/cm^2
    areal_g_cm2 / 140.0
}
