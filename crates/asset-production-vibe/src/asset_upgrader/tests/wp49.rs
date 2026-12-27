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
    let cooked_key = format!("textures/ktx2/{png_hex}/rgba8.ktx2");
    let ktx_entry = reader.entry(&cooked_key).expect("cooked KTX2 pyramid present");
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
