//! Wave 14 (Volume II Pillars 9–12, `#1,113–#1,186`, 74 morphisms, 1112 -> 1186):
//! Audio DSP/Synths/Middleware, DTP/Fonts/DataViz/UI Kits, Parametric CAD/BIM/CAE,
//! Interactive Hypermedia, Generative Conditioning & Archival Metadata Sidecars.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod audio_and_dtp;
mod cad_bim_hypermedia_ai;
#[cfg(test)]
mod tests;

use crate::{Args, AssetHost};
use vibe::Value;

impl AssetHost<'_> {
    pub(crate) fn try_invoke_vol2_wave14(
        &mut self,
        canonical_id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        if let Some(res) = self.try_invoke_w14_part1(canonical_id, args) {
            return Some(res);
        }
        self.try_invoke_w14_part2(canonical_id, args)
    }
}

pub(super) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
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
        Some(Value::U64(n)) => *n as i64,
        Some(Value::F64(x)) if x.is_finite() => *x as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if v < min || v > max {
        return Err(format!("argument '{key}'={v} out of QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

pub(super) fn opt_f64(args: &Args, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::F64(x)) => *x,
        Some(Value::I64(n)) => *n as f64,
        Some(Value::U64(n)) => *n as f64,
        Some(_) => return Err(format!("argument '{key}' must be numeric")),
    };
    if !v.is_finite() || v < min || v > max {
        return Err(format!("argument '{key}'={v} out of QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
    }
}
