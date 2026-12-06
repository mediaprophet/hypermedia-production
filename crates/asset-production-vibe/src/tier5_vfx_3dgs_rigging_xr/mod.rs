//! Wave 4I (`WP-48`, `#559–#573`, `#575`, 16 morphisms, 559 -> 575):
//! Cinema VFX, 3DGS/2DGS, Quad Remesh, DQS Rigging, Viseme/FACS, Clustered RBD, Modal/Waveguide/HRTF Audio, Variable OpenType/COLRv1, EPUB 3.3 & OpenXR 1.1:
//! - #559 `hypermedia.chronicle.solve_sfm_slam_camera_matchmove`
//! - #560 `hypermedia.radiance.key_chroma_spill_and_deep_exr_merge`
//! - #561 `hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone`
//! - #562 `hypermedia.radiance.retouch_frequency_separation_and_liquify_cage`
//! - #563 `hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker`
//! - #564 `hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats`
//! - #565 `hypermedia.radiance.denoise_oidn_svgf_aov_guided`
//! - #566 `hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg`
//! - #567 `hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary`
//! - #568 `hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs`
//! - #569 `hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue`
//! - #570 `hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular`
//! - #571 `hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm`
//! - #572 `hypermedia.glyph.compile_variable_opentype_and_colrv1_font`
//! - #573 `hypermedia.discourse.compile_epub3_accessible_media_overlay`
//! - #575 `hypermedia.live.compile_openxr_hand_eye_foveated_session`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod font_epub_openxr;
mod remesh_dqs_facs_rbd_audio;
mod vfx_inpaint_flow_3dgs_denoise;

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
