//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Deterministic unit tests for Wave 5A `SOTA-12`: Slim Wire `.10d` (`>= 70%` wire reduction,
//! `<= 15%` non-render ratio, mandatory `HOLO 0x0306`), `.10d.offline-master` +
//! `emit_open_master_manifest` round-trip, watertight `MSHL` v2, `ImpostorAtlas` v2 far LODs,
//! genuine two-tier `AREF`/`IOVR`/`INST` scenes, and `H0..H6` smallest-mip-first KTX2 pyramids.

use super::compile_10d_impostor_lod::{package_runtime_archetype_10d, RuntimeArchetypeOptions};
use super::compile_10d_slim_wire::{
    emit_open_master_manifest, has_verified_holo_0x0306, inspect_10d_wire_metrics,
    rehydrate_master_10d_from_slim_and_sidecar, split_10d_slim_wire, OpenMasterManifestInput,
    MAX_RUNTIME_NON_RENDER_RATIO, OFFLINE_MASTER_SIDECAR_SUFFIX, OPEN_MASTER_MANIFEST_SCHEMA,
};
use super::compile_10d_two_tier::{
    compile_two_tier_scene_10d, TwoTierArchetypeLeaf, TwoTierInstancePlacement,
};
use crate::surface_procedural_and_bake::svt_dag_cook::{
    cook_svt_ktx2_tier_pyramid_set, SvtPbrChannel, ALL_HARDWARE_DENSITY_TIERS,
};
use crate::surface_procedural_and_bake::svt_dag_recipe::{
    DagNodeSpec, MaterialDagRecipe, MATERIAL_DAG_SCHEMA_V1,
};
use crate::surface_procedural_and_bake::svt_ktx2::decode_and_validate_svt_ktx2;
use qualia_core_db::container_10d::{
    decode_archetype_ref_record, decode_impostor_section_v2, decode_instance_batch_into,
    decode_instance_overrides_into, parse_section_table, read_meshlet_dag_v2_section,
    Container10dHeader, ImpostorPlaneDescriptorV2, InstanceBatchRecord, SectionType,
    SsmInstanceCoeff, TypedFieldRecord, TypedPayloadResolver, FIELD_KIND_ARCHETYPE_REF,
    FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, FIELD_KIND_INSTANCE_BATCH, FIELD_KIND_INSTANCE_OVERRIDES,
    IMPOSTOR_SECTION_VERSION_V2, MANIFOLD_IDENTITY_V2_MAX_FIELDS, MAX_IMPOSTOR_PLANES_V2,
    MSHL_VERSION_V2,
};
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, decode_10d_mesh,
    upgrade_legacy_10d_to_holographic_v2, Compile10dExtras,
};
use serde_json::json;
use std::collections::BTreeMap;

fn specimen_grid_mesh(nx: usize, nz: usize, span: f32) -> Mesh {
    let mut positions = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for iz in 0..=nz {
        for ix in 0..=nx {
            let x = (ix as f32 / nx as f32 - 0.5) * span;
            let z = (iz as f32 / nz as f32 - 0.5) * span;
            let y = 0.4 * (x * 0.9).sin() * (z * 0.7).cos() + 0.5;
            let p = [x, y, z];
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
            positions.push(p);
        }
    }
    let mut triangles = Vec::with_capacity(nx * nz * 2);
    let stride = (nx + 1) as u32;
    for iz in 0..nz as u32 {
        for ix in 0..nx as u32 {
            let a = iz * stride + ix;
            let b = a + 1;
            let c = (iz + 1) * stride + ix;
            let d = c + 1;
            triangles.push([a, b, c]);
            triangles.push([b, d, c]);
        }
    }
    Mesh { positions, triangles, min, max }
}

