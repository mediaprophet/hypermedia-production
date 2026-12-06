//! Wave 4E (`WP-44`, `#513–#523`, `#532`, 12 morphisms, 512 -> 524):
//! Tier-3 Container & Format Structural Inverses (`f⁻¹: B -> A`):
//! - #513 `hypermedia.locus.import_svg_to_locus_and_gradient_tree`
//! - #514 `hypermedia.manifold.decompile_10d_to_workspace_handles`
//! - #515 `hypermedia.geodesy.decompile_m64_to_heightfield_and_strata`
//! - #516 `hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles`
//! - #517 `hypermedia.acoustics.decode_qac_and_flac_to_multichannel`
//! - #518 `qualia.container.unpack_hmc_and_apply_delta`
//! - #519 `hypermedia.kinetics.import_lottie_and_retarget_vector`
//! - #520 `hypermedia.surface.decompile_materialx_and_openpbr`
//! - #521 `hypermedia.interchange.import_urdf_sdf_and_3mf`
//! - #522 `hypermedia.manifold.import_ifc4x3_bim_to_10d`
//! - #523 `hypermedia.radiance.invert_lut_and_fit_color_profile`
//! - #532 `hypermedia.discourse.decompile_docx_pptx_and_pdf_tables`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod cad_bim_robotics_and_docs_decompile;
mod core_containers_decompile;
mod vector_lottie_materialx_and_lut;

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

pub(crate) fn crc32c(bytes: &[u8]) -> u32 {
    qualia_core_db::q42::journal::crc32c(bytes)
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

pub(crate) fn get_resource_bytes<'a>(
    host: &'a AssetHost<'_>,
    args: &Args,
    key: &str,
) -> Result<Option<&'a [u8]>, String> {
    let Some(val) = args.get(key) else {
        return Ok(None);
    };
    let art = host.workspace.get(val)?;
    match art {
        Artifact::Encoded(r) => Ok(Some(&r.bytes)),
        _ => Err(format!("argument '{key}' must reference an Encoded resource handle")),
    }
}

pub(crate) fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

pub(crate) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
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
