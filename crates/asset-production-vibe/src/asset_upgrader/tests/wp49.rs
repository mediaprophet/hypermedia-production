// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
// Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

//! WP-49 HMC texture cooking, domain M64 upgrade, and LOD TXVR rebinding tests for `WP-SOTA-23`.

use super::build_legacy_mat4_10d;
use crate::asset_upgrader::{sha256_bytes, sha256_hex, upgrade_hmc_bytes, ManifestSubjectDomain, UpgradeHmcOptions};
use qualia_core_db::bundle::{BundleReadLimits, BundleReader, BundleWriter, CommonsMaturityTier};

#[test]
fn wp49_hmc_cooks_png_ktx2_upgrades_m64_and_rebinds_flora_lod_txvr() {
    use crate::flora_lod_textures::{extract_flora_textures_from_10d, FloraPbrTextureDigests, preserve_flora_lod_textures_10d};
    use crate::hmc_toc_metadata::{decode_hmc_entry_meta, has_10d_txvr_hints};
    use crate::m64_domain_emitters::{
        build_catchment_strata_m64_from_dem, validate_domain_m64_bytes, CotterCatchmentM64Config,
        DemRasterInput, M64EntityDomain,
    };

    // Build an 8x8 RGBA8 cutout foliage PNG (50% covered pixels with alpha=255, 50% transparent alpha=0).
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, 8, 8);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        let mut px = Vec::with_capacity(8 * 8 * 4);
        for y in 0..8 {
            for x in 0..8 {
                let alpha = if (x + y) % 2 == 0 { 255 } else { 0 };
                px.extend_from_slice(&[54, 148, 62, alpha]);
            }
        }
        w.write_image_data(&px).unwrap();
    }
    let png_sha = sha256_bytes(&png_bytes);
    let png_hex = sha256_hex(&png_bytes);

    let untextured_mesh = build_legacy_mat4_10d();
    let donor_10d = preserve_flora_lod_textures_10d(
        &untextured_mesh,
        "https://ecopunk.org/entity/taxa/eucalyptus-camaldulensis",
        &FloraPbrTextureDigests {
            foliage_albedo: png_sha,
            bark_albedo: png_sha,
            ..FloraPbrTextureDigests::default()
        },
    )
    .unwrap();
    assert!(has_10d_txvr_hints(&donor_10d));

    // Wrong-mode geological Mode 0x02 strata M64 embedded inside a flora bundle!
    let wrong_mode_m64 = build_catchment_strata_m64_from_dem(
        &CotterCatchmentM64Config::default(),
        &DemRasterInput::from_elevation_samples(
            (0..64 * 64)
                .map(|idx| 532.0 + 0.15 * (idx % 64) as f32 + 0.25 * (idx / 64) as f32)
                .collect(),
            64,
            64,
            9.375,
        )
        .expect("valid DEM"),
    )
    .unwrap();

    let mut legacy_w = BundleWriter::new().with_page_align_4096(true);
    legacy_w.add_file("outputs/eucalyptus-pbr.10d", "10d", donor_10d, None).unwrap();
    legacy_w.add_file("outputs/lods/lod1.10d", "10d", untextured_mesh, None).unwrap();
    legacy_w.add_file(format!("textures/sha256/{png_hex}"), "image/png", png_bytes, None).unwrap();
    legacy_w.add_file("outputs/eucalyptus-strata.m64", "m64", wrong_mode_m64, None).unwrap();
    legacy_w.add_file("fields/water-optics.emf", "emf", vec![0u8; 128], None).unwrap();
    let idx = qualia_core_db::bundle::OntologicalIndex::new(
        "did:q42:test:wp49",
        CommonsMaturityTier::M0AgentSeededProvisionalSketch,
    );
    legacy_w.add_ontological_index(&idx).unwrap();
    let raw_hmc = legacy_w.build().unwrap();

    let opts = UpgradeHmcOptions {
        chronicle_did: "did:q42:test:wp49".into(),
        entity_uri: "https://ecopunk.org/entity/taxa/eucalyptus-camaldulensis".into(),
        subject_domain: ManifestSubjectDomain::LivingTaxon,
        org_hint: Some("intenteco".into()),
        repo_slug: Some("eucalyptus-camaldulensis".into()),
        ..UpgradeHmcOptions::default()
    };

    let upgraded = upgrade_hmc_bytes(&raw_hmc, &opts).expect("WP-49 HMC upgrade");
    assert!(!upgraded.audit.was_already_canonical);

    let reader = BundleReader::parse_with_limits(&upgraded.bytes, BundleReadLimits::default()).unwrap();
    let cooked_key = crate::asset_upgrader::ktx2_hmc_cooker::cooked_ktx2_hmc_key(&png_hex);
    let ktx_entry = reader.entry(&cooked_key).expect("cooked KTX2 pyramid present");
    let ktx_bytes = reader.get(&cooked_key).expect("cooked KTX2 bytes");
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert_eq!(
            u32::from_le_bytes(ktx_bytes[44..48].try_into().unwrap()),
            2,
            "native cooked HMC KTX2 must use Zstd supercompression (scheme 2)"
        );
    }
    let resolved = qualia_core_db::render::asset_package::resolve_hmc_texture_resource(
        &reader,
        &png_sha,
    )
    .expect("logical texture SHA-256 must resolve via cooked KTX2");
    assert_eq!(resolved.mime_type, "image/ktx2");
    let png_hmc_key = qualia_core_db::render::asset_package::texture_hmc_key(&png_sha);
    assert!(
        reader.entry(&png_hmc_key).is_none(),
        "redundant source PNG must be stripped once cooked Zstd KTX2 is present"
    );
    let ktx_meta = decode_hmc_entry_meta(ktx_entry.meta.as_deref().unwrap()).unwrap();
    assert_eq!(ktx_meta.mip_count, Some(4)); // 8x8 -> 4x4 -> 2x2 -> 1x1
    assert_eq!(ktx_meta.mip_prefix_lengths.len(), 4);
    assert!(ktx_meta.mip_prefix_lengths[3] < ktx_meta.mip_prefix_lengths[0]);

    let lod1_bytes = reader.get("outputs/lods/lod1.10d").unwrap();
    let lod1_tex = extract_flora_textures_from_10d(lod1_bytes).expect("LOD1 rebound donor textures");
    assert_eq!(lod1_tex.foliage_albedo, png_sha);
    assert!(has_10d_txvr_hints(lod1_bytes));

    let m64_bytes = reader.get("outputs/eucalyptus-strata.m64").unwrap();
    let m64_sum = validate_domain_m64_bytes(m64_bytes, Some(M64EntityDomain::Flora))
        .expect("embedded M64 upgraded to Flora Mode 0x01");
    assert_eq!(m64_sum.chunk_record_mode, qualia_core_db::q42::m64_matter::M64_MODE_HOLO);

    let emf_meta = decode_hmc_entry_meta(
        reader.entry("fields/water-optics.emf").unwrap().meta.as_deref().unwrap(),
    )
    .unwrap();
    assert!(emf_meta.inline_envelope.is_some());

    // Second pass must be strictly idempotent!
    let second = upgrade_hmc_bytes(&upgraded.bytes, &opts).expect("idempotent second pass");
    assert!(second.audit.was_already_canonical);
}

