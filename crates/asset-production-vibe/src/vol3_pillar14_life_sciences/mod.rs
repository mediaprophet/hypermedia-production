// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 7 (Volume III Pillar 14, `#691–#764`, 74 morphisms, 690 -> 764):
//! Multi-Kingdom Life Sciences, Genomics, Anatomy, Neuro, Botany, Zoology, Microbiology,
//! Biosphere, Twin, Medical, WellFair/WellFare, Agronomy, Evolution & Ergonomics.

mod biosphere_medical_wellfair_agro;
mod meshes;
mod molecular_genomics_bio_anatomy;
mod neuro_botany_zoology_micro;
#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use vibe::Value;

impl AssetHost<'_> {
    pub(crate) fn try_invoke_vol3_pillar14(&mut self, canonical_id: &str, args: &Args) -> Option<Result<Value, String>> {
        if let Some(res) = self.try_invoke_part1(canonical_id, args) {
            return Some(res);
        }
        if let Some(res) = self.try_invoke_part2(canonical_id, args) {
            return Some(res);
        }
        self.try_invoke_part3(canonical_id, args)
    }
}

pub(super) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

#[allow(dead_code)]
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

#[allow(dead_code)]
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
