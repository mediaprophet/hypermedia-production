//! Wave 5C (Volume IV Pillar 21, `#597–#604`, 8 morphisms, 596 -> 604):
//! Atomic Electronic Bands/Phonons/CI-NEB, ENDF-6 `.m64`, FGM/ISRU Regolith Slicer,
//! GDSII/OASIS DRC/LVS/OPC, `-48V` MPPT Microgrid, Battery EIS/SoH/RUL, Pinch HEX & NDT:
//! - #597 `qualia.quantum.compute_electronic_band_structure_and_phonon_dispersion`
//! - #598 `qualia.matter.compile_endf6_nuclear_cross_sections_and_constitutive_m64`
//! - #599 `hypermedia.fabrication.slice_functionally_graded_voxel_alloy_and_isru_regolith`
//! - #600 `hypermedia.fabrication.author_and_verify_gdsii_oasis_lithography_drc_lvs_opc`
//! - #601 `hypermedia.infrastructure.solve_dc48v_solar_mppt_microgrid_and_droop_bus`
//! - #602 `qualia.matter.estimate_battery_soh_eis_and_kalman_remaining_useful_life`
//! - #603 `qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus`
//! - #604 `qualia.materials.certify_nondestructive_weld_casting_porosity_and_residual_stress`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
mod impl_p1;
mod impl_p2;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use vibe::Value;
use crate::workspace_bridge::scientific::wb_gdsii_stream;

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
    let _ = host.wb_store_binary("plenum_gds", "gds", "gdsii", wb_gdsii_stream("PLENUM_CELL"))?;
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

/// Write a single GDSII big-endian record: [2-byte total length][2-byte header][payload].
pub(super) fn push_gds_record(buf: &mut Vec<u8>, rec_header: u16, payload: &[u8]) {
    let total_len = (4 + payload.len()) as u16;
    buf.extend_from_slice(&total_len.to_be_bytes());
    buf.extend_from_slice(&rec_header.to_be_bytes());
    buf.extend_from_slice(payload);
}

