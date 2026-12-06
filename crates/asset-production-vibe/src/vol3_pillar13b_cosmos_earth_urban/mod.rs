//! Wave 6B (Volume III Pillars 13.4–13.10, `#657–#690`, 34 morphisms, 656 -> 690):
//! Cosmos (`[41]`), Environment (`[54]`), Infrastructure (`[52]`), Oceanography (`[74]`),
//! Meteorology (`[75]`), Geology (`[76]`), and Urbanism (`[82]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod cosmos_env_infra;
mod ocean_meteo_geo_urban;
#[cfg(test)]
mod tests;

use crate::Args;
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