fn compile_bloated_master_10d(mesh: &Mesh, iri: &str) -> Vec<u8> {
    let raw = compile_mesh_to_10d_with_extras_and_frames(
        mesh,
        &[],
        None,
        Compile10dExtras { topology: true, spatial_index: true },
        None,
        None,
        None,
    )
    .expect("compile bloated master with Topology + SpatialIndex");
    upgrade_legacy_10d_to_holographic_v2(
        &raw,
        iri,
        1,
        [0.0, 2.0, 3.0, 0.0, 0.5, 0.0, 0.0, 1.0, 1.0, 0.5],
    )
    .expect("seal HOLO 0x0306 on bloated master")
}

#[test]
fn sota12_slim_wire_cuts_70pct_enforces_15pct_non_render_and_roundtrips_open_master() {
    let mesh = specimen_grid_mesh(24, 24, 6.0);
    let master = compile_bloated_master_10d(&mesh, "https://ns.civics.au/taxa/macropus-giganteus");

    // Verify master actually carries heavyweight Topology + SpatialIndex sections.
    let hdr = Container10dHeader::parse(&master).unwrap();
    let descs = parse_section_table(&master, &hdr).unwrap();
    assert!(descs.iter().any(|d| d.typ() == Some(SectionType::Topology)));
    assert!(descs.iter().any(|d| d.typ() == Some(SectionType::SpatialIndex)));

    let split = split_10d_slim_wire(&master, true).expect("slim wire split");
    assert!(split.metrics.has_holo_0x0306, "runtime .10d must keep HOLO 0x0306");
    assert!(
        split.metrics.wire_reduction_ratio >= 0.70,
        "expected >= 70% wire reduction on bloated specimen, got {:.2}% ({} -> {} B)",
        split.metrics.wire_reduction_ratio * 100.0,
        split.metrics.original_bytes,
        split.metrics.runtime_bytes,
    );
    assert!(
        split.metrics.non_render_ratio <= MAX_RUNTIME_NON_RENDER_RATIO,
        "expected non_render_bytes/total_bytes <= 0.15, got {:.4}",
        split.metrics.non_render_ratio,
    );

    // Runtime container must no longer carry Topology or SpatialIndex.
    let rt_hdr = Container10dHeader::parse(&split.runtime_10d).unwrap();
    let rt_descs = parse_section_table(&split.runtime_10d, &rt_hdr).unwrap();
    assert!(!rt_descs.iter().any(|d| d.typ() == Some(SectionType::Topology)));
    assert!(!rt_descs.iter().any(|d| d.typ() == Some(SectionType::SpatialIndex)));
    assert_eq!(decode_10d_mesh(&split.runtime_10d).unwrap().triangles.len(), mesh.triangles.len());

    // Emit open-master manifest and verify round-trip rehydration from slim + sidecar.
    let manifest = emit_open_master_manifest(&OpenMasterManifestInput {
        asset_uri: "https://ns.civics.au/taxa/macropus-giganteus",
        quality_profile: "production16",
        spdx_license: "CC-BY-NC-ND-4.0",
        creator: "Timothy Charles Holborn",
        attribution_notice: "Copyright (c) 2026 Timothy Charles Holborn",
        runtime_10d_filename: "macropus-giganteus.runtime.10d",
        offline_master_filename: &format!("macropus-giganteus.10d{OFFLINE_MASTER_SIDECAR_SUFFIX}"),
        runtime_10d_bytes: &split.runtime_10d,
        offline_master_bytes: &split.offline_master_sidecar,
        open_master_bytes: &master,
        metrics: &split.metrics,
    })
    .expect("emit open master manifest");
    assert_eq!(manifest["schema"], OPEN_MASTER_MANIFEST_SCHEMA);
    assert_eq!(manifest["part_3_sealed_qualia_embodiment"]["holo_0x0306_present"], true);
    assert_eq!(manifest["part_3_sealed_qualia_embodiment"]["non_render_budget_ok"], true);

    let rehydrated =
        rehydrate_master_10d_from_slim_and_sidecar(&split.runtime_10d, &split.offline_master_sidecar)
            .expect("rehydrate master .10d");
    assert!(has_verified_holo_0x0306(&rehydrated).unwrap());
    let rh_hdr = Container10dHeader::parse(&rehydrated).unwrap();
    let rh_descs = parse_section_table(&rehydrated, &rh_hdr).unwrap();
    assert!(rh_descs.iter().any(|d| d.typ() == Some(SectionType::Topology)));
    assert!(rh_descs.iter().any(|d| d.typ() == Some(SectionType::SpatialIndex)));
    assert_eq!(rehydrated.len(), master.len());

    // Fail-closed: mismatched entity sidecar must be rejected on rehydration.
    let other_master = compile_bloated_master_10d(&mesh, "https://ns.civics.au/taxa/other-species");
    let other_split = split_10d_slim_wire(&other_master, true).unwrap();
    assert!(
        rehydrate_master_10d_from_slim_and_sidecar(&split.runtime_10d, &other_split.offline_master_sidecar)
            .is_err()
    );
}

