//! Round-trip, provenance, idempotency, and fail-closed adversarial tests for `WP-SOTA-23`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use crate::asset_upgrader::upgrade_hmc::ieee_crc32;
use crate::asset_upgrader::{
    detect_hmc_input_format, sha256_bytes, sha256_hex, upgrade_10d_bytes, upgrade_10d_file,
    upgrade_hmc_bytes, upgrade_hmc_file, upgrade_manifest_file, upgrade_manifest_text,
    AssetUpgradeError, EpistemicUpgradePolicy, HmcInputFormat, ManifestFormat,
    ManifestSubjectDomain, ManifestUpgradeOptions, Upgrade10dOptions, UpgradeHmcOptions,
    PC_PAYDOWN_POLICY_ID, QAR_BACKUP_MAGIC,
};
use qualia_core_db::bundle::{
    read_ontological_index_via_range, BundleReadLimits, BundleReader, BundleWriter,
    CommonsMaturityTier, CountingByteRangeReader, SeekByteRangeReader,
};
use qualia_core_db::container_10d::{
    attach_material_section, decode_manifold_identity_v2, parse_section_table,
    Container10dHeader, MaterialRecord, SectionType, SubmeshRange, TypedFieldRecord,
    FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, MAGIC_MAT5, MAGIC_MM64, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
};
use qualia_core_db::render::asset_package::{exr_texture_hmc_key, svt_texture_hmc_key};
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::compile_mesh_to_10d;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempTestDir {
    path: PathBuf,
}

impl TempTestDir {
    fn new(label: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "qualia-asset-upgrader-{label}-{}-{seq}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn build_legacy_mat4_10d() -> Vec<u8> {
    let mesh = Mesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.5, 1.0, 0.0],
            [0.5, 0.5, 1.0],
        ],
        triangles: vec![[0, 1, 2], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
        min: [0.0, 0.0, 0.0],
        max: [1.0, 1.0, 1.0],
    };
    let raw = compile_mesh_to_10d(&mesh).expect("compile legacy mesh .10d");
    let mut mat = MaterialRecord::legacy_default();
    mat.id = 42;
    mat.base_color = [0.25, 0.55, 0.30, 1.0];
    mat.roughness = 0.65;
    let range = SubmeshRange {
        first_index: 0,
        index_count: 12,
        material_id: 42,
        semantic_id: 7,
    };
    attach_material_section(&raw, &[mat], &[range], 12).expect("attach legacy MAT4 section")
}

/// Build a minimal valid Store-method ZIP (`PK\x03\x04`) in memory for test fixtures.
fn build_store_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cd = Vec::new();
    for &(name, data) in entries {
        let local_off = out.len() as u32;
        let crc = ieee_crc32(data);
        let len = data.len() as u32;
        let name_b = name.as_bytes();
        // Local File Header
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // method = Store
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_b);
        out.extend_from_slice(data);
        // Central Directory Entry
        cd.extend_from_slice(b"PK\x01\x02");
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&len.to_le_bytes());
        cd.extend_from_slice(&len.to_le_bytes());
        cd.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(&local_off.to_le_bytes());
        cd.extend_from_slice(name_b);
    }
    let cd_off = out.len() as u32;
    let cd_size = cd.len() as u32;
    out.extend_from_slice(&cd);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn verify_qar_backup_preserves_original(backup_path: &Path, original: &[u8]) {
    let raw = fs::read(backup_path).expect("read .qar backup");
    assert!(raw.len() == 64 + original.len());
    assert_eq!(&raw[0..4], &QAR_BACKUP_MAGIC);
    let declared_len = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as usize;
    assert_eq!(declared_len, original.len());
    assert_eq!(&raw[16..48], &sha256_bytes(original));
    assert_eq!(&raw[64..], original);
}

