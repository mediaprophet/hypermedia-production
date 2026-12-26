//! Wave 5D (Volume IV Pillar 22, `#605–#612`, 8 morphisms, 604 -> 612):
//! Epigenetic Multi-Omics, Neuromuscular HD-sEMG, Personalized MSK Calibration, Watershed
//! Ecohydrology/eDNA, Sanctuary Revocable ZK Biometrics, Anti-Surveillance SHACL,
//! Indigenous BC Genomics & Spaceflight Physiology:
//! - #605 `qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age`
//! - #606 `qualia.medical.decompose_multilead_hd_emg_eeg_ecg_motor_units`
//! - #607 `qualia.anatomy.calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics`
//! - #608 `qualia.biosphere.couple_watershed_ecohydrology_l_system_phenology_and_edna`
//! - #609 `qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor`
//! - #610 `qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants`
//! - #611 `qualia.genomics.curate_indigenous_biocultural_genomic_data_custody`
//! - #612 `qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology`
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
    let _ = host.wb_commit_mesh_and_10d(wb_box_mesh(0.5, 0.5, 0.5), "https://ns.civics.au/qualiadb/entity/plenum/cell", "plenum_10d", 4e+00)?;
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

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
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

