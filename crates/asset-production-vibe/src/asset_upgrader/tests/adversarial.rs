// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
// Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

//! Fail-closed adversarial, security, and integrity probes for `WP-SOTA-23`.

use super::{build_deflate_zip, build_legacy_mat4_10d, build_store_zip, TempTestDir};
use crate::asset_upgrader::{
    upgrade_10d_bytes, upgrade_10d_file, upgrade_hmc_bytes, upgrade_manifest_text,
    AssetUpgradeError, EpistemicUpgradePolicy, ManifestFormat, ManifestSubjectDomain,
    ManifestUpgradeOptions, Upgrade10dOptions, UpgradeHmcOptions,
};
use qualia_core_db::bundle::CommonsMaturityTier;
use std::fs;

#[test]
fn asset_upgrader_fail_closed_adversarial_probes() {
    let tmp = TempTestDir::new("adversarial");
    let valid_10d = build_legacy_mat4_10d();

    // A. Fabricating M2/M3 without verified empirical citations fails closed.
    let unverified_m2 = EpistemicUpgradePolicy {
        requested_maturity: CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled,
        has_verified_empirical_citations: false,
        empirical_citation_uris: Vec::new(),
        attested_by_human_steward: false,
    };
    let err = unverified_m2.validate().unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnverifiedMaturityFabrication { .. }));

    let err = upgrade_10d_bytes(
        &valid_10d,
        &Upgrade10dOptions {
            epistemic: unverified_m2,
            ..Upgrade10dOptions::default()
        },
    )
    .unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnverifiedMaturityFabrication { .. }));

    // B. Prohibited "sovereign" vocabulary in manifests fails closed.
    let prohibited_n3 = "@prefix q: <https://webizen.org/ns/mech#> .\n<urn:test> q:label \"My self-sovereign entity\" .\n";
    let n3_opts = ManifestUpgradeOptions {
        format: ManifestFormat::N3,
        subject_domain: ManifestSubjectDomain::ManufacturedProperty,
        epistemic: EpistemicUpgradePolicy::honest_m0_provisional(),
        ..ManifestUpgradeOptions::default()
    };
    let err = upgrade_manifest_text(prohibited_n3, &n3_opts).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(_)));

    // C. Path traversal attempts inside ZIP keys fail closed.
    let traversal_zip = build_store_zip(&[("../../../etc/passwd", b"root:x:0:0")]);
    let err = upgrade_hmc_bytes(&traversal_zip, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnsafeEntryPath(_)));

    let win_traversal_zip = build_store_zip(&[("..\\..\\boot.ini", b"[boot loader]")]);
    let err = upgrade_hmc_bytes(&win_traversal_zip, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnsafeEntryPath(_)));

    let abs_traversal_zip = build_store_zip(&[("/var/log/syslog", b"pwned")]);
    let err = upgrade_hmc_bytes(&abs_traversal_zip, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::UnsafeEntryPath(_)));

    // D. Truncated container fails closed.
    let truncated_10d = &valid_10d[..32];
    let err = upgrade_10d_bytes(truncated_10d, &Upgrade10dOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::CorruptContainer(_)));

    // E. Empty input fails closed.
    let err = upgrade_10d_bytes(&[], &Upgrade10dOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::EmptyInput));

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
    let cd_pos = forged_zip.windows(4).position(|w| w == b"PK\x01\x02").expect("find CD");
    forged_zip[cd_pos + 20..cd_pos + 24].copy_from_slice(&0u32.to_le_bytes());
    let err = upgrade_hmc_bytes(&forged_zip, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::ZipBombLimitExceeded(_)));

    // H. Deflate ZIP with corrupted CRC-32 fails closed with CorruptContainer.
    let mut corrupt_crc_deflate = build_deflate_zip(&[("models/tree.10d", &valid_10d)]);
    let cd_pos = corrupt_crc_deflate.windows(4).position(|w| w == b"PK\x01\x02").expect("find CD");
    corrupt_crc_deflate[cd_pos + 16] ^= 0xff;
    let err = upgrade_hmc_bytes(&corrupt_crc_deflate, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::CorruptContainer(_)));

    // I. Deflate ZIP with corrupted compressed payload fails closed with CorruptContainer.
    let mut corrupt_payload_deflate = build_deflate_zip(&[("models/tree.10d", &valid_10d)]);
    let entry_name = "models/tree.10d";
    let data_offset = 30 + entry_name.len();
    corrupt_payload_deflate[data_offset + 2] ^= 0xff;
    let err = upgrade_hmc_bytes(&corrupt_payload_deflate, &UpgradeHmcOptions::default()).unwrap_err();
    assert!(matches!(err, AssetUpgradeError::CorruptContainer(_)));
}
