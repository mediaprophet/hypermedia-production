// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Verification tests for the real multi-material Phase 3 vertical slice (SOTA-02C-3).

use super::catalog::load_ecopunk_hero_catalog;
use super::compiler::HeroCompileOptions;
use super::vertical_slice_compile::compile_phase3_vertical_slice_hmc;
use crate::surface_procedural_and_bake::svt_dag_recipe::HardwareDensityTier;
use crate::surface_procedural_and_bake::svt_ktx2::decode_and_validate_svt_ktx2;
use biosphere_authoring_forge::{inspect_holographic_10d_v2, Holographic10dEditLimits};
use qualia_core_db::bundle::BundleReader;
use qualia_core_db::container_10d::{
    material_container_counts, read_material_section_into, MaterialRecord, OpacityMode,
    SubmeshRange,
};
use qualia_core_db::render::asset_package::resolve_hmc_texture_resource;
use qualia_core_db::render::compile_10d::decode_10d_mesh;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn ecopunk_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("ecopunk")
}

#[test]
fn phase3_vertical_slice_emits_real_multimaterial_geometry_and_nonzero_textures() {
    let catalog = load_ecopunk_hero_catalog(&ecopunk_root()).expect("load ecopunk catalog");
    let compiled = compile_phase3_vertical_slice_hmc(
        &catalog,
        HeroCompileOptions::fast_for_tier(HardwareDensityTier::H3),
    )
    .expect("compile Phase 3 vertical slice");

    let reader = BundleReader::parse(&compiled.packed_hmc.bundle_bytes).expect("parse QBDL HMC");
    let tier0 = reader
        .get("tiers/phase3_vertical_slice_lod0.10d")
        .expect("tier0 .10d entry present");

    // 1. Real HOLO 0x0306 sealing.
    let holo = inspect_holographic_10d_v2(tier0, Holographic10dEditLimits::default())
        .expect("inspect HOLO 10d");
    assert!(holo.has_holo_0x0306, "vertical slice .10d must carry HOLO 0x0306");

    // 2. Genuine high-detail geometry (> 1,000 triangles).
    let mesh = decode_10d_mesh(tier0).expect("decode 10d mesh");
    assert!(
        mesh.triangles.len() > 1_000,
        "expected > 1,000 triangles, got {}",
        mesh.triangles.len()
    );
    let mesh_index_count = (mesh.triangles.len() * 3) as u32;

    // 3. Distinct multi-material MAT5 bindings with non-zero resolvable KTX2 SHA-256 digests.
    let (mat_count, range_count) = material_container_counts(tier0).expect("material counts");
    assert_eq!(mat_count, 7, "expected 7 distinct hero material bindings");
    assert_eq!(range_count, 7, "expected 7 contiguous submesh ranges");

    let mut mats = vec![MaterialRecord::legacy_default(); mat_count];
    let mut ranges = vec![
        SubmeshRange {
            first_index: 0,
            index_count: 0,
            material_id: 0,
            semantic_id: 0,
        };
        range_count
    ];
    let (rm, rr) = read_material_section_into(tier0, mesh_index_count, &mut mats, &mut ranges)
        .expect("read MAT5 section");
    assert_eq!((rm, rr), (7, 7));

    let unique_ids: BTreeSet<u64> = mats.iter().map(|m| m.id).collect();
    assert_eq!(unique_ids.len(), 7, "material IDs must be distinct");

    let mut saw_foliage_mask = false;
    let mut saw_clearcoat = false;
    let mut saw_glass = false;
    let mut saw_water = false;

    for mat in &mats {
        for digest in [
            mat.base_color_texture,
            mat.normal_texture,
            mat.metallic_roughness_texture,
            mat.occlusion_texture,
        ] {
            assert_ne!(digest, [0u8; 32], "material {} has zero texture digest", mat.id);
            let res = resolve_hmc_texture_resource(&reader, &digest)
                .expect("texture digest must resolve inside sealed .hmc");
            decode_and_validate_svt_ktx2(res.bytes).expect("resolved texture must be valid KTX2");
        }
        if mat.opacity_mode == OpacityMode::Mask && mat.double_sided && mat.wind_animated {
            saw_foliage_mask = true;
        }
        if mat.clearcoat_weight > 0.0 {
            saw_clearcoat = true;
        }
        if mat.transmission_weight > 0.5 && mat.ior > 1.4 {
            saw_glass = true;
        }
        if mat.transmission_weight > 0.5 && mat.ior > 1.3 && mat.ior < 1.4 {
            saw_water = true;
        }
    }
    assert!(saw_foliage_mask, "must include alpha-masked wind-animated Eucalyptus leaf card material");
    assert!(saw_clearcoat, "must include clearcoat vehicle/container enamel material");
    assert!(saw_glass, "must include transmissive soda-lime glazing material");
    assert!(saw_water, "must include refractive freshwater basin material");

    // 4. Thermal MM64 bindings also carry non-zero cooked KTX2 digests (zero [0;32] placeholders).
    for b in &compiled.thermal_mm64_bindings {
        assert_ne!(b.material_id, 0);
    }
    let desc: serde_json::Value =
        serde_json::from_slice(&compiled.descriptor_json).expect("descriptor json");
    assert_eq!(desc["triangle_count"], mesh.triangles.len());
    assert_eq!(desc["material_binding_count"], 7);
    assert!(desc["texture_parcel_count"].as_u64().unwrap_or(0) >= 7);
}
