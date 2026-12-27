// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Wave 8 (Volume III Pillar 15, `#765–#805`, 41 morphisms, 764 -> 805):
//! Electromagnetics, Physics, Matter, Chemistry, Quantum, Sensing, Control, Robotics & Materials.

mod em_physics_matter_chem;
mod meshes;
mod quantum_sensing_control_robotics;
#[cfg(test)]
mod tests;

use crate::{Args, AssetHost};
use vibe::Value;

impl AssetHost<'_> {
    pub(crate) fn try_invoke_vol3_pillar15(&mut self, canonical_id: &str, args: &Args) -> Option<Result<Value, String>> {
        if let Some(res) = self.try_invoke_p15_part1(canonical_id, args) {
            return Some(res);
        }
        self.try_invoke_p15_part2(canonical_id, args)
    }
}

pub(super) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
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
