//! Wave 4G (`WP-46`, `#524–#531`, `#533–#536`, 12 morphisms, 532 -> 544):
//! Full 3D Differentiable Adjoint & Blind Inverse Duals (`f*`):
//! - #524 `hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse`
//! - #525 `hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse`
//! - #526 `hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse`
//! - #527 `hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint`
//! - #528 `hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography`
//! - #529 `hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint`
//! - #530 `hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract`
//! - #531 `hypermedia.manifold.invert_procedural_grammar_and_allometry`
//! - #533 `hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume`
//! - #534 `qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics`
//! - #535 `hypermedia.kinetics.invert_motion_capture_to_pga_dynamics`
//! - #536 `hypermedia.surface.inverse_cook_material_graph_params`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod grammar_cnc_chem_material_inverse;
mod kinetics_geodesy_simp_adjoint;
mod radiance_em_acoustics_adjoint;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2};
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

pub(crate) fn build_box_mesh(hx: f32, hy: f32, hz: f32) -> Mesh {
    let positions = vec![
        [-hx, -hy, -hz],
        [hx, -hy, -hz],
        [hx, hy, -hz],
        [-hx, hy, -hz],
        [-hx, -hy, hz],
        [hx, -hy, hz],
        [hx, hy, hz],
        [-hx, hy, hz],
    ];
    let triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [2, 3, 7],
        [2, 7, 6],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
    ];
    Mesh {
        positions,
        triangles,
        min: [-hx, -hy, -hz],
        max: [hx, hy, hz],
    }
}

pub(crate) fn seal_mesh_10d_holo(
    mesh: &Mesh,
    entity_iri: &str,
    entity_count: u64,
    layer_id: f32,
) -> Result<Vec<u8>, String> {
    let base = compile_mesh_to_10d(mesh).map_err(|e| format!("10D compile failed: {e:?}"))?;
    let [cx, cy, cz] = mesh.centroid();
    upgrade_legacy_10d_to_holographic_v2(
        &base,
        entity_iri,
        entity_count.max(1),
        [0.0, layer_id, 1.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("HOLO 0x0306 upgrade failed: {e:?}"))
}
