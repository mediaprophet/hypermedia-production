//! Wave 5B (Volume IV Pillar 20, `#589–#596`, 8 morphisms, 588 -> 596):
//! Full-Spectrum 8-Component `.emf` Wave-Fields, Plenoptic/SLM Holography, Measured BSDF/BSSRDF,
//! 40 kHz Ultrasonic Mid-Air Haptics, Tribology/Infrasound `.qac` & Chemosensory Profiles:
//! - #589 `hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern`
//! - #590 `hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram`
//! - #591 `hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd`
//! - #592 `hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac`
//! - #593 `hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac`
//! - #594 `qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra`
//! - #595 `qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion`
//! - #596 `qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
mod impl_p1;
mod impl_p2;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use std::f64::consts::PI;
use vibe::Value;
use crate::workspace_bridge::scientific::wb_emf_q42_frame;

pub(super) const C_LIGHT: f64 = 299_792_458.0;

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
    let _ = host.wb_store_binary("plenum_emf", "emf", "emf", wb_emf_q42_frame(16, 1.0))?;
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

/// Pure-Rust 1D DFT / inverse DFT for Gerchberg-Saxton SLM CGH phase retrieval.
pub(super) fn dft_1d(input: &[(f64, f64)], inverse: bool) -> Vec<(f64, f64)> {
    let n = input.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    let norm = 1.0 / (n as f64).sqrt();
    let mut out = vec![(0.0, 0.0); n];
    for (k, slot) in out.iter_mut().enumerate() {
        let mut sr = 0.0;
        let mut si = 0.0;
        for (j, &(xr, xi)) in input.iter().enumerate() {
            let ang = sign * 2.0 * PI * (k * j) as f64 / n as f64;
            let (sa, ca) = ang.sin_cos();
            sr += xr * ca - xi * sa;
            si += xr * sa + xi * ca;
        }
        *slot = (sr * norm, si * norm);
    }
    out
}