#[test]
fn wp49_hmc_repairs_stale_ontological_index_byte_ranges_and_is_idempotent() {
    use qualia_core_db::bundle::{
        read_ontological_index_via_range, OntologicalEntityRecord, OntologicalIndex, TierChunkEntry,
    };

    let mesh_bytes = build_legacy_mat4_10d();
    let opts = UpgradeHmcOptions {
        chronicle_did: "did:q42:test:stale-index".into(),
        entity_uri: "https://ns.civics.au/qualiadb/assets/stale-index".into(),
        subject_domain: ManifestSubjectDomain::LivingTaxon,
        ..UpgradeHmcOptions::default()
    };

    // Start from a canonical bundle so all embedded .10d parcels already pass every other check.
    let mut seed_w = BundleWriter::new().with_page_align_4096(true);
    seed_w.add_file("outputs/specimen.10d", "10d", mesh_bytes, None).unwrap();
    let seed_idx = OntologicalIndex::new(
        "did:q42:test:stale-index",
        CommonsMaturityTier::M0AgentSeededProvisionalSketch,
    );
    seed_w.add_ontological_index(&seed_idx).unwrap();
    let canonical = upgrade_hmc_bytes(&seed_w.build().unwrap(), &opts).expect("canonical seed");

    // Re-seal with identical entries except a deliberately mismatched TierChunkEntry offset/length.
    let reader = BundleReader::parse_with_limits(&canonical.bytes, BundleReadLimits::default()).unwrap();
    let mut stale_w = BundleWriter::new().with_page_align_4096(true);
    for entry in reader.entries() {
        if entry.key == qualia_core_db::bundle::ONTOLOGICAL_INDEX_ENTRY_KEY {
            continue;
        }
        stale_w
            .add_file(
                entry.key.clone(),
                entry.kind.clone(),
                reader.get(&entry.key).unwrap().to_vec(),
                entry.meta.clone(),
            )
            .unwrap();
    }
    let planned = stale_w.planned_entries().unwrap();
    let target = planned.iter().find(|e| e.kind == "10d").unwrap();
    let mut stale_idx = OntologicalIndex::new(
        "did:q42:test:stale-index",
        CommonsMaturityTier::M0AgentSeededProvisionalSketch,
    );
    stale_idx.entities.push(OntologicalEntityRecord {
        uri: opts.entity_uri.clone(),
        kind: "STEM-E".into(),
        scale_min_m: 0.01,
        scale_max_m: 10.0,
        cohort_ids: Vec::new(),
    });
    stale_idx.tier_chunk_table.push(TierChunkEntry {
        uri: opts.entity_uri.clone(),
        tier: 0,
        entry_key: target.key.clone(),
        byte_offset: target.offset.saturating_add(4096),
        byte_length: target.length.saturating_add(128),
        sha256_hex: sha256_hex(reader.get(&target.key).unwrap()),
    });
    let mut stale_idx_cbor = Vec::new();
    ciborium::into_writer(&stale_idx, &mut stale_idx_cbor).unwrap();
    stale_w
        .add_file(
            qualia_core_db::bundle::ONTOLOGICAL_INDEX_ENTRY_KEY,
            "ontological_index",
            stale_idx_cbor,
            None,
        )
        .unwrap();
    let stale_hmc = stale_w.build().unwrap();

    // Confirm the fixture actually fails range verification before upgrade.
    let mut stale_slice = stale_hmc.as_slice();
    assert!(read_ontological_index_via_range(&mut stale_slice, 4 * 1024 * 1024).is_err());

    // Upgrade must repair the stale index cleanly rather than returning an error.
    let repaired = upgrade_hmc_bytes(&stale_hmc, &opts).expect("stale OntologicalIndex repaired");
    assert!(!repaired.audit.was_already_canonical);
    assert!(
        repaired
            .audit
            .transformations
            .iter()
            .any(|t| t.rule_id == "HMC-ONTOLOGICAL-INDEX-REPAIR"),
        "expected HMC-ONTOLOGICAL-INDEX-REPAIR, got {:?}",
        repaired.audit.transformations
    );
    let mut repaired_slice = repaired.bytes.as_slice();
    read_ontological_index_via_range(&mut repaired_slice, 4 * 1024 * 1024)
        .expect("repaired HMC passes range verification");

    // Second pass must be idempotent.
    let second = upgrade_hmc_bytes(&repaired.bytes, &opts).expect("idempotent second pass");
    assert!(second.audit.was_already_canonical);
}

