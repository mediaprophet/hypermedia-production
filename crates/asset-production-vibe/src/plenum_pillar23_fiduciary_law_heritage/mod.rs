//! Wave 5E (Volume IV Pillar 23, `#613–#620`, 8 morphisms, 612 -> 620):
//! Machine-Readable Legislation (RDFS/SHACL/ShEx/N3Logic/Akoma Ntoso), Fiduciary Adversary
//! Block-Lists & Guardianship, PQ Enumerated Identifiers, Commercial Recoupment-to-Commons,
//! Transitive SBOM/HBOM, Cross-Mother-Tongue Concept Graph, Oral History TK/BC Archive & Treaty Escrow:
//! - #613 `qualia.governance.compile_rdfs_shacl_shex_and_n3logic_statute_graph`
//! - #614 `qualia.governance.enforce_contextual_discoverability_adversary_block_and_guardianship`
//! - #615 `qualia.rights.issue_and_verify_pq_enumerated_identifier_and_title_proofs`
//! - #616 `qualia.rights.step_commercial_recoupment_to_permissive_commons_state_machine`
//! - #617 `qualia.provenance.compile_transitive_sbom_hbom_and_supply_custody_tree`
//! - #618 `qualia.linguistics.align_non_anglocentric_cross_mother_tongue_concept_graph`
//! - #619 `qualia.linguistics.curate_oral_history_prosodic_archive_with_tk_bc_boundaries`
//! - #620 `qualia.governance.simulate_treaty_commons_resource_quota_and_dispute_escrow`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
mod impl_p1;
mod impl_p2;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use vibe::Value;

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

