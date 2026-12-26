//! Wave 15 (`#1,187–#1,300`, 114 atomic composable morphisms):
//! De-bundled single-purpose primitives across Radiance/Codecs, Locus/Vector, Glyph/Layout/Discourse,
//! Manifold/CAD/Surface, Kinetics/Simulation, Chronicle/Broadcast, Acoustics/Audio, and
//! Geodesy/EMF/Science/Containers.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod acoustics_audio;
mod geodesy_science;
mod kinetics_chronicle;
mod locus_discourse;
mod manifold_surface;
mod radiance_codecs;
#[cfg(test)]
mod tests;

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) fn check_fields(args: &Args, allowed: &[&str]) -> Result<(), String> {
    for k in args.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("Unexpected argument '{k}'"));
        }
    }
    Ok(())
}

pub(super) fn opt_f64(args: &Args, key: &str, def: f64, lo: f64, hi: f64) -> Result<f64, String> {
    match args.get(key) {
        None => Ok(def),
        Some(v) => {
            let x = crate::num(v)?;
            if !x.is_finite() || x < lo || x > hi {
                return Err(format!("'{key}' must be finite in [{lo}, {hi}]"));
            }
            Ok(x)
        }
    }
}

pub(super) fn opt_i64(args: &Args, key: &str, def: i64, lo: i64, hi: i64) -> Result<i64, String> {
    match args.get(key) {
        None => Ok(def),
        Some(v) => {
            let x = match v {
                Value::I64(i) => *i,
                Value::U64(u) => i64::try_from(*u).map_err(|_| format!("'{key}' out of range"))?,
                _ => return Err(format!("'{key}' must be an integer")),
            };
            if x < lo || x > hi {
                return Err(format!("'{key}' must be in [{lo}, {hi}]"));
            }
            Ok(x)
        }
    }
}

pub(super) fn opt_bool(args: &Args, key: &str, def: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(def),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("'{key}' must be a boolean")),
    }
}

pub(super) fn opt_str(args: &Args, key: &str, def: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(def.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("'{key}' must be a string")),
    }
}

pub(super) fn finish(
    mut out: BTreeMap<String, Value>,
    handle: Value,
    digest: String,
) -> Result<Value, String> {
    out.insert("result_handle".into(), handle);
    out.insert("receipt_sha256".into(), Value::String(digest));
    Ok(Value::Record(out))
}

impl AssetHost<'_> {
    pub(crate) fn try_invoke_wave15(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        if let Some(r) = self.try_w15_radiance_codecs(id, args) {
            return Some(r);
        }
        if let Some(r) = self.try_w15_locus_discourse(id, args) {
            return Some(r);
        }
        if let Some(r) = self.try_w15_manifold_surface(id, args) {
            return Some(r);
        }
        if let Some(r) = self.try_w15_kinetics_chronicle(id, args) {
            return Some(r);
        }
        if let Some(r) = self.try_w15_acoustics_audio(id, args) {
            return Some(r);
        }
        self.try_w15_geodesy_science(id, args)
    }
}