#[test]
fn wp49_10d_repairs_swapped_mat5_flags_header_30_and_31_and_is_idempotent() {
    use crate::asset_upgrader::{upgrade_10d_bytes, Upgrade10dOptions};
    use qualia_core_db::container_10d::{
        decode_material_section_into, encode_container, material_section_counts,
        parse_mesh_header, parse_section_table, seal_whole_file_crc32c, Container10dHeader,
        MaterialRecord, SectionInput, SectionTableError, SectionType, SubmeshRange,
    };

    let seed = upgrade_10d_bytes(&build_legacy_mat4_10d(), &Upgrade10dOptions::default())
        .expect("canonical MAT5 seed")
        .bytes;

    for flag_val in [30u8, 31u8] {
        let hdr = Container10dHeader::parse(&seed).unwrap();
        let descs = parse_section_table(&seed, &hdr).unwrap();
        let mut owned_mat = Vec::new();
        for d in descs {
            if d.typ() == Some(SectionType::Materials) {
                let s = d.byte_offset as usize;
                let e = s + d.byte_length as usize;
                owned_mat = seed[s..e].to_vec();
                // Simulate Wave 5 serializer swap: bytes[8..10]=flags(30/31,0), bytes[10..12]=(model,opacity).
                owned_mat[24 + 8] = flag_val;
                owned_mat[24 + 9] = 0;
                owned_mat[24 + 10] = 0;
                owned_mat[24 + 11] = 0;
            }
        }
        let inputs: Vec<SectionInput<'_>> = descs
            .iter()
            .map(|d| {
                let payload = if d.typ() == Some(SectionType::Materials) {
                    owned_mat.as_slice()
                } else {
                    let s = d.byte_offset as usize;
                    &seed[s..s + d.byte_length as usize]
                };
                SectionInput {
                    section_type: d.typ().unwrap(),
                    alignment_tier: d.tier().unwrap(),
                    stride: d.stride,
                    element_count: d.element_count,
                    payload,
                }
            })
            .collect();
        let needed = match encode_container(&hdr, &inputs, &mut []) {
            Err(SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
            Ok(n) => n,
            Err(e) => panic!("unexpected size probe error: {e:?}"),
        };
        let mut swapped = vec![0u8; needed];
        let total = encode_container(&hdr, &inputs, &mut swapped).unwrap();
        swapped.truncate(total);
        seal_whole_file_crc32c(&mut swapped);

        let repaired = upgrade_10d_bytes(&swapped, &Upgrade10dOptions::default())
            .expect("swapped MAT5 flags repaired");
        assert!(!repaired.audit.was_already_canonical);

        let rhdr = Container10dHeader::parse(&repaired.bytes).unwrap();
        let rdescs = parse_section_table(&repaired.bytes, &rhdr).unwrap();
        let mesh_desc = rdescs
            .iter()
            .find(|d| d.typ() == Some(SectionType::QuantizedMesh))
            .unwrap();
        let (mesh_hdr, _) = parse_mesh_header(
            &repaired.bytes[mesh_desc.byte_offset as usize
                ..(mesh_desc.byte_offset + mesh_desc.byte_length) as usize],
        )
        .unwrap();
        let rmat_desc = rdescs
            .iter()
            .find(|d| d.typ() == Some(SectionType::Materials))
            .unwrap();
        let rmat = &repaired.bytes[rmat_desc.byte_offset as usize
            ..(rmat_desc.byte_offset + rmat_desc.byte_length) as usize];
        let (mc, rc) = material_section_counts(rmat).unwrap();
        let mut mats = vec![MaterialRecord::legacy_default(); mc];
        let mut ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            rc
        ];
        decode_material_section_into(rmat, mesh_hdr.triangle_count * 3, &mut mats, &mut ranges)
            .expect("repaired MAT5 decodes cleanly");
        assert!(mats[0].casts_shadow);
        assert_eq!(mats[0].double_sided, flag_val == 31);

        let second = upgrade_10d_bytes(&repaired.bytes, &Upgrade10dOptions::default())
            .expect("idempotent second pass");
        assert!(second.audit.was_already_canonical);
    }
}
