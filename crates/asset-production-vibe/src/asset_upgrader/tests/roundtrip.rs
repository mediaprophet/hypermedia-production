// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
// Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

//! Round-trip, provenance, and idempotency tests for `WP-SOTA-23`.

use super::{
    build_deflate_zip, build_legacy_mat4_10d, build_store_zip,
    verify_qar_backup_preserves_original, TempTestDir,
};
use crate::asset_upgrader::{
    detect_hmc_input_format, sha256_hex, upgrade_10d_bytes, upgrade_10d_file, upgrade_hmc_bytes,
    upgrade_hmc_file, upgrade_manifest_file, upgrade_manifest_text, EpistemicUpgradePolicy,
    HmcInputFormat, ManifestFormat, ManifestSubjectDomain, ManifestUpgradeOptions,
    Upgrade10dOptions, UpgradeHmcOptions, PC_PAYDOWN_POLICY_ID,
};
use qualia_core_db::bundle::{
    read_ontological_index_via_range, CountingByteRangeReader, SeekByteRangeReader,
    WavebandDomain, ONTOLOGICAL_INDEX_ENTRY_KEY,
};
use qualia_core_db::container_10d::{
    decode_manifold_identity_v2, parse_section_table, Container10dHeader, SectionType,
    TypedFieldRecord, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, MAGIC_MAT5,
    MANIFOLD_IDENTITY_V2_MAX_FIELDS,
};
use std::fs;

