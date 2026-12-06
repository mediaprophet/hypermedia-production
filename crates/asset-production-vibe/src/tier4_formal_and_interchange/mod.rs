//! Wave 4F (`WP-45`, `#537–#543`, `#574`, 8 morphisms, 524 -> 532):
//! Tier-4 Categorical Spine, Zero-Heap Formal Kernels & Universal Scientific/CAD/EDA/Columnar Interchange:
//! - #537 `qualia.category.compute_10d_gtop_pushout_and_multiscale_kan`
//! - #538 `qualia.logic.saturate_relational_egraph_and_smt_theories`
//! - #539 `hypermedia.interchange.roundtrip_openusd_livrps_and_alembic`
//! - #540 `qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf`
//! - #541 `hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice`
//! - #542 `hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl`
//! - #543 `hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep`
//! - #574 `hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod categorical_and_smt_egraph;
mod musicxml_and_nurbs_step_ap242;
mod universal_interchange_usd_cae_eda;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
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

pub(crate) fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

pub(crate) fn opt_i64(
    args: &Args,
    key: &str,
    default: i64,
    min: i64,
    max: i64,
) -> Result<i64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::I64(n)) => *n,
        Some(Value::F64(f)) if f.is_finite() => *f as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if v < min || v > max {
        return Err(format!(
            "argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"
        ));
    }
    Ok(v)
}

pub(crate) fn opt_f64(
    args: &Args,
    key: &str,
    default: f64,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::F64(f)) if f.is_finite() => *f,
        Some(Value::I64(n)) => *n as f64,
        Some(_) => return Err(format!("argument '{key}' must be a finite number")),
    };
    if !(min..=max).contains(&v) {
        return Err(format!(
            "argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"
        ));
    }
    Ok(v)
}

pub(crate) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
    }
}
