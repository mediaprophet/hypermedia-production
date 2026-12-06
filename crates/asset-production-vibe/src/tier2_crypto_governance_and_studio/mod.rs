//! Wave 4D (`WP-43`, `#498–#510`, `#512`, 14 morphisms, 498 -> 512):
//! Tier-2 Ecosystem-Rollout Post-Quantum Cryptography, Anti-Coercion Sanctuary Vaults,
//! Ring-LWE BFV Homomorphic Circuits, Ontological Governance & Relational Directory,
//! :4242 Metering & 6 Ontological Currencies, 5-Rail Cooperative Settlement & ISO 20022,
//! Poet Thoughtware Galaxy & Q42LEX v4, WellFair Maternal-Fetal Dyad & 17-System Visible Human
//! Atlas, Consent-Gated rPPG/EVM/PAD, DOM-AX-1 Dossier, `.p64` v4 MoE/DeltaNet Cartridges,
//! Aether 256-Node Holographic HUD/Glyph Substrate, and Quarantined Colab Burst Waves.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod compute_p64_aether_hud_and_colab;
mod crypto_pq_vault_and_bfv;
mod governance_economics_and_coop;
mod wellfair_poet_and_vision;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

pub(crate) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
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

pub(crate) fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

pub(crate) fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82F6_3B78 & mask);
        }
    }
    !crc
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub(crate) fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key,
            kind: kind.to_string(),
            bytes,
        }),
        host.limits,
    )
}

pub(crate) fn map_get_opt_str(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: &str,
) -> Result<String, String> {
    match map.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

pub(crate) fn map_get_opt_i64(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: i64,
    min: i64,
    max: i64,
) -> Result<i64, String> {
    let val = match map.get(key) {
        None => default,
        Some(Value::I64(v)) => *v,
        Some(Value::F64(v)) if v.is_finite() => *v as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if val < min || val > max {
        return Err(format!(
            "argument '{key}'={val} outside valid QUDT bounds [{min}, {max}]"
        ));
    }
    Ok(val)
}

pub(crate) fn map_get_opt_f64(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: f64,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    let val = match map.get(key) {
        None => default,
        Some(Value::F64(v)) if v.is_finite() => *v,
        Some(Value::I64(v)) => *v as f64,
        Some(_) => return Err(format!("argument '{key}' must be a finite number")),
    };
    if !(min..=max).contains(&val) {
        return Err(format!(
            "argument '{key}'={val} outside valid QUDT bounds [{min}, {max}]"
        ));
    }
    Ok(val)
}

pub(crate) fn map_get_opt_bool(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: bool,
) -> Result<bool, String> {
    match map.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
    }
}

pub(crate) fn map_get_opt_i64_list(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: &[i64],
    max_len: usize,
) -> Result<Vec<i64>, String> {
    match map.get(key) {
        None => Ok(default.to_vec()),
        Some(Value::List(items)) => {
            if items.len() > max_len {
                return Err(format!(
                    "argument '{key}' length {} exceeds cap {max_len}",
                    items.len()
                ));
            }
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::I64(v) => out.push(*v),
                    Value::F64(v) if v.is_finite() => out.push(*v as i64),
                    _ => return Err(format!("argument '{key}' elements must be integers")),
                }
            }
            Ok(out)
        }
        Some(_) => Err(format!("argument '{key}' must be a list of integers")),
    }
}

pub(crate) fn map_get_opt_str_list(
    map: &BTreeMap<String, Value>,
    key: &str,
    default: &[&str],
    max_len: usize,
) -> Result<Vec<String>, String> {
    match map.get(key) {
        None => Ok(default.iter().map(|s| (*s).to_string()).collect()),
        Some(Value::List(items)) => {
            if items.len() > max_len {
                return Err(format!(
                    "argument '{key}' length {} exceeds cap {max_len}",
                    items.len()
                ));
            }
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::String(s) => out.push(s.clone()),
                    _ => return Err(format!("argument '{key}' elements must be strings")),
                }
            }
            Ok(out)
        }
        Some(_) => Err(format!("argument '{key}' must be a list of strings")),
    }
}