#[test]
fn sota12_archetype_packages_watertight_mshl_v2_impostor_v2_and_two_tier_scene() {
    let mesh_a = specimen_grid_mesh(32, 32, 8.0);
    let mesh_b = specimen_grid_mesh(24, 24, 5.0);
    let master_a = compile_bloated_master_10d(&mesh_a, "https://ns.civics.au/taxa/casuarina-cunninghamiana");
    let master_b = compile_bloated_master_10d(&mesh_b, "https://ns.civics.au/taxa/eucalyptus-blakelyi");

    let pkg_a = package_runtime_archetype_10d(
        &master_a,
        &mesh_a,
        &RuntimeArchetypeOptions {
            impostor_grid_dim: 4,
            impostor_view_resolution: 8,
            enforce_non_render_cap: true,
        },
    )
    .expect("package Mode-A archetype A");
    let pkg_b = package_runtime_archetype_10d(
        &master_b,
        &mesh_b,
        &RuntimeArchetypeOptions {
            impostor_grid_dim: 4,
            impostor_view_resolution: 8,
            enforce_non_render_cap: true,
        },
    )
    .expect("package Mode-A archetype B");

    assert!(pkg_a.metrics.has_holo_0x0306);
    assert!(pkg_a.metrics.has_mshl_v2);
    assert!(pkg_a.metrics.has_impostor_atlas);
    assert_eq!(pkg_a.mshl_lod0_watertight_cracks, 0);
    assert!(pkg_a.metrics.wire_reduction_ratio >= 0.70);
    assert!(pkg_a.metrics.non_render_ratio <= MAX_RUNTIME_NON_RENDER_RATIO);

    let dag_a = read_meshlet_dag_v2_section(&pkg_a.runtime_10d).expect("decode MSHL v2");
    assert_eq!(dag_a.version, MSHL_VERSION_V2);
    assert!(dag_a.clusters.len() >= 2);

    // Verify IMPO v2 64B-aligned plane decode on runtime archetype.
    let mut s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut f = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let rt_view = TypedPayloadResolver::new(&pkg_a.runtime_10d, &[], &mut s, &mut f).unwrap();
    let impo_bytes = rt_view.section_payload(SectionType::ImpostorAtlas).expect("IMPO section");
    let mut planes = [bytemuck::Zeroable::zeroed(); MAX_IMPOSTOR_PLANES_V2];
    let (impo_hdr, plane_cnt): (_, usize) = decode_impostor_section_v2(impo_bytes, &mut planes)
        .expect("decode IMPO v2");
    assert_eq!(impo_hdr.version, IMPOSTOR_SECTION_VERSION_V2);
    assert_eq!(plane_cnt, 2);
    let _: ImpostorPlaneDescriptorV2 = planes[0];

    // Compose a genuine two-tier Mode-B scene referencing both Mode-A leaves across 16 instances.
    let leaves = [
        TwoTierArchetypeLeaf {
            leaf_key: "casuarina-cunninghamiana.runtime.10d",
            taxon_or_class_iri: "https://ns.civics.au/taxa/casuarina-cunninghamiana",
            archetype_10d_bytes: &pkg_a.runtime_10d,
        },
        TwoTierArchetypeLeaf {
            leaf_key: "eucalyptus-blakelyi.runtime.10d",
            taxon_or_class_iri: "https://ns.civics.au/taxa/eucalyptus-blakelyi",
            archetype_10d_bytes: &pkg_b.runtime_10d,
        },
    ];
    let placements: Vec<TwoTierInstancePlacement> = (0..16)
        .map(|i| TwoTierInstancePlacement {
            archetype_index: i % 2,
            entity_iri: format!("https://ns.civics.au/cotter-bend/tree/{i}"),
            position_xyz: [i as f32 * 4.5, 0.0, (i as f32 % 4.0) * 6.0],
            pga_motor: [1.0, 0.0, 0.0, 0.0, i as f32 * 2.25, 0.0, 0.0, 0.0],
            uniform_scale: 0.85 + (i as f32) * 0.03,
            age_days: 365.0 * (2.0 + (i as f32 % 5.0)),
            proc_seed: 2026_000 + i as u64,
            material_variant: (i % 3) as u16,
            ssm_coeffs: vec![SsmInstanceCoeff { mode_id: 0, sigma_weight: 0.25 }],
            physiology: None,
        })
        .collect();

    let scene = compile_two_tier_scene_10d(
        "https://ns.civics.au/cotter-bend/riparian-grove",
        1,
        &leaves,
        &placements,
    )
    .expect("compile two-tier Mode-B scene");
    assert_eq!(scene.leaf_count, 2);
    assert_eq!(scene.instance_count, 16);
    assert!(
        scene.two_tier_bytes * 10 < scene.flat_monolith_equivalent_bytes,
        "two-tier AREF/IOVR/INST scene ({} B) must be >10x smaller than flat monolith ({} B)",
        scene.two_tier_bytes,
        scene.flat_monolith_equivalent_bytes,
    );

    // Verify structural HOLO 0x0306, AREF, IOVR, INST, and absence of flattened QuantizedMesh.
    let sc_metrics = inspect_10d_wire_metrics(&scene.scene_10d).unwrap();
    assert!(sc_metrics.has_holo_0x0306);
    let mut sc_s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut sc_f = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let sc_view = TypedPayloadResolver::new(&scene.scene_10d, &[], &mut sc_s, &mut sc_f).unwrap();
    assert!(sc_view.section_payload(SectionType::QuantizedMesh).is_none());
    assert_eq!(sc_view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).count(), 16);
    assert_eq!(sc_view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).count(), 16);
    assert_eq!(sc_view.payloads_of_kind(FIELD_KIND_INSTANCE_BATCH).count(), 1);
    assert_eq!(sc_view.payloads_of_kind(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE).count(), 1);
    sc_view.validate_instance_overrides().expect("AREF/IOVR binding valid");

    let first_aref = sc_view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).next().unwrap().unwrap();
    let decoded_aref = decode_archetype_ref_record(first_aref.bytes).unwrap();
    assert_eq!(decoded_aref.archetype_digest, *blake3::hash(&pkg_a.runtime_10d).as_bytes());

    let first_iovr = sc_view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).next().unwrap().unwrap();
    let mut coeffs = [SsmInstanceCoeff::default(); 4];
    let (iovr_hdr, coeff_n) = decode_instance_overrides_into(first_iovr.bytes, &mut coeffs).unwrap();
    assert_eq!(coeff_n, 1);
    assert!((iovr_hdr.uniform_scale - 0.85).abs() < 1e-5);

    let inst_tp = sc_view.payloads_of_kind(FIELD_KIND_INSTANCE_BATCH).next().unwrap().unwrap();
    let mut inst_out = vec![InstanceBatchRecord::default(); 16];
    let (inst_hdr, inst_n) = decode_instance_batch_into(inst_tp.bytes, &mut inst_out).unwrap();
    assert_eq!(inst_hdr.instance_count, 16);
    assert_eq!(inst_n, 16);
}

