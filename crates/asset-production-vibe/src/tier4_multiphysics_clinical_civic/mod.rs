//! Wave 4H (`WP-47`, `#544–#558`, 15 morphisms, 544 -> 559):
//! Production Multi-Physics, Quantum, Clinical & Civic Replacements:
//! - #544 `qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman`
//! - #545 `hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd`
//! - #546 `qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft`
//! - #547 `qualia.chemistry.step_all_atom_reactive_md_and_pme`
//! - #548 `qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound`
//! - #549 `qualia.neuro.solve_branched_hines_connectome_and_ephaptics`
//! - #550 `qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion`
//! - #551 `qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue`
//! - #552 `qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir`
//! - #553 `qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture`
//! - #554 `hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape`
//! - #555 `hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam`
//! - #556 `hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture`
//! - #557 `hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge`
//! - #558 `qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod clinical_neuro_pbpk_morpho;
mod fabrication_geodesy_infra_accessibility;
mod quantum_plasma_md_radiation;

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
