// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Volume III Pillars 13.1–13.3 (`#629–#656`, 28 morphisms):
//! Open Worlds (`[70] openworld`), Geodesy (`[10] geodesy`), and Geospatial (`[17] geospatial`).

mod geodesy_geospatial;
pub(super) mod mesh_builders;
mod mesh_builders_arch;
mod openworld;
#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use biosphere_authoring_forge::{inspect_holographic_10d_v2, Holographic10dEditLimits};
use qualia_core_db::render::assets::Mesh;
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
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key,
            kind: kind.to_string(),
            bytes,
        }),
        host.limits,
    )
}

/// Seals a genuine domain `Mesh` into a Holographic 10D v2 (`.10d`) container and
/// executes binary inspection to verify `HOLO 0x0306` presence and section integrity.
pub(super) fn commit_verified_10d(
    host: &mut AssetHost<'_>,
    mesh: Mesh,
    entity_iri: &str,
    prefix: &str,
    layer_id: f32,
) -> Result<(Value, Value, String, bool), String> {
    if mesh.positions.is_empty() || mesh.triangles.is_empty() {
        return Err(format!("refusing to seal empty mesh for '{prefix}'"));
    }
    if mesh
        .positions
        .iter()
        .any(|p| !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite())
    {
        return Err(format!("refusing to seal non-finite mesh coordinates for '{prefix}'"));
    }
    let bytes_10d = crate::workspace_bridge::wb_seal_mesh_10d(
        &mesh,
        entity_iri,
        mesh.triangles.len() as u64,
        layer_id,
    )?;
    let insp = inspect_holographic_10d_v2(&bytes_10d, Holographic10dEditLimits::default())?;
    let holo_verified =
        bytes_10d.starts_with(b"10d\0") && insp.has_holo_0x0306 && insp.section_count >= 2;
    let (handle_10d, digest_10d) = host.wb_store_binary(prefix, "10d", "10d", bytes_10d)?;
    let handle_mesh = host.workspace.insert(Artifact::Mesh(mesh), host.limits)?;
    Ok((handle_mesh, handle_10d, digest_10d, holo_verified))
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

pub(super) fn opt_i64(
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

pub(super) fn opt_f64(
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