#[test]
fn sota12_cook_dag_ktx2_pyramids_h0_to_h6_enforce_smallest_mip_first_order() {
    let recipe = MaterialDagRecipe {
        schema: MATERIAL_DAG_SCHEMA_V1.into(),
        seed: 42,
        normal_convention: "opengl".into(),
        udim_cols: 1,
        udim_rows: 1,
        params: BTreeMap::new(),
        nodes: vec![
            DagNodeSpec {
                id: "n".into(),
                op: "noise_perlin".into(),
                params: BTreeMap::from([("scale".into(), json!(4)), ("octaves".into(), json!(4))]),
                inputs: vec![],
            },
            DagNodeSpec {
                id: "out".into(),
                op: "output".into(),
                params: BTreeMap::from([("usage".into(), json!("albedo"))]),
                inputs: vec!["n".into()],
            },
        ],
        channel_bindings: BTreeMap::from([("albedo".into(), "out".into())]),
    };

    let cooked = cook_svt_ktx2_tier_pyramid_set(
        &recipe,
        &ALL_HARDWARE_DENSITY_TIERS,
        64,
        64,
        SvtPbrChannel::Albedo,
    )
    .expect("cook H0..H6 KTX2 pyramid set");
    assert_eq!(cooked.len(), 7);
    for (entry, &expected_tier) in cooked.iter().zip(ALL_HARDWARE_DENSITY_TIERS.iter()) {
        assert_eq!(entry.tier, expected_tier);
        assert!(entry.header.smallest_mip_first, "must be smallest-mip-first");
        assert!(entry.header.level_byte_offsets.len() == 7);
        assert!(entry.header.level_byte_offsets.windows(2).all(|w| w[0] > w[1]));
    }

    // Fail-closed: swapping level 0 and smallest mip offsets to largest-mip-first must fail.
    let mut reversed = cooked[0].bytes.clone();
    let last_lvl = (cooked[0].header.level_count - 1) as usize;
    let off0 = u64::from_le_bytes(reversed[80..88].try_into().unwrap());
    let off_last = u64::from_le_bytes(reversed[80 + last_lvl * 24..88 + last_lvl * 24].try_into().unwrap());
    reversed[80..88].copy_from_slice(&off_last.to_le_bytes());
    reversed[80 + last_lvl * 24..88 + last_lvl * 24].copy_from_slice(&off0.to_le_bytes());
    assert!(
        decode_and_validate_svt_ktx2(&reversed).is_err(),
        "largest-mip-first KTX2 must fail closed"
    );
}

