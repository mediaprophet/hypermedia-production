//! Wave 4C (`WP-40`) Tier-2 Core Ecosystem Containers & ABI Hygiene (#493–#497, #511):
//! - #493 `qualia.container.pack_and_verify_qap_package` (`.qap` `QAP\0` v1 + QECP ML-DSA-87+Ed25519)
//! - #494 `qualia.container.archive_and_prune_bitemporal_qar` (`.qar` `QAR\0` v1 + Evidence Act + Sentinel prune)
//! - #495 `qualia.network.seal_and_verify_qnf_evidence_bundle` (`.qnf` `QNFNET01` v0.1 + Who/Handle planes)
//! - #496 `qualia.container.backup_and_restore_shamir_q42j` (`.q42j` Two-Loop journal + GF(2^8) Shamir k-of-n)
//! - #497 `qualia.interchange.compile_hcf_and_yaml_ld_q42` (`.hcf` / `yaml-ld-q42` <-> CBOR-LD `0xD9 0x0501` + NQuin)
//! - #511 `qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar` (live Provider QUDT + Reversibility audit)
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod q42j_hcf_and_abi_audit;
mod qap_qar_qnf;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) const CBOR_LD_TAG: [u8; 3] = [0xD9, 0x05, 0x01];
pub(super) const SENTINEL_CEILING_BYTES: usize = 42 * 1024 * 1024; // 44,040,192 B

pub(super) fn opt_str<'a>(args: &'a Args, key: &str, default: &'a str) -> Result<&'a str, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => crate::text(v),
    }
}

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(other) => Err(format!("'{key}' must be boolean, got {other:?}")),
    }
}

pub(super) fn opt_usize(
    args: &Args,
    key: &str,
    default: usize,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let n = crate::integer(v, key)?;
            if n < min || n > max {
                return Err(format!("'{key}' ({n}) out of bounds [{min}..={max}]"));
            }
            Ok(n)
        }
    }
}

pub(super) fn opt_u64(
    args: &Args,
    key: &str,
    default: u64,
    min: u64,
    max: u64,
) -> Result<u64, String> {
    let val = match args.get(key) {
        None => default,
        Some(Value::U64(n)) => *n,
        Some(Value::I64(n)) if *n >= 0 => *n as u64,
        Some(Value::F64(f)) if f.is_finite() && *f >= 0.0 && f.fract() == 0.0 => *f as u64,
        Some(other) => return Err(format!("'{key}' must be non-negative integer, got {other:?}")),
    };
    if val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
}

pub(super) fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

pub(super) fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    hex_encode(&sha256_bytes(bytes))
}

pub(super) fn crc32c(bytes: &[u8]) -> u32 {
    qualia_core_db::q42::journal::crc32c(bytes)
}

pub(super) fn fnv1a_u64(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^ (h >> 31)
}

pub(super) fn rec(map: BTreeMap<String, Value>) -> Value {
    Value::Record(map)
}

pub(super) fn store_encoded(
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