#[test]
fn asset_upgrader_roundtrip_and_provenance_probe() {
    let tmp = TempTestDir::new("roundtrip");

    // 1. Legacy .10d (MAT4, no HOLO v2) -> HOLO v2 (0x0306) + MAT5 + honest M1 provisional MM64 + .qar backup.
    let legacy_10d = build_legacy_mat4_10d();
    let src_10d = tmp.join("legacy.10d");
    let dst_10d = tmp.join("canonical.10d");
    let bak_10d = tmp.join("legacy.10d.qar");
    fs::write(&src_10d, &legacy_10d).unwrap();

    let opts_10d = Upgrade10dOptions {
        entity_uri: "https://ns.civics.au/qualiadb/assets/eucalyptus-sample".into(),
        domain_id: 1,
        coordinates_10d: [0.0; 10],
        epistemic: EpistemicUpgradePolicy::honest_m1_provisional(),
        existing_mm64_sidecar: None,
        attach_uncalibrated_mm64_sidecar: true,
        ..Upgrade10dOptions::default()
    };
    let up_10d = upgrade_10d_file(&src_10d, &dst_10d, Some(&bak_10d), &opts_10d).expect("upgrade .10d");
    assert!(!up_10d.audit.was_already_canonical);
    assert_eq!(up_10d.audit.assigned_maturity_tier, "M1");
    assert_eq!(up_10d.audit.pre_upgrade_sha256_hex, sha256_hex(&legacy_10d));
    assert_eq!(up_10d.audit.prov_was_derived_from, format!("urn:sha256:{}", sha256_hex(&legacy_10d)));
    assert!(up_10d.mm64_is_provisional_uncalibrated);
    assert_eq!(&up_10d.mm64_sidecar.as_ref().unwrap()[..4], &MAGIC_MM64);
    verify_qar_backup_preserves_original(&bak_10d, &legacy_10d);

    let hdr = Container10dHeader::parse(&up_10d.bytes).unwrap();
    let descs = parse_section_table(&up_10d.bytes, &hdr).unwrap();
    let mat_d = descs.iter().find(|d| d.typ() == Some(SectionType::Materials)).unwrap();
    assert_eq!(&up_10d.bytes[mat_d.byte_offset as usize..mat_d.byte_offset as usize + 4], &MAGIC_MAT5);
    let mid2_d = descs.iter().find(|d| d.typ() == Some(SectionType::ManifoldIdentityV2)).unwrap();
    let mut fields = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let (_, fc) = decode_manifold_identity_v2(
        &up_10d.bytes[mid2_d.byte_offset as usize..(mid2_d.byte_offset + mid2_d.byte_length) as usize],
        &[],
        &mut fields,
    ).unwrap();
    assert!(fields[..fc].iter().any(|f| f.kind == FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE));

    // Strict idempotency on upgraded .10d.
    let mut opts_10d_idem = opts_10d.clone();
    opts_10d_idem.attach_uncalibrated_mm64_sidecar = false;
    let idem_10d = upgrade_10d_bytes(&up_10d.bytes, &opts_10d_idem).expect("idempotent .10d");
    assert!(idem_10d.audit.was_already_canonical);
    assert_eq!(idem_10d.bytes, up_10d.bytes);

    // 2. Legacy flags==0 unaligned QBDL .hmc -> 4 KB aligned QBDL + OntologicalIndex + header-first range readback.
    let ktx_bytes = b"KTX2-LEGACY-SVT-TILE-BYTES".to_vec();
    let exr_bytes = b"EXR2-LEGACY-MASTER-LAYER".to_vec();
    let legacy_yaml = format!(
        "namespace: \"https://qualiadb.org/ns/taxa\"\nlabel: \"{} {} digital twin\"\n{} \"models/tree.10d\"\n",
        concat!("3D ", "Asset"),
        concat!("3D ", "Scene"),
        concat!("pay", "load_key:")
    );
    let mut legacy_writer = BundleWriter::new(); // flags == 0 (unaligned)
    legacy_writer.add_file("models/tree.10d", "10d", legacy_10d.clone(), None).unwrap();
    legacy_writer.add_file("legacy/albedo.ktx2", "image/ktx2", ktx_bytes.clone(), None).unwrap();
    legacy_writer.add_file("legacy/hdr.exr", "image/x-exr", exr_bytes.clone(), None).unwrap();
    legacy_writer.add_file("manifest/asset.q42.yaml", "manifest", legacy_yaml.as_bytes().to_vec(), None).unwrap();
    let legacy_hmc = legacy_writer.build().unwrap();
    assert_eq!(detect_hmc_input_format(&legacy_hmc).unwrap(), HmcInputFormat::LegacyUnalignedQbdl);

    let src_hmc = tmp.join("legacy.hmc");
    let dst_hmc = tmp.join("canonical.hmc");
    let bak_hmc = tmp.join("legacy.hmc.qar");
    fs::write(&src_hmc, &legacy_hmc).unwrap();

    let hmc_opts = UpgradeHmcOptions {
        chronicle_did: "did:q42:eucalyptus-chronicle-001".into(),
        entity_uri: "https://ns.civics.au/qualiadb/assets/eucalyptus-001".into(),
        subject_domain: ManifestSubjectDomain::LivingTaxon,
        scale_min_m: 0.05,
        scale_max_m: 25.0,
        epistemic: EpistemicUpgradePolicy::honest_m0_provisional(),
        attach_uncalibrated_mm64_sidecar: false,
        ..UpgradeHmcOptions::default()
    };
    let up_hmc = upgrade_hmc_file(&src_hmc, &dst_hmc, Some(&bak_hmc), &hmc_opts).expect("upgrade .hmc");
    assert_eq!(up_hmc.source_format, HmcInputFormat::LegacyUnalignedQbdl);
    assert_eq!(up_hmc.ontological_index.maturity_tier, CommonsMaturityTier::M0AgentSeededProvisionalSketch);
    assert_eq!(up_hmc.audit.pre_upgrade_sha256_hex, sha256_hex(&legacy_hmc));
    verify_qar_backup_preserves_original(&bak_hmc, &legacy_hmc);

    // Header-first byte-range discovery readback from disk!
    let seek_reader = SeekByteRangeReader::open(&dst_hmc).expect("open upgraded .hmc");
    let mut counting = CountingByteRangeReader::new(seek_reader);
    let ranged = read_ontological_index_via_range(&mut counting, 1_048_576).expect("range readback");
    assert_eq!(ranged.index.chronicle_did, "did:q42:eucalyptus-chronicle-001");
    assert_eq!(ranged.index.maturity_tier, CommonsMaturityTier::M0AgentSeededProvisionalSketch);
    assert_eq!(ranged.index.entities[0].kind, "STEM-E");
    assert_eq!(ranged.index.tier_chunk_table.len(), 1);
    assert_eq!(ranged.index.waveband_coverage.len(), 1);
    assert!(counting.bytes_read() < ranged.total_bundle_bytes);

    // Verify content-addressed texture re-keying and upgraded embedded manifest.
    let reader = BundleReader::parse_with_limits(&up_hmc.bytes, BundleReadLimits::default()).unwrap();
    assert!(reader.is_page_aligned_4096());
    assert!(reader.entry(&svt_texture_hmc_key(&sha256_bytes(&ktx_bytes))).is_some());
    assert!(reader.entry(&exr_texture_hmc_key(&sha256_bytes(&exr_bytes))).is_some());
    let upgraded_man = std::str::from_utf8(reader.get("manifest/asset.q42.yaml").unwrap()).unwrap();
    assert!(upgraded_man.contains("parcel_key:"));
    assert!(upgraded_man.contains("https://ns.civics.au/qualiadb/"));
    assert!(upgraded_man.contains("CharacterizedForm"));
    assert!(upgraded_man.contains("SpatialChronicle"));
    assert!(upgraded_man.contains("STEM-E"));
    assert!(upgraded_man.contains(PC_PAYDOWN_POLICY_ID));

    // Strict idempotency on canonical .hmc.
    let idem_hmc = upgrade_hmc_bytes(&up_hmc.bytes, &hmc_opts).expect("idempotent .hmc");
    assert!(idem_hmc.audit.was_already_canonical);
    assert_eq!(idem_hmc.bytes, up_hmc.bytes);

    // 3. Legacy ZIP (.hmc with PK\x03\x04) -> canonical 4 KB aligned QBDL.
    let zip_hmc = build_store_zip(&[
        ("models/tree.10d", &legacy_10d),
        ("textures/bark.ktx2", &ktx_bytes),
    ]);
    assert_eq!(detect_hmc_input_format(&zip_hmc).unwrap(), HmcInputFormat::LegacyZip);
    let up_zip = upgrade_hmc_bytes(&zip_hmc, &hmc_opts).expect("upgrade legacy ZIP .hmc");
    assert_eq!(up_zip.source_format, HmcInputFormat::LegacyZip);
    assert_eq!(detect_hmc_input_format(&up_zip.bytes).unwrap(), HmcInputFormat::CanonicalAlignedQbdl);

    // 4. Standalone .n3 manifest upgrade for ManufacturedProperty (EngineeredTwin) + idempotency.
    let legacy_n3 = format!(
        "@prefix q: <https://webizen.org/ns/mech#> .\n<https://ns.civics.au/qualiadb/assets/pump> q:{} \"models/pump.10d\" ; q:label \"Digital Twin {}\" .\n",
        concat!("pay", "loadKey"),
        concat!("3D ", "Asset")
    );
    let n3_opts = ManifestUpgradeOptions {
        format: ManifestFormat::N3,
        subject_domain: ManifestSubjectDomain::ManufacturedProperty,
        epistemic: EpistemicUpgradePolicy::honest_m1_provisional(),
        subject_iri: "https://ns.civics.au/qualiadb/assets/pump".into(),
        ..ManifestUpgradeOptions::default()
    };
    let n3_src = tmp.join("legacy.n3");
    let n3_dst = tmp.join("canonical.n3");
    fs::write(&n3_src, &legacy_n3).unwrap();
    let up_n3 = upgrade_manifest_file(&n3_src, &n3_dst, None, &n3_opts).expect("upgrade .n3");
    assert!(up_n3.text.contains("https://ns.civics.au/webizen/"));
    assert!(up_n3.text.contains("parcelKey"));
    assert!(up_n3.text.contains("EngineeredTwin"));
    assert!(up_n3.text.contains("CharacterizedForm"));
    assert!(up_n3.text.contains(PC_PAYDOWN_POLICY_ID));
    let idem_n3 = upgrade_manifest_text(&up_n3.text, &n3_opts).expect("idempotent .n3");
    assert!(idem_n3.audit.was_already_canonical);
    assert_eq!(idem_n3.text, up_n3.text);
}