#[test]
fn sota12_rehydration_restores_topology_mid2_record_and_validates_mixed_v1_v2_overrides() {
    use qualia_core_db::container_10d::{
        encode_container, encode_manifold_identity_v2, manifold_identity_v2_encoded_len,
        seal_whole_file_crc32c, AlignmentTier, PhysiologicalEmfOverride8, SectionInput,
        FIELD_KIND_SCALAR,
    };

    // 1. MINOR #2: Master with an explicit MID2 record targeting SectionType::Topology.
    let mesh = specimen_grid_mesh(24, 24, 6.0);
    let base_master = compile_bloated_master_10d(&mesh, "https://ns.civics.au/taxa/topo-mid2-test");
    let hdr = Container10dHeader::parse(&base_master).unwrap();
    let descs = parse_section_table(&base_master, &hdr).unwrap();
    let mut s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut f = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let resolver = TypedPayloadResolver::new(&base_master, &[], &mut s, &mut f).unwrap();
    let identity = *resolver.identity().unwrap();
    let topo_desc = descs.iter().find(|d| d.typ() == Some(SectionType::Topology)).unwrap();
    let max_fid = resolver.fields().iter().map(|r| r.field_id).max().unwrap_or(0);
    let topo_field = TypedFieldRecord {
        field_id: max_fid + 10,
        kind: FIELD_KIND_SCALAR,
        flags: 0,
        unit_id: 0,
        payload_section_id: SectionType::Topology as u32,
        payload_offset: 0,
        payload_length: u64::from(topo_desc.byte_length.min(32)),
    };
    let mut all_fields = resolver.fields().to_vec();
    all_fields.push(topo_field);
    let cap = manifold_identity_v2_encoded_len(all_fields.len()).unwrap();
    let mut mid2_buf = vec![0u8; cap];
    let mid2_len = encode_manifold_identity_v2(&identity, &all_fields, &mut mid2_buf).unwrap();
    mid2_buf.truncate(mid2_len);

    let mut inputs: Vec<SectionInput<'_>> = descs
        .iter()
        .filter(|d| d.typ() != Some(SectionType::ManifoldIdentityV2))
        .map(|d| SectionInput {
            section_type: d.typ().unwrap(),
            alignment_tier: d.tier().unwrap(),
            stride: d.stride,
            element_count: d.element_count,
            payload: &base_master[d.byte_offset as usize..(d.byte_offset + d.byte_length) as usize],
        })
        .collect();
    inputs.push(SectionInput {
        section_type: SectionType::ManifoldIdentityV2,
        alignment_tier: AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &mid2_buf,
    });
    let mut clean = hdr;
    clean.header_crc32c = 0;
    clean.section_table_offset = 0;
    clean.section_count = 0;
    let mut master_with_topo_mid2 = vec![0u8; base_master.len() + 512];
    let n = encode_container(&clean, &inputs, &mut master_with_topo_mid2).unwrap();
    master_with_topo_mid2.truncate(n);
    seal_whole_file_crc32c(&mut master_with_topo_mid2);

    let split = split_10d_slim_wire(&master_with_topo_mid2, true).expect("split with topo MID2");
    let mut rs = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut rf = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let rt_view = TypedPayloadResolver::new(&split.runtime_10d, &[], &mut rs, &mut rf).unwrap();
    assert!(!rt_view.fields().iter().any(|r| r.field_id == topo_field.field_id));

    let rehydrated =
        rehydrate_master_10d_from_slim_and_sidecar(&split.runtime_10d, &split.offline_master_sidecar)
            .expect("rehydrate with topo MID2");
    let mut rhs = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut rhf = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let rh_view = TypedPayloadResolver::new(&rehydrated, &[], &mut rhs, &mut rhf).unwrap();
    assert!(
        rh_view.fields().iter().any(|r| *r == topo_field),
        "rehydration must restore MID2 record targeting Topology"
    );

    // 2. MINOR #1: Mixed standard v1 + v2 physiology placements validate all overrides.
    let leaves = [TwoTierArchetypeLeaf {
        leaf_key: "eucalyptus-mixed.runtime.10d",
        taxon_or_class_iri: "https://ns.civics.au/taxa/eucalyptus-blakelyi",
        archetype_10d_bytes: &split.runtime_10d,
    }];
    let placements = vec![
        TwoTierInstancePlacement {
            archetype_index: 0,
            entity_iri: "https://ns.civics.au/cotter-bend/mixed/0".into(),
            position_xyz: [0.0, 0.0, 0.0],
            pga_motor: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            uniform_scale: 1.0,
            age_days: 365.0,
            proc_seed: 101,
            material_variant: 0,
            ssm_coeffs: vec![SsmInstanceCoeff { mode_id: 0, sigma_weight: 0.1 }],
            physiology: None,
        },
        TwoTierInstancePlacement {
            archetype_index: 0,
            entity_iri: "https://ns.civics.au/cotter-bend/mixed/1".into(),
            position_xyz: [4.0, 0.0, 1.0],
            pga_motor: [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.5, 0.0],
            uniform_scale: 1.15,
            age_days: 730.0,
            proc_seed: 102,
            material_variant: 1,
            ssm_coeffs: vec![SsmInstanceCoeff { mode_id: 0, sigma_weight: -0.2 }],
            physiology: Some(PhysiologicalEmfOverride8::neutral()),
        },
    ];
    let mixed = compile_two_tier_scene_10d(
        "https://ns.civics.au/cotter-bend/mixed-stand",
        1,
        &leaves,
        &placements,
    )
    .expect("mixed v1 + v2 physiology two-tier scene must validate all records");
    assert_eq!(mixed.instance_count, 2);
}