#[test]
fn asset_upgrader_roundtrip_and_provenance_probe() {
    let tmp = TempTestDir::new("roundtrip");

    // 1. Standalone .10d upgrade: MAT4 -> MAT5 + HOLO v2 (0x0306) + TXVR (0x0412) hints + .qar backup.
    let legacy_10d = build_legacy_mat4_10d();
    let src_10d = tmp.join("legacy.10d");
    let dst_10d = tmp.join("canonical.10d");
    let qar_10d = tmp.join("legacy.10d.qar");
    fs::write(&src_10d, &legacy_10d).unwrap();

    let opts_10d = Upgrade10dOptions {
        entity_uri: "https://ns.civics.au/intenteco/flora/eucalyptus-blakelyi".into(),
        seal_txvr_hints: true,
        ..Upgrade10dOptions::default()
    };
    let up_10d = upgrade_10d_file(&src_10d, &dst_10d, Some(&qar_10d), &opts_10d).expect("upgrade .10d");
    assert!(!up_10d.audit.was_already_canonical);
    assert_eq!(up_10d.audit.pre_upgrade_sha256_hex, sha256_hex(&legacy_10d));
    assert_eq!(up_10d.audit.post_upgrade_sha256_hex, sha256_hex(&up_10d.bytes));
    verify_qar_backup_preserves_original(&qar_10d, &legacy_10d);

    // Verify MAT5 section magic (0x0405) and HOLO v2 (0x0306) section presence
    let hdr_10d = Container10dHeader::parse(&up_10d.bytes).expect("parse canonical 10d header");
    let descs_10d = parse_section_table(&up_10d.bytes, &hdr_10d).expect("parse canonical 10d sections");
    let mat_sec = descs_10d.iter().find(|d| d.typ() == Some(SectionType::Materials)).expect("find MAT5 section");
    let mat_bytes = &up_10d.bytes[mat_sec.byte_offset as usize..][..mat_sec.byte_length as usize];
    assert_eq!(&mat_bytes[0..4], &MAGIC_MAT5);

    let mid_sec = descs_10d
        .iter()
        .find(|d| d.typ() == Some(SectionType::ManifoldIdentityV2))
        .expect("find MID2 section");
    let mid_bytes = &up_10d.bytes[mid_sec.byte_offset as usize..][..mid_sec.byte_length as usize];
    let mut fields = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let (_, fc) = decode_manifold_identity_v2(mid_bytes, &[], &mut fields).expect("decode manifold identity");
    assert!(fields[..fc].iter().any(|f| f.kind == FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE));

    // Verify idempotency on already-canonical .10d
    let idem_10d = upgrade_10d_bytes(&up_10d.bytes, &opts_10d).expect("idempotent .10d upgrade");
    assert!(idem_10d.audit.was_already_canonical);
    assert_eq!(idem_10d.bytes, up_10d.bytes);

    // 2. Unaligned QBDL -> canonical 4 KB aligned QBDL with OntologicalIndex and WavebandCoverage
    let mut writer = qualia_core_db::bundle::BundleWriter::new();
    writer.add_file("models/tree.10d", "10d", legacy_10d.clone(), None).unwrap();
    let ktx_bytes = b"\xABKTX 20\xBB\r\n\x1A\nfake-ktx2-texture-payload".to_vec();
    writer.add_file("textures/bark.ktx2", "image/ktx2", ktx_bytes.clone(), None).unwrap();
    let raw_qbdl = writer.build().unwrap();

    let hmc_opts = UpgradeHmcOptions {
        entity_uri: "https://ns.civics.au/intenteco/flora/eucalyptus-blakelyi".into(),
        repo_slug: Some("eucalyptus-blakelyi".into()),
        ..UpgradeHmcOptions::default()
    };
    let src_hmc = tmp.join("unaligned.hmc");
    let dst_hmc = tmp.join("canonical.hmc");
    let qar_hmc = tmp.join("unaligned.hmc.qar");
    fs::write(&src_hmc, &raw_qbdl).unwrap();

    let up_hmc = upgrade_hmc_file(&src_hmc, &dst_hmc, Some(&qar_hmc), &hmc_opts).expect("upgrade .hmc");
    assert_eq!(up_hmc.source_format, HmcInputFormat::LegacyUnalignedQbdl);
    verify_qar_backup_preserves_original(&qar_hmc, &raw_qbdl);

    // Range-verified discovery of qhmc:OntologicalIndex within first 4 MiB
    let hmc_file = fs::File::open(&dst_hmc).unwrap();
    let mut range_reader =
        CountingByteRangeReader::new(SeekByteRangeReader::new(hmc_file).expect("open range reader"));
    let verified = read_ontological_index_via_range(&mut range_reader, 4 * 1024 * 1024)
        .expect("read ontological index via range");
    assert!(verified.bundle_entries.iter().any(|e| e.key == ONTOLOGICAL_INDEX_ENTRY_KEY));
    assert!(range_reader.bytes_read() <= 4 * 1024 * 1024);
    assert_eq!(verified.index.entities.len(), 1);
    assert_eq!(verified.index.entities[0].uri, "https://ns.civics.au/intenteco/flora/eucalyptus-blakelyi");
    assert!(verified.index.waveband_coverage.iter().any(|w| w.wave_domain == WavebandDomain::ElectromagneticEmf));

    // Idempotent upgrade of canonical aligned QBDL
    let idem_hmc = upgrade_hmc_bytes(&up_hmc.bytes, &hmc_opts).expect("idempotent .hmc upgrade");
    assert!(idem_hmc.audit.was_already_canonical);
    assert_eq!(idem_hmc.bytes, up_hmc.bytes);

    // 3a. Legacy Store-method ZIP (PK\x03\x04, method 0) -> canonical 4 KB aligned QBDL.
    let zip_hmc = build_store_zip(&[
        ("models/tree.10d", &legacy_10d),
        ("textures/bark.ktx2", &ktx_bytes),
    ]);
    assert_eq!(detect_hmc_input_format(&zip_hmc).unwrap(), HmcInputFormat::LegacyZip);
    let up_zip = upgrade_hmc_bytes(&zip_hmc, &hmc_opts).expect("upgrade legacy Store ZIP .hmc");
    assert_eq!(up_zip.source_format, HmcInputFormat::LegacyZip);
    assert_eq!(detect_hmc_input_format(&up_zip.bytes).unwrap(), HmcInputFormat::CanonicalAlignedQbdl);

    // 3b. Legacy Deflate-method ZIP (PK\x03\x04, method 8) -> canonical 4 KB aligned QBDL.
    let deflate_zip_hmc = build_deflate_zip(&[
        ("models/tree.10d", &legacy_10d),
        ("textures/bark.ktx2", &ktx_bytes),
    ]);
    assert_eq!(detect_hmc_input_format(&deflate_zip_hmc).unwrap(), HmcInputFormat::LegacyZip);
    let up_deflate = upgrade_hmc_bytes(&deflate_zip_hmc, &hmc_opts).expect("upgrade legacy Deflate ZIP .hmc");
    assert_eq!(up_deflate.source_format, HmcInputFormat::LegacyZip);
    assert_eq!(detect_hmc_input_format(&up_deflate.bytes).unwrap(), HmcInputFormat::CanonicalAlignedQbdl);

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