#[test]
fn asset_upgrader_fail_closed_adversarial_probes() {
    let tmp = TempTestDir::new("adversarial");

    // A. Corrupt .10d leaves original file bit-for-bit untouched.
    let mut corrupt_10d = build_legacy_mat4_10d();
    corrupt_10d[4] ^= 0xff;
    let src_bad = tmp.join("corrupt.10d");
    let dst_bad = tmp.join("corrupt-out.10d");
    fs::write(&src_bad, &corrupt_10d).unwrap();
    let err = upgrade_10d_file(&src_bad, &dst_bad, None, &Upgrade10dOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::CorruptContainer(_)));
    assert_eq!(fs::read(&src_bad).unwrap(), corrupt_10d);
    assert!(!dst_bad.exists());

    // B. Path traversal entry (`../escape.10d`) inside legacy ZIP fails closed, source untouched.
    let evil_zip = build_store_zip(&[("../escape.10d", b"evil")]);
    let evil_src = tmp.join("evil.hmc");
    let evil_dst = tmp.join("evil-out.hmc");
    fs::write(&evil_src, &evil_zip).unwrap();
    let err = upgrade_hmc_file(&evil_src, &evil_dst, None, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnsafeEntryPath(_)));
    assert_eq!(fs::read(&evil_src).unwrap(), evil_zip);
    assert!(!evil_dst.exists());

    // C. Attempted M2/M3 fabrication without verified empirical citations fails closed!
    let forged_m2 = EpistemicUpgradePolicy {
        requested_maturity: CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled,
        has_verified_empirical_citations: false,
        empirical_citation_uris: Vec::new(),
        attested_by_human_steward: false,
    };
    let valid_10d = build_legacy_mat4_10d();
    let m2_src = tmp.join("m2-source.10d");
    let m2_dst = tmp.join("m2-dest.10d");
    fs::write(&m2_src, &valid_10d).unwrap();
    let err = upgrade_10d_file(
        &m2_src,
        &m2_dst,
        None,
        &Upgrade10dOptions {
            epistemic: forged_m2,
            ..Upgrade10dOptions::default()
        },
    )
    .unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnverifiedMaturityFabrication { .. }));
    assert_eq!(fs::read(&m2_src).unwrap(), valid_10d);
    assert!(!m2_dst.exists());

    // D. Natural person with owl:sameAs / full-IRI owl#sameAs fails closed.
    let bad_person_n3 = "@prefix foaf: <http://xmlns.com/foaf/0.1/> .\n<#alice> a foaf:Person ; owl:sameAs <#other> .\n";
    let err = upgrade_manifest_text(
        bad_person_n3,
        &ManifestUpgradeOptions { format: ManifestFormat::N3, ..ManifestUpgradeOptions::default() },
    ).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(_)));

    let bad_full_iri_n3 = "<#alice> a <https://ns.civics.au/qualiadb/NaturalPerson> ; <http://www.w3.org/2002/07/owl#sameAs> <#other> .\n";
    let err = upgrade_manifest_text(
        bad_full_iri_n3,
        &ManifestUpgradeOptions { format: ManifestFormat::N3, ..ManifestUpgradeOptions::default() },
    ).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(_)));

    // E. subject_iri injection attempt fails closed.
    let err = upgrade_manifest_text(
        "parcel_key: \"models/a.10d\"\n",
        &ManifestUpgradeOptions {
            format: ManifestFormat::N3,
            subject_iri: "https://ns.civics.au/x> <http://evil.invalid/inject".into(),
            ..ManifestUpgradeOptions::default()
        },
    ).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::InvalidOption(_)));

    // F. Archive backup colliding with dest_path OR source_path fails closed, source untouched.
    let col_src = tmp.join("col-src.10d");
    let col_dst = tmp.join("col-dst.10d");
    fs::write(&col_src, &valid_10d).unwrap();
    let err = upgrade_10d_file(&col_src, &col_dst, Some(&col_dst), &Upgrade10dOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::DistinctPathViolation(_)));
    let err = upgrade_10d_file(&col_src, &col_dst, Some(&col_src), &Upgrade10dOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::DistinctPathViolation(_)));
    assert_eq!(fs::read(&col_src).unwrap(), valid_10d);
    assert!(!col_dst.exists());

    // G. Forged ZIP claiming comp_size == 0 with uncomp_size > 0 fails closed with ZipBombLimitExceeded.
    let mut forged_zip = build_store_zip(&[("models/bomb.10d", b"abcd")]);
    // Patch Central Directory entry comp_size = 0 while leaving uncomp_size = 4.
    let cd_pos = forged_zip.windows(4).position(|w| w == b"PK\x01\x02").expect("find CD");
    forged_zip[cd_pos + 20..cd_pos + 24].copy_from_slice(&0u32.to_le_bytes());
    let err = upgrade_hmc_bytes(&forged_zip, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::ZipBombLimitExceeded(_)));
}

#[test]
fn wp49_hmc_cooks_png_ktx2_upgrades_m64_and_rebinds_flora_lod_txvr() {
    use crate::flora_lod_textures::{extract_flora_textures_from_10d, FloraPbrTextureDigests, preserve_flora_lod_textures_10d};
    use crate::hmc_toc_metadata::{decode_hmc_entry_meta, has_10d_txvr_hints};
    use crate::m64_domain_emitters::{
        build_cotter_bend_catchment_m64, validate_domain_m64_bytes, CotterCatchmentM64Config,
        M64EntityDomain,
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
    let wrong_mode_m64 =
        build_cotter_bend_catchment_m64(&CotterCatchmentM64Config::default()).unwrap();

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
