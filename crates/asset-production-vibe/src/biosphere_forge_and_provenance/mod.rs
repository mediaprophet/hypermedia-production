//! Wave 4A adapters wiring all 24 zero-heap cross-kingdom & multi-physics modules in
//! `biosphere-authoring-forge` (#461–#474) plus `my_agents_10d_provenance` (#475).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod articulation_and_funga;
mod atmosphere_hydro_and_fire;
mod pedology_fauna_ecology_and_provenance;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use qualia_core_db::render::assets::Mesh;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

pub(super) fn opt_str<'a>(args: &'a Args, key: &str, default: &'a str) -> Result<&'a str, String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => crate::text(v),
    }
}

pub(super) fn opt_f32(
    args: &Args,
    key: &str,
    default: f32,
    min: f32,
    max: f32,
) -> Result<f32, String> {
    let val = match args.get(key) {
        None => default,
        Some(v) => crate::num(v)? as f32,
    };
    if !val.is_finite() || val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
}

pub(super) fn opt_f64(
    args: &Args,
    key: &str,
    default: f64,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    let val = match args.get(key) {
        None => default,
        Some(v) => crate::num(v)?,
    };
    if !val.is_finite() || val < min || val > max {
        return Err(format!("'{key}' ({val}) out of bounds [{min}..={max}]"));
    }
    Ok(val)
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

pub(super) fn opt_vec2_f32(args: &Args, key: &str, default: [f32; 2]) -> Result<[f32; 2], String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let a: [f64; 2] = crate::vector(v)?;
            Ok([a[0] as f32, a[1] as f32])
        }
    }
}

pub(super) fn opt_vec3_f32(args: &Args, key: &str, default: [f32; 3]) -> Result<[f32; 3], String> {
    match args.get(key) {
        None => Ok(default),
        Some(v) => {
            let a: [f64; 3] = crate::vector(v)?;
            Ok([a[0] as f32, a[1] as f32, a[2] as f32])
        }
    }
}

pub(super) fn f32_vec2(v: [f32; 2]) -> Value {
    Value::List(vec![Value::F64(f64::from(v[0])), Value::F64(f64::from(v[1]))])
}

pub(super) fn f32_vec3(v: [f32; 3]) -> Value {
    Value::List(vec![
        Value::F64(f64::from(v[0])),
        Value::F64(f64::from(v[1])),
        Value::F64(f64::from(v[2])),
    ])
}

pub(super) fn f32_slice(slice: &[f32]) -> Value {
    Value::List(slice.iter().map(|&x| Value::F64(f64::from(x))).collect())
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

pub(super) fn store_mesh(
    host: &mut AssetHost<'_>,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
) -> Result<Value, String> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &positions {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    if positions.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    let mesh = Mesh {
        positions,
        triangles,
        min,
        max,
    };
    host.workspace.insert(Artifact::Mesh(mesh), host.limits)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub(super) fn emf_cell_to_value(cell: &biosphere_authoring_forge::CuticleEmfSpectralCell) -> Value {
    rec(BTreeMap::from([
        ("e_field_xyz".into(), f32_vec3(cell.e_field_xyz)),
        ("b_field_xyz".into(), f32_vec3(cell.b_field_xyz)),
        ("poynting_flux".into(), Value::F64(f64::from(cell.poynting_flux))),
        ("wavelength_nm".into(), Value::F64(f64::from(cell.wavelength_nm))),
        ("refractive_n".into(), Value::F64(f64::from(cell.refractive_n))),
        ("extinction_k".into(), Value::F64(f64::from(cell.extinction_k))),
        ("coherence_phase".into(), Value::F64(f64::from(cell.coherence_phase))),
        ("stokes_quv".into(), f32_vec3(cell.stokes_quv)),
        ("spectral_sigma".into(), Value::F64(f64::from(cell.spectral_sigma))),
        ("linear_rgb_preview".into(), f32_vec3(cell.linear_rgb_preview)),
    ]))
}
