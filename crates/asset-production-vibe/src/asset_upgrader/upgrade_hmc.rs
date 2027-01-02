//! Deterministic, fail-closed `.hmc` Chronicle bundle upgrader (`WP-SOTA-23`).
//!
//! Detects legacy ZIP `.hmc` (`PK\x03\x04`) and legacy unaligned `QBDL` v1 (`flags == 0`)
//! bundles, extracts safely with zip-bomb and path-traversal guards, upgrades embedded `.10d`
//! (`HOLO` v2 + `MAT5`) and `.q42.yaml`/`.n3` manifests, re-keys legacy `.ktx2`/`.exr` textures
//! to `svt_texture_hmc_key`/`exr_texture_hmc_key`, emits a 4 KB page-aligned `QBDL` v1 bundle
//! with header-discoverable `qhmc:OntologicalIndex` + `WavebandCoverageDescriptor`, preserves
//! honest `M0`/`M1` provenance, and writes atomically with optional `.qar` cold-archive backup.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use crate::asset_upgrader::upgrade_10d::{upgrade_10d_bytes, Upgrade10dOptions};
use crate::asset_upgrader::upgrade_manifest::{
    upgrade_manifest_text, ManifestFormat, ManifestSubjectDomain, ManifestUpgradeOptions,
};
use crate::asset_upgrader::{
    encode_hex, is_safe_relative_entry_key, sha256_bytes, sha256_hex, write_atomic_distinct,
    write_qar_cold_archive_backup, AssetUpgradeError, EpistemicUpgradePolicy, UpgradeAuditReport,
    UpgradeTransformation, PC_PAYDOWN_POLICY_ID,
};
use qualia_core_db::bundle::{
    read_ontological_index_via_range, BundleReadLimits, BundleReader, BundleWriter,
    OntologicalEntityRecord, OntologicalIndex, TierChunkEntry, WavebandCoverageDescriptor,
    WavebandDomain, BUNDLE_MAGIC, ONTOLOGICAL_INDEX_ENTRY_KEY,
};
use qualia_core_db::render::asset_package::{exr_texture_hmc_key, svt_texture_hmc_key};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const ZIP_LOCAL_FILE_MAGIC: [u8; 4] = *b"PK\x03\x04";
const ZIP_CENTRAL_DIR_MAGIC: [u8; 4] = *b"PK\x01\x02";
const ZIP_EOCD_MAGIC: [u8; 4] = *b"PK\x05\x06";
pub const MAX_ZIP_ENTRIES: usize = 1_024;
pub const MAX_SINGLE_ENTRY_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_TOTAL_EXTRACTED_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_ZIP_COMPRESSION_RATIO: u64 = 100;
const RANGE_VERIFY_BUDGET_BYTES: u64 = 4 * 1024 * 1024;
const UPGRADE_PROVENANCE_ENTRY_KEY: &str = "manifest/upgrade_provenance.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HmcInputFormat {
    LegacyZip,
    LegacyUnalignedQbdl,
    QbdlMissingOntologicalIndex,
    CanonicalAlignedQbdl,
}

impl HmcInputFormat {
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::LegacyZip => "legacy-zip-hmc",
            Self::LegacyUnalignedQbdl => "legacy-unaligned-qbdl",
            Self::QbdlMissingOntologicalIndex => "qbdl-missing-ontological-index",
            Self::CanonicalAlignedQbdl => "canonical-aligned-qbdl",
        }
    }
}

#[derive(Clone, Debug)]
pub struct UpgradeHmcOptions {
    pub chronicle_did: String,
    pub entity_uri: String,
    pub subject_domain: ManifestSubjectDomain,
    pub scale_min_m: f64,
    pub scale_max_m: f64,
    pub epistemic: EpistemicUpgradePolicy,
    pub attach_uncalibrated_mm64_sidecar: bool,
    pub org_hint: Option<String>,
    pub repo_slug: Option<String>,
    /// Optional repo-level `manifest.q42.yaml` bytes embedded as `manifest.q42.yaml` when the `.hmc` lacks one.
    pub fallback_manifest_q42_yaml: Option<Vec<u8>>,
}

impl Default for UpgradeHmcOptions {
    fn default() -> Self {
        Self {
            chronicle_did: "did:q42:legacy-hmc-upgrade".to_string(),
            entity_uri: "https://ns.civics.au/qualiadb/assets/legacy-hmc-upgrade".to_string(),
            subject_domain: ManifestSubjectDomain::LivingTaxon,
            scale_min_m: 0.01,
            scale_max_m: 10.0,
            epistemic: EpistemicUpgradePolicy::honest_m0_provisional(),
            attach_uncalibrated_mm64_sidecar: false,
            org_hint: None,
            repo_slug: None,
            fallback_manifest_q42_yaml: None,
        }
    }
}

fn infer_m64_slug_from_key(key: &str, fallback_slug: Option<&str>) -> String {
    let fname = key.rsplit('/').next().unwrap_or(key);
    let stem = fname
        .strip_suffix(".m64")
        .or_else(|| fname.strip_suffix(".M64"))
        .unwrap_or(fname)
        .trim()
        .replace('_', "-");
    if crate::m64_domain_emitters::is_known_terrain_slug_exact(&stem) {
        return stem.to_ascii_lowercase();
    }
    let mut normalized = stem.as_str();
    for suf in [
        "-strata",
        "-holo",
        "-tissue",
        "-shell",
        "-geodetic",
        "-matter",
        "-substrate",
    ] {
        if let Some(stripped) = normalized.strip_suffix(suf) {
            if !stripped.is_empty() {
                normalized = stripped;
                break;
            }
        }
    }
    if crate::m64_domain_emitters::is_known_terrain_slug(normalized) {
        return normalized.to_ascii_lowercase();
    }
    if let Some(s) = fallback_slug.filter(|s| !s.trim().is_empty()) {
        return s.trim().replace('_', "-");
    }
    normalized.to_ascii_lowercase()
}

fn is_lod_10d_key(lower_key: &str) -> bool {
    lower_key.starts_with("lods/")
        || lower_key.contains("/lods/")
        || lower_key.ends_with("-lod0.10d")
        || lower_key.ends_with("-lod1.10d")
        || lower_key.ends_with("-aboveground-lod1.10d")
        || lower_key.ends_with("-lod2.10d")
}

fn is_aboveground_flora_lod_key(lower_key: &str) -> bool {
    is_lod_10d_key(lower_key) && !lower_key.contains("rhizosphere")
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpgradedHmcResult {
    pub source_format: HmcInputFormat,
    pub bytes: Vec<u8>,
    pub ontological_index: OntologicalIndex,
    pub pre_upgrade_sha256: [u8; 32],
    pub post_upgrade_sha256: [u8; 32],
    pub audit: UpgradeAuditReport,
}

pub fn detect_hmc_input_format(bytes: &[u8]) -> Result<HmcInputFormat, AssetUpgradeError> {
    if bytes.is_empty() { return Err(AssetUpgradeError::EmptyInput); }
    if bytes.len() >= 4 && bytes[..4] == ZIP_LOCAL_FILE_MAGIC {
        return Ok(HmcInputFormat::LegacyZip);
    }
    if bytes.len() >= 4 && bytes[..4] == BUNDLE_MAGIC {
        let reader = BundleReader::parse_with_limits(bytes, BundleReadLimits::default())
            .map_err(|e| AssetUpgradeError::CorruptContainer(format!("QBDL parse: {e}")))?;
        if !reader.is_page_aligned_4096() { return Ok(HmcInputFormat::LegacyUnalignedQbdl); }
        return Ok(if reader.entry(ONTOLOGICAL_INDEX_ENTRY_KEY).is_some() {
            HmcInputFormat::CanonicalAlignedQbdl
        } else {
            HmcInputFormat::QbdlMissingOntologicalIndex
        });
    }
    Err(AssetUpgradeError::UnsupportedFormat("unrecognized .hmc magic (expected PK\\x03\\x04 or QBDL)".into()))
}

fn read_u16_le(bytes: &[u8], off: usize) -> Result<u16, AssetUpgradeError> {
    let s = bytes.get(off..off + 2).ok_or_else(|| AssetUpgradeError::CorruptContainer("truncated ZIP u16".into()))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Result<u32, AssetUpgradeError> {
    let s = bytes.get(off..off + 4).ok_or_else(|| AssetUpgradeError::CorruptContainer("truncated ZIP u32".into()))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

pub(crate) fn ieee_crc32(data: &[u8]) -> u32 {
    let mut h = crc32fast::Hasher::new();
    h.update(data);
    h.finalize()
}

fn checked_zip_add(base: usize, delta: usize, label: &str) -> Result<usize, AssetUpgradeError> {
    base.checked_add(delta)
        .ok_or_else(|| AssetUpgradeError::CorruptContainer(format!("ZIP offset overflow: {label}")))
}

fn extract_legacy_zip_bounded(bytes: &[u8]) -> Result<Vec<(String, String, Vec<u8>, Option<Vec<u8>>)>, AssetUpgradeError> {
    if bytes.len() < 22 { return Err(AssetUpgradeError::CorruptContainer("ZIP too short".into())); }
    let search_start = bytes.len().saturating_sub(65_557);
    let eocd = (search_start..=bytes.len() - 22)
        .rev()
        .find(|&p| {
            bytes[p..p + 4] == ZIP_EOCD_MAGIC
                && read_u16_le(bytes, p + 20)
                    .ok()
                    .and_then(|c| p.checked_add(22)?.checked_add(usize::from(c)))
                    == Some(bytes.len())
        })
        .ok_or_else(|| AssetUpgradeError::CorruptContainer("ZIP EOCD missing".into()))?;
    if read_u16_le(bytes, eocd + 4)? != 0 || read_u16_le(bytes, eocd + 6)? != 0 {
        return Err(AssetUpgradeError::UnsupportedFormat("multi-disk ZIP unsupported".into()));
    }
    let (disk_n, entry_count) = (usize::from(read_u16_le(bytes, eocd + 8)?), usize::from(read_u16_le(bytes, eocd + 10)?));
    if entry_count == 0 || disk_n != entry_count {
        return Err(AssetUpgradeError::CorruptContainer("ZIP entry count invalid".into()));
    }
    if entry_count > MAX_ZIP_ENTRIES {
        return Err(AssetUpgradeError::ZipBombLimitExceeded(format!("ZIP entry count {entry_count} > {MAX_ZIP_ENTRIES}")));
    }
    let (cd_size, cd_offset) = (read_u32_le(bytes, eocd + 12)? as usize, read_u32_le(bytes, eocd + 16)? as usize);
    let cd_end = cd_offset.checked_add(cd_size).filter(|&e| e <= eocd)
        .ok_or_else(|| AssetUpgradeError::CorruptContainer("ZIP central directory out of bounds".into()))?;

    let (mut out, mut seen) = (Vec::with_capacity(entry_count), BTreeMap::<String, ()>::new());
    let (mut cursor, mut total_uncomp) = (cd_offset, 0usize);

    for _ in 0..entry_count {
        let name_start = checked_zip_add(cursor, 46, "cd header")?;
        if name_start > cd_end || bytes[cursor..cursor + 4] != ZIP_CENTRAL_DIR_MAGIC {
            return Err(AssetUpgradeError::CorruptContainer("invalid ZIP central dir entry".into()));
        }
        let method = read_u16_le(bytes, cursor + 10)?;
        let expected_crc = read_u32_le(bytes, cursor + 16)?;
        let comp_size = read_u32_le(bytes, cursor + 20)? as usize;
        let uncomp_size = read_u32_le(bytes, cursor + 24)? as usize;
        let name_len = usize::from(read_u16_le(bytes, cursor + 28)?);
        let extra_len = usize::from(read_u16_le(bytes, cursor + 30)?);
        let comment_len = usize::from(read_u16_le(bytes, cursor + 32)?);
        let local_off = read_u32_le(bytes, cursor + 42)? as usize;

        let name_end = checked_zip_add(name_start, name_len, "cd name")?;
        let extra_end = checked_zip_add(name_end, extra_len, "cd extra")?;
        cursor = checked_zip_add(extra_end, comment_len, "cd comment")?;
        if cursor > cd_end { return Err(AssetUpgradeError::CorruptContainer("ZIP metadata truncated".into())); }

        let raw_name = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| AssetUpgradeError::UnsafeEntryPath("non-UTF-8 ZIP entry name".into()))?;
        if raw_name.ends_with('/') && uncomp_size == 0 {
            if !is_safe_relative_entry_key(raw_name.trim_end_matches('/')) {
                return Err(AssetUpgradeError::UnsafeEntryPath(raw_name.to_string()));
            }
            continue;
        }
        if !is_safe_relative_entry_key(raw_name) { return Err(AssetUpgradeError::UnsafeEntryPath(raw_name.to_string())); }
        if seen.insert(raw_name.to_string(), ()).is_some() {
            return Err(AssetUpgradeError::CorruptContainer(format!("duplicate ZIP entry '{raw_name}'")));
        }
        if (comp_size == 0 && uncomp_size > 0)
            || uncomp_size > MAX_SINGLE_ENTRY_BYTES
            || (comp_size > 0 && (uncomp_size as u64) > (comp_size as u64).saturating_mul(MAX_ZIP_COMPRESSION_RATIO))
        {
            return Err(AssetUpgradeError::ZipBombLimitExceeded(format!("ZIP bomb guard rejected '{raw_name}'")));
        }
        total_uncomp = total_uncomp.checked_add(uncomp_size).filter(|&t| t <= MAX_TOTAL_EXTRACTED_BYTES)
            .ok_or_else(|| AssetUpgradeError::ZipBombLimitExceeded("ZIP aggregate limit exceeded".into()))?;

        let lf_name_start = checked_zip_add(local_off, 30, "local header")?;
        if lf_name_start > cd_offset || bytes[local_off..local_off + 4] != ZIP_LOCAL_FILE_MAGIC {
            return Err(AssetUpgradeError::CorruptContainer("invalid ZIP local header".into()));
        }
        let lf_name_len = usize::from(read_u16_le(bytes, local_off + 26)?);
        let lf_extra_len = usize::from(read_u16_le(bytes, local_off + 28)?);
        let lf_name_end = checked_zip_add(lf_name_start, lf_name_len, "local name")?;
        if lf_name_end > cd_offset || bytes[lf_name_start..lf_name_end] != *raw_name.as_bytes() {
            return Err(AssetUpgradeError::CorruptContainer("ZIP local/central filename mismatch".into()));
        }
        let data_start = checked_zip_add(lf_name_end, lf_extra_len, "local extra")?;
        let data_end = checked_zip_add(data_start, comp_size, "local data")?;
        if data_end > cd_offset {
            return Err(AssetUpgradeError::CorruptContainer("ZIP local data out of bounds".into()));
        }
        let comp_slice = &bytes[data_start..data_end];
        let extracted = match method {
            0 if comp_slice.len() == uncomp_size => comp_slice.to_vec(),
            0 => return Err(AssetUpgradeError::CorruptContainer("ZIP store length mismatch".into())),
            8 => {
                use std::io::Read;
                let mut decoder = flate2::read::DeflateDecoder::new(comp_slice);
                let mut decomp = Vec::with_capacity(uncomp_size.min(1024 * 1024));
                decoder
                    .by_ref()
                    .take((uncomp_size as u64).saturating_add(1))
                    .read_to_end(&mut decomp)
                    .map_err(|e| {
                        AssetUpgradeError::CorruptContainer(format!(
                            "ZIP Deflate decompression failed on '{raw_name}': {e}"
                        ))
                    })?;
                if decomp.len() != uncomp_size {
                    return Err(AssetUpgradeError::CorruptContainer(format!(
                        "ZIP Deflate length mismatch on '{raw_name}': expected {uncomp_size}, got {}",
                        decomp.len()
                    )));
                }
                decomp
            }
            other => return Err(AssetUpgradeError::UnsupportedFormat(format!(
                "unsupported ZIP compression method {other} (store method 0 and deflate method 8 supported)"
            ))),
        };
        if ieee_crc32(&extracted) != expected_crc {
            return Err(AssetUpgradeError::CorruptContainer(format!("ZIP CRC-32 mismatch on '{raw_name}'")));
        }
        out.push((raw_name.to_string(), infer_entry_kind(raw_name).to_string(), extracted, None));
    }
    if cursor != cd_end { return Err(AssetUpgradeError::CorruptContainer("ZIP trailing central directory bytes".into())); }
    if out.is_empty() { return Err(AssetUpgradeError::EmptyInput); }
    Ok(out)
}

fn infer_entry_kind(key: &str) -> &'static str {
    let l = key.to_ascii_lowercase();
    if l.ends_with(".10d") { "10d" }
    else if l.ends_with(".ktx2") { "image/ktx2" }
    else if l.ends_with(".exr") { "image/x-exr" }
    else if l.ends_with(".q42.yaml") || l.ends_with(".yaml") { "manifest" }
    else if l.ends_with(".n3") { "n3" }
    else if l.ends_with(".mm64") { "mm64" }
    else { "parcel" }
}

fn strip_10d_suffix_ci(key: &str) -> &str {
    if key.len() >= 4 && key[key.len() - 4..].eq_ignore_ascii_case(".10d") {
        &key[..key.len() - 4]
    } else {
        key
    }
}

fn extract_qbdl_entries(bytes: &[u8]) -> Result<Vec<(String, String, Vec<u8>, Option<Vec<u8>>)>, AssetUpgradeError> {
    let reader = BundleReader::parse_with_limits(bytes, BundleReadLimits::default())
        .map_err(|e| AssetUpgradeError::CorruptContainer(format!("QBDL parse: {e}")))?;
    let mut out = Vec::with_capacity(reader.entries().len());
    for entry in reader.entries() {
        if !is_safe_relative_entry_key(&entry.key) { return Err(AssetUpgradeError::UnsafeEntryPath(entry.key.clone())); }
        if !reader.verify_entry(&entry.key) {
            return Err(AssetUpgradeError::CorruptContainer(format!("QBDL SHA-256 mismatch on '{}'", entry.key)));
        }
        let slice = reader.get(&entry.key)
            .ok_or_else(|| AssetUpgradeError::CorruptContainer(format!("missing QBDL entry '{}'", entry.key)))?;
        out.push((entry.key.clone(), entry.kind.clone(), slice.to_vec(), entry.meta.clone()));
    }
    Ok(out)
}

pub fn upgrade_hmc_bytes(input: &[u8], opts: &UpgradeHmcOptions) -> Result<UpgradedHmcResult, AssetUpgradeError> {
    opts.epistemic.validate()?;
    if !opts.chronicle_did.starts_with("did:q42:") || opts.chronicle_did.len() <= 8
        || opts.chronicle_did.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(AssetUpgradeError::InvalidOption("invalid chronicle_did".into()));
    }
    if !opts.scale_min_m.is_finite() || !opts.scale_max_m.is_finite() || opts.scale_min_m <= 0.0 || opts.scale_max_m < opts.scale_min_m {
        return Err(AssetUpgradeError::InvalidOption("invalid scale range".into()));
    }

    let (pre_sha, pre_hex) = (sha256_bytes(input), sha256_hex(input));
    let source_format = detect_hmc_input_format(input)?;
    let raw_entries = match source_format {
        HmcInputFormat::LegacyZip => extract_legacy_zip_bounded(input)?,
        _ => extract_qbdl_entries(input)?,
    };

    let existing_mm64: BTreeMap<String, Vec<u8>> = raw_entries
        .iter()
        .filter(|(k, kind, _, _)| kind == "mm64" || k.to_ascii_lowercase().ends_with(".mm64"))
        .map(|(k, _, b, _)| (k.clone(), b.clone()))
        .collect();

    let org_effective = opts.org_hint.as_deref().unwrap_or(match opts.subject_domain {
        ManifestSubjectDomain::LivingTaxon => "intenteco",
        ManifestSubjectDomain::ManufacturedProperty => "qualia-poiesis",
    });
    let hmc_entity_domain = crate::m64_domain_emitters::classify_m64_entity_domain(
        Some(org_effective),
        opts.repo_slug.as_deref(),
        None,
        None,
    )
    .ok();
    let is_flora_hmc =
        hmc_entity_domain == Some(crate::m64_domain_emitters::M64EntityDomain::Flora);
    let strip_static_skeleton = crate::m64_domain_emitters::is_static_skeleton_free_domain_or_slug(
        hmc_entity_domain,
        opts.repo_slug.as_deref(),
    );

    // Pre-scan primary embedded .10d parcels for donor flora textures & mesh AABB bounds.
    let mut hmc_flora_donor = crate::flora_lod_textures::FloraPbrTextureDigests::default();
    let mut aabb_min = [-0.6f32, 0.0, -0.6];
    let mut aabb_max = [0.6f32, 2.0, 0.6];
    let mut have_aabb = false;
    for (k, kind, b, _) in &raw_entries {
        let lk = k.to_ascii_lowercase();
        if kind == "10d" || lk.ends_with(".10d") {
            if !have_aabb && !is_lod_10d_key(&lk) {
                if let Ok(m) = qualia_core_db::render::compile_10d::decode_10d_mesh(b) {
                    aabb_min = m.min;
                    aabb_max = m.max;
                    have_aabb = true;
                }
            }
            if is_flora_hmc && !is_lod_10d_key(&lk) {
                if let Some(donors) = crate::flora_lod_textures::extract_flora_textures_from_10d(b) {
                    hmc_flora_donor.merge_missing_from(&donors);
                }
            }
        }
    }

    let mut referenced_mat_digests = BTreeMap::new();
    let mut m64_keys_pending: Vec<String> = Vec::new();
    let mut staged: BTreeMap<String, (String, Vec<u8>, Option<Vec<u8>>)> = BTreeMap::new();
    let (
        mut transforms,
        mut up_10d,
        mut up_mm64,
        mut rekey_tex,
        mut up_man,
        mut up_toc_meta,
        mut up_m64,
        mut cooked_ktx2,
    ) = (Vec::new(), 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);

    for (key, kind, bytes, existing_meta) in raw_entries {
        if key == ONTOLOGICAL_INDEX_ENTRY_KEY || key == UPGRADE_PROVENANCE_ENTRY_KEY { continue; }
        let lower = key.to_ascii_lowercase();
        if kind == "10d" || lower.ends_with(".10d") {
            let donor_for_lod = (is_flora_hmc
                && is_aboveground_flora_lod_key(&lower)
                && hmc_flora_donor.has_any())
            .then_some(hmc_flora_donor);
            let res = upgrade_10d_bytes(&bytes, &Upgrade10dOptions {
                entity_uri: opts.entity_uri.clone(),
                domain_id: u64::from(opts.subject_domain == ManifestSubjectDomain::LivingTaxon),
                coordinates_10d: [0.0; 10],
                epistemic: opts.epistemic.clone(),
                existing_mm64_sidecar: None,
                attach_uncalibrated_mm64_sidecar: opts.attach_uncalibrated_mm64_sidecar,
                donor_flora_textures: donor_for_lod,
                seal_txvr_hints: true,
                strip_skeletal_animation: strip_static_skeleton,
                strip_offline_authoring_sections: true,
            })?;
            if !res.audit.was_already_canonical { up_10d += 1; }
            crate::asset_upgrader::ktx2_hmc_cooker::collect_10d_material_texture_semantics(
                &res.bytes,
                &mut referenced_mat_digests,
            );
            if let Some(mm64) = res.mm64_sidecar {
                let stem = strip_10d_suffix_ci(&key).replace('/', "_");
                let mm64_key = format!("materials/mm64/{stem}.mm64");
                if existing_mm64.get(&mm64_key).is_none_or(|existing| existing != &mm64) {
                    up_mm64 += 1;
                }
                staged.insert(mm64_key, ("mm64".into(), mm64, None));
            }
            let enriched_meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
                existing_meta.as_deref(),
                &key,
                "10d",
                &res.bytes,
                None,
            )
            .map_err(AssetUpgradeError::BundleError)?;
            staged.insert(key, ("10d".into(), res.bytes, enriched_meta));
        } else if lower.ends_with(".ktx2") || kind == "image/ktx2" {
            let ck = if crate::asset_upgrader::ktx2_hmc_cooker::is_canonical_hmc_ktx2_key(&key) {
                key.clone()
            } else {
                svt_texture_hmc_key(&sha256_bytes(&bytes))
            };
            if ck != key { rekey_tex += 1; }
            let enriched_meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
                existing_meta.as_deref(),
                &ck,
                "image/ktx2",
                &bytes,
                None,
            )
            .map_err(AssetUpgradeError::BundleError)?;
            if enriched_meta != existing_meta && crate::hmc_toc_metadata::compute_ktx2_mip_prefixes(&bytes).is_ok() {
                up_toc_meta += 1;
            }
            staged.insert(ck, ("image/ktx2".into(), bytes, enriched_meta));
        } else if lower.ends_with(".exr") || kind == "image/x-exr" {
            let ck = exr_texture_hmc_key(&sha256_bytes(&bytes));
            if ck != key { rekey_tex += 1; }
            staged.insert(ck, ("image/x-exr".into(), bytes, existing_meta));
        } else if lower.ends_with(".emf") || kind == "emf" {
            let enriched_meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
                existing_meta.as_deref(),
                &key,
                &kind,
                &bytes,
                None,
            )
            .map_err(AssetUpgradeError::BundleError)?;
            if enriched_meta != existing_meta {
                up_toc_meta += 1;
            }
            staged.insert(key, (kind, bytes, enriched_meta));
        } else if lower.ends_with(".m64") || kind == "m64" {
            m64_keys_pending.push(key.clone());
            staged.insert(key, ("m64".into(), bytes, existing_meta));
        } else if let Some(fmt) = ManifestFormat::from_path(Path::new(&key)) {
            let text = String::from_utf8(bytes).map_err(|e| AssetUpgradeError::CorruptContainer(format!("UTF-8 '{key}': {e}")))?;
            let mres = upgrade_manifest_text(&text, &ManifestUpgradeOptions {
                format: fmt, subject_domain: opts.subject_domain, epistemic: opts.epistemic.clone(),
                subject_iri: opts.entity_uri.clone(), ..ManifestUpgradeOptions::default()
            })?;
            if !mres.audit.was_already_canonical { up_man += 1; }
            staged.insert(key, (kind, mres.text.into_bytes(), existing_meta));
        } else {
            staged.entry(key).or_insert((kind, bytes, existing_meta));
        }
    }

    // Upgrade any embedded .m64 parcel that fails domain-authentic M64Reader validation.
    for m64_key in m64_keys_pending {
        if let Some((_, m64_bytes, _)) = staged.get_mut(&m64_key) {
            let slug_guess = infer_m64_slug_from_key(&m64_key, opts.repo_slug.as_deref());
            let expected_dom = crate::m64_domain_emitters::classify_m64_entity_domain(
                Some(org_effective),
                Some(&slug_guess),
                None,
                None,
            )
            .map_err(AssetUpgradeError::BundleError)?;
            if crate::m64_domain_emitters::validate_domain_m64_bytes(m64_bytes, Some(expected_dom))
                .is_err()
            {
                let rebuilt = crate::m64_domain_emitters::regenerate_domain_m64_bytes(
                    expected_dom,
                    &slug_guess,
                    Some(org_effective),
                    aabb_min,
                    aabb_max,
                )
                .map_err(AssetUpgradeError::BundleError)?;
                *m64_bytes = rebuilt;
                up_m64 += 1;
            }
        }
    }

    // Cook embedded PNG/JPEG textures lacking a corresponding KTX2 mip-pyramid entry.
    let mut existing_logical_ktx2 = std::collections::BTreeSet::new();
    for (k, (kind, _, meta)) in &staged {
        if kind == "image/ktx2" || k.to_ascii_lowercase().ends_with(".ktx2") {
            if let Some(raw_m) = meta.as_deref() {
                if let Ok(decoded) = crate::hmc_toc_metadata::decode_hmc_entry_meta(raw_m) {
                    if let Some(lid) = decoded.logical_texture_id {
                        existing_logical_ktx2.insert(lid);
                    }
                }
            }
        }
    }
    let mut newly_cooked: Vec<(String, Vec<u8>, Option<Vec<u8>>)> = Vec::new();
    let mut superseded_raster_keys: Vec<String> = Vec::new();
    for (k, (kind, bytes, _)) in &staged {
        let sha = sha256_bytes(bytes);
        if !crate::asset_upgrader::ktx2_hmc_cooker::is_cookable_raster_entry(
            k,
            kind,
            &sha,
            &referenced_mat_digests,
        ) {
            continue;
        }
        let logical_hex = encode_hex(&sha);
        let ktx2_key = crate::asset_upgrader::ktx2_hmc_cooker::cooked_ktx2_hmc_key(&logical_hex);
        let ktx2_zstd_key = format!("textures/ktx2/{logical_hex}/zstd.ktx2");
        let ktx2_rgba8_key = format!("textures/ktx2/{logical_hex}/rgba8.ktx2");
        let has_existing_ktx2 = staged.contains_key(&ktx2_key)
            || staged.contains_key(&ktx2_zstd_key)
            || staged.contains_key(&ktx2_rgba8_key)
            || existing_logical_ktx2.contains(&logical_hex);
        if has_existing_ktx2 {
            superseded_raster_keys.push(k.clone());
            continue;
        }
        let sem = referenced_mat_digests.get(&sha).copied();
        if let Ok(ktx2_bytes) =
            crate::asset_upgrader::ktx2_hmc_cooker::cook_png_or_jpeg_to_ktx2_pyramid(
                k,
                kind,
                bytes,
                &sha,
                &logical_hex,
                sem,
            )
        {
            let ktx2_meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
                None,
                &ktx2_key,
                "image/ktx2",
                &ktx2_bytes,
                None,
            )
            .map_err(AssetUpgradeError::BundleError)?;
            existing_logical_ktx2.insert(logical_hex);
            newly_cooked.push((ktx2_key, ktx2_bytes, ktx2_meta));
            superseded_raster_keys.push(k.clone());
        }
    }
    let stripped_rasters = superseded_raster_keys.len();
    for (ktx2_key, ktx2_bytes, ktx2_meta) in newly_cooked {
        staged.insert(ktx2_key, ("image/ktx2".into(), ktx2_bytes, ktx2_meta));
        cooked_ktx2 += 1;
    }
    for old_key in superseded_raster_keys {
        staged.remove(&old_key);
    }

    // Ensure an `.hmc` carries a `manifest.q42.yaml` entry for ShEx `qdb:infosphereContextLayers`.
    let has_manifest_q42 = staged.keys().any(|k| {
        let l = k.to_ascii_lowercase();
        l.ends_with(".q42.yaml") || l.ends_with(".q42.yml")
    });
    if !has_manifest_q42 {
        if let Some(ref raw_man) = opts.fallback_manifest_q42_yaml {
            if let Ok(text) = std::str::from_utf8(raw_man) {
                let upgraded_text = upgrade_manifest_text(
                    text,
                    &ManifestUpgradeOptions {
                        format: ManifestFormat::Q42Yaml,
                        subject_domain: opts.subject_domain,
                        epistemic: opts.epistemic.clone(),
                        subject_iri: opts.entity_uri.clone(),
                        ..ManifestUpgradeOptions::default()
                    },
                )
                .map(|r| r.text)
                .unwrap_or_else(|_| text.to_string());
                staged.insert(
                    "manifest.q42.yaml".into(),
                    ("manifest".into(), upgraded_text.into_bytes(), None),
                );
                transforms.push(UpgradeTransformation {
                    rule_id: "HMC-EMBED-MANIFEST-Q42-YAML".into(),
                    description: "Embedded repo yaml-ld-q42/v2 manifest.q42.yaml for infosphereContextLayers parity".into(),
                    count: 1,
                });
            }
        }
    }

    if source_format != HmcInputFormat::CanonicalAlignedQbdl {
        transforms.push(UpgradeTransformation {
            rule_id: "HMC-QBDL-PAGE-ALIGN-4096".into(),
            description: format!("Upgraded {} to 4 KB-aligned QBDL v1 + OntologicalIndex", source_format.as_tag()),
            count: 1,
        });
    }
    if up_10d > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-EMBEDDED-10D-UPGRADE".into(), description: "Upgraded embedded .10d parcels to HOLO v2 + MAT5 + TXVR".into(), count: up_10d }); }
    if up_mm64 > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-MM64-PROVISIONAL-ATTACH".into(), description: "Attached provisional M0/M1 MM64 sidecar parcels".into(), count: up_mm64 }); }
    if rekey_tex > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-CONTENT-ADDRESSED-TEXTURES".into(), description: "Re-keyed legacy KTX2/EXR textures to svt/exr keys".into(), count: rekey_tex }); }
    if cooked_ktx2 > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-COOK-PNG-TO-KTX2-PYRAMID".into(), description: "Cooked embedded PNG/JPEG textures into alpha-coverage KTX2 mip pyramids with TOC prefix metadata".into(), count: cooked_ktx2 }); }
    if stripped_rasters > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-STRIP-SUPERSEDED-RASTERS".into(), description: "Stripped duplicate uncooked PNG/JPEG rasters superseded by KTX2 mip pyramids".into(), count: stripped_rasters }); }
    if up_m64 > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-EMBEDDED-M64-DOMAIN-UPGRADE".into(), description: "Regenerated embedded wrong-mode/corrupt .m64 parcels to domain-authentic Matter-64 modes".into(), count: up_m64 }); }
    if up_man > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-EMBEDDED-MANIFEST-UPGRADE".into(), description: "Upgraded embedded .q42.yaml / .n3 manifests".into(), count: up_man }); }
    if up_toc_meta > 0 { transforms.push(UpgradeTransformation { rule_id: "HMC-TOC-CAPABILITY-META".into(), description: "Populated adaptive KTX2 mip-prefix & EmfField.inline_envelope TOC metadata".into(), count: up_toc_meta }); }

    if source_format == HmcInputFormat::CanonicalAlignedQbdl && transforms.is_empty() {
        let mut slice = input;
        match read_ontological_index_via_range(&mut slice, RANGE_VERIFY_BUDGET_BYTES) {
            Ok(verified) => {
                return Ok(UpgradedHmcResult {
                    source_format, bytes: input.to_vec(), ontological_index: verified.index.clone(),
                    pre_upgrade_sha256: pre_sha, post_upgrade_sha256: pre_sha,
                    audit: UpgradeAuditReport {
                        asset_kind: "hmc".into(), pre_upgrade_sha256_hex: pre_hex.clone(), post_upgrade_sha256_hex: pre_hex.clone(),
                        was_already_canonical: true, assigned_maturity_tier: verified.index.maturity_tier.as_canonical_tag().into(),
                        prov_was_derived_from: format!("urn:sha256:{pre_hex}"), archive_backup_path: None, transformations: Vec::new(),
                    },
                });
            }
            Err(_) => {
                transforms.push(UpgradeTransformation {
                    rule_id: "HMC-ONTOLOGICAL-INDEX-REPAIR".into(),
                    description: "Rebuilt stale or mismatched QBDL OntologicalIndex byte-range table".into(),
                    count: 1,
                });
            }
        }
    }

    let maturity_tag = opts.epistemic.requested_maturity.as_canonical_tag();
    let prov_bytes = serde_json::to_vec_pretty(&json!({
        "schema": "qualia.hmc.upgrade-provenance/v1", "source_format": source_format.as_tag(),
        "pre_upgrade_sha256": pre_hex, "prov:wasDerivedFrom": format!("urn:sha256:{pre_hex}"),
        "assigned_maturity_tier": maturity_tag, "odrl_policy_id": PC_PAYDOWN_POLICY_ID,
    })).map_err(|e| AssetUpgradeError::BundleError(format!("serialize provenance: {e}")))?;

    let mut writer = BundleWriter::new().with_page_align_4096(true);
    for (key, (kind, bytes, meta)) in staged {
        writer.add_file(key, kind, bytes, meta).map_err(|e| AssetUpgradeError::BundleError(format!("add_file: {e}")))?;
    }
    writer.add_file(UPGRADE_PROVENANCE_ENTRY_KEY, "json", prov_bytes, None)
        .map_err(|e| AssetUpgradeError::BundleError(format!("add provenance: {e}")))?;

    let planned = writer.planned_entries().map_err(|e| AssetUpgradeError::BundleError(format!("planned: {e}")))?;
    let mut index = OntologicalIndex::new(&opts.chronicle_did, opts.epistemic.requested_maturity);
    index.attested_solely_by_probabilistic_agent = !opts.epistemic.attested_by_human_steward;
    index.uses_legacy_hex_color_fallback = false;
    index.entities.push(OntologicalEntityRecord {
        uri: opts.entity_uri.clone(), kind: opts.subject_domain.ontological_entity_kind().into(),
        scale_min_m: opts.scale_min_m, scale_max_m: opts.scale_max_m, cohort_ids: Vec::new(),
    });
    for (idx, entry) in planned.iter().filter(|e| e.kind == "10d").enumerate() {
        let uri = if idx == 0 { opts.entity_uri.clone() } else { format!("{}#part-{idx}", opts.entity_uri) };
        index.tier_chunk_table.push(TierChunkEntry {
            uri, tier: 0, entry_key: entry.key.clone(), byte_offset: entry.offset,
            byte_length: entry.length, sha256_hex: encode_hex(&entry.sha256),
        });
    }
    index.waveband_coverage.push(WavebandCoverageDescriptor {
        wave_domain: WavebandDomain::ElectromagneticEmf, min_freq_hz: 2.0e13, max_freq_hz: 1.0e15,
        representation: "MAT5+HOLO-v2".into(), provenance_uri: format!("urn:sha256:{pre_hex}"),
    });

    writer.add_ontological_index(&index).map_err(|e| AssetUpgradeError::BundleError(format!("add_index: {e}")))?;
    let out_bytes = writer.build().map_err(|e| AssetUpgradeError::BundleError(format!("build: {e}")))?;
    let mut verify_slice = out_bytes.as_slice();
    let verified = read_ontological_index_via_range(&mut verify_slice, RANGE_VERIFY_BUDGET_BYTES)
        .map_err(|e| AssetUpgradeError::BundleError(format!("post-build range verify: {e}")))?;

    let (post_sha, post_hex) = (sha256_bytes(&out_bytes), sha256_hex(&out_bytes));
    Ok(UpgradedHmcResult {
        source_format, bytes: out_bytes, ontological_index: verified.index,
        pre_upgrade_sha256: pre_sha, post_upgrade_sha256: post_sha,
        audit: UpgradeAuditReport {
            asset_kind: "hmc".into(), pre_upgrade_sha256_hex: pre_hex.clone(), post_upgrade_sha256_hex: post_hex,
            was_already_canonical: false, assigned_maturity_tier: maturity_tag.into(),
            prov_was_derived_from: format!("urn:sha256:{pre_hex}"), archive_backup_path: None, transformations: transforms,
        },
    })
}

pub fn upgrade_hmc_file(
    source_path: &Path, dest_path: &Path, archive_backup_path: Option<&Path>, opts: &UpgradeHmcOptions,
) -> Result<UpgradedHmcResult, AssetUpgradeError> {
    let original = fs::read(source_path).map_err(|e| AssetUpgradeError::IoError(format!("read '{}': {e}", source_path.display())))?;
    let mut upgraded = upgrade_hmc_bytes(&original, opts)?;
    if let Some(backup) = archive_backup_path {
        write_qar_cold_archive_backup(backup, &[source_path, dest_path], &original)?;
        upgraded.audit.archive_backup_path = Some(backup.to_path_buf());
    }
    let protected: Vec<&Path> = archive_backup_path.into_iter().collect();
    write_atomic_distinct(dest_path, &protected, &upgraded.bytes)?;
    Ok(upgraded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::m64_domain_emitters::{
        build_catchment_strata_m64_from_dem, classify_m64_entity_domain, CotterCatchmentM64Config,
        DemRasterInput, M64EntityDomain,
    };

    #[test]
    fn talbingo_catchment_underscore_slug_preserves_valid_terrain_m64() {
        assert_eq!(
            infer_m64_slug_from_key("matter/talbingo_catchment.m64", Some("macropus-giganteus")),
            "talbingo-catchment"
        );
        assert_eq!(
            classify_m64_entity_domain(Some("intenteco"), Some("talbingo_catchment"), None, None)
                .unwrap(),
            M64EntityDomain::GeologicalTerrain
        );

        let w = 64usize;
        let h = 64usize;
        let vals: Vec<f32> = (0..w * h)
            .map(|idx| {
                let x = (idx % w) as f32;
                let z = (idx / w) as f32;
                let d = (x - 32.0).abs();
                540.0 + (64.0 - z) * 0.1 + d * 0.5
            })
            .collect();
        let dem = DemRasterInput::from_elevation_samples(vals, w, h, 9.375).unwrap();
        let cfg = CotterCatchmentM64Config::for_terrain_slug("talbingo-catchment");
        let terrain_m64 = build_catchment_strata_m64_from_dem(&cfg, &dem).unwrap();

        let mut writer = BundleWriter::new().with_page_align_4096(true);
        writer
            .add_file(
                "matter/talbingo_catchment.m64",
                "m64",
                terrain_m64.clone(),
                None,
            )
            .unwrap();
        let hmc_in = writer.build().unwrap();

        let opts = UpgradeHmcOptions {
            org_hint: Some("intenteco".into()),
            repo_slug: Some("macropus-giganteus".into()),
            ..UpgradeHmcOptions::default()
        };
        let upgraded = upgrade_hmc_bytes(&hmc_in, &opts).expect("upgrade should preserve terrain m64");
        let reader = BundleReader::parse_with_limits(&upgraded.bytes, BundleReadLimits::default())
            .unwrap();
        let out_m64 = reader
            .get("matter/talbingo_catchment.m64")
            .expect("m64 preserved");
        assert_eq!(out_m64, terrain_m64.as_slice());
    }

    #[test]
    fn substrate_suffix_routes_flora_not_terrain_while_preserving_riparian_substrate() {
        assert_eq!(
            infer_m64_slug_from_key("outputs/acacia-dealbata-substrate.m64", Some("acacia-dealbata")),
            "acacia-dealbata"
        );
        assert_eq!(
            classify_m64_entity_domain(Some("intenteco"), Some("acacia-dealbata"), None, None)
                .unwrap(),
            M64EntityDomain::Flora
        );
        assert_eq!(
            infer_m64_slug_from_key(
                "outputs/cotter-river-riparian-substrate.m64",
                Some("cotter-river-riparian-substrate")
            ),
            "cotter-river-riparian-substrate"
        );
        assert_eq!(
            classify_m64_entity_domain(
                Some("intenteco"),
                Some("cotter-river-riparian-substrate"),
                None,
                None
            )
            .unwrap(),
            M64EntityDomain::GeologicalTerrain
        );
    }

    #[test]
    fn static_skeleton_stripping_includes_celestial_and_corridor_but_excludes_flora_and_vehicles() {
        use crate::m64_domain_emitters::is_static_skeleton_free_domain_or_slug;
        assert!(is_static_skeleton_free_domain_or_slug(
            Some(M64EntityDomain::CelestialGeodetic),
            Some("celestial-earth")
        ));
        assert!(is_static_skeleton_free_domain_or_slug(
            Some(M64EntityDomain::MadeWorldShell),
            Some("cotter-road-corridor")
        ));
        assert!(!is_static_skeleton_free_domain_or_slug(
            Some(M64EntityDomain::Flora),
            Some("acacia-dealbata")
        ));
        assert!(!is_static_skeleton_free_domain_or_slug(
            Some(M64EntityDomain::MadeWorldShell),
            Some("orbital-roadster-exhibit")
        ));
    }

    #[test]
    fn fallback_manifest_q42_yaml_is_embedded_when_hmc_lacks_one() {
        let mut writer = BundleWriter::new().with_page_align_4096(true);
        writer
            .add_file("notes/info.txt", "text", b"hello".to_vec(), None)
            .unwrap();
        let hmc_in = writer.build().unwrap();
        let man = b"schema: yaml-ld-q42/v2\nid: test\nlicense_policy: PC-PAYDOWN-1.0\nmaturity_tier: M1\n";
        let opts = UpgradeHmcOptions {
            fallback_manifest_q42_yaml: Some(man.to_vec()),
            ..UpgradeHmcOptions::default()
        };
        let upgraded = upgrade_hmc_bytes(&hmc_in, &opts).unwrap();
        let reader = BundleReader::parse_with_limits(&upgraded.bytes, BundleReadLimits::default())
            .unwrap();
        assert!(reader.get("manifest.q42.yaml").is_some());
        assert!(upgraded
            .audit
            .transformations
            .iter()
            .any(|t| t.rule_id == "HMC-EMBED-MANIFEST-Q42-YAML"));
    }

    #[test]
    fn slim_wire_strips_bloated_topology_and_spatial_index_preserving_holo_v2() {
        use qualia_core_db::render::assets::Mesh;
        use qualia_core_db::render::compile_10d::{
            compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
            Compile10dExtras,
        };

        let (nx, nz, span) = (12usize, 12usize, 2.0f32);
        let mut positions = Vec::new();
        let (mut min, mut max) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for iz in 0..=nz {
            for ix in 0..=nx {
                let p = [
                    (ix as f32 / nx as f32 - 0.5) * span,
                    0.2 * (ix as f32).sin(),
                    (iz as f32 / nz as f32 - 0.5) * span,
                ];
                for k in 0..3 {
                    min[k] = min[k].min(p[k]);
                    max[k] = max[k].max(p[k]);
                }
                positions.push(p);
            }
        }
        let mut triangles = Vec::new();
        let stride = (nx + 1) as u32;
        for iz in 0..nz as u32 {
            for ix in 0..nx as u32 {
                let (a, b, c, d) = (
                    iz * stride + ix,
                    iz * stride + ix + 1,
                    (iz + 1) * stride + ix,
                    (iz + 1) * stride + ix + 1,
                );
                triangles.push([a, b, c]);
                triangles.push([b, d, c]);
            }
        }
        let mesh = Mesh { positions, triangles, min, max };
        let raw = compile_mesh_to_10d_with_extras_and_frames(
            &mesh,
            &[],
            None,
            Compile10dExtras { topology: true, spatial_index: true },
            None,
            None,
            None,
        )
        .unwrap();
        let holo = upgrade_legacy_10d_to_holographic_v2(
            &raw,
            "https://ns.civics.au/test/slim",
            1,
            [0.0; 10],
        )
        .unwrap();

        let opts = Upgrade10dOptions {
            strip_offline_authoring_sections: true,
            ..Upgrade10dOptions::default()
        };
        let upgraded = upgrade_10d_bytes(&holo, &opts).unwrap();
        assert!(upgraded.bytes.len() < holo.len());
        assert!(upgraded
            .audit
            .transformations
            .iter()
            .any(|t| t.rule_id == "10D-SLIM-WIRE-STRIP-OFFLINE"));
        assert!(crate::manifold_ops::compile_10d_slim_wire::has_verified_holo_0x0306(
            &upgraded.bytes
        )
        .unwrap());
    }

    #[test]
    fn upgrade_hmc_strips_duplicate_output_png_when_matching_ktx2_exists() {
        let png_bytes = b"\x89PNG\r\n\x1a\nfake-albedo-payload-for-dedup-test".to_vec();
        let sha_hex = sha256_hex(&png_bytes);
        let ktx2_key = format!("textures/ktx2/{sha_hex}/zstd.ktx2");
        let ktx2_bytes = b"\xABKTX 20\xBB\r\n\x1a\ndummy-ktx2-payload".to_vec();

        let mut writer = BundleWriter::new().with_page_align_4096(true);
        writer
            .add_file("outputs/surface-albedo.png", "image/png", png_bytes, None)
            .unwrap();
        writer
            .add_file(&ktx2_key, "image/ktx2", ktx2_bytes.clone(), None)
            .unwrap();
        let hmc_in = writer.build().unwrap();

        let upgraded = upgrade_hmc_bytes(&hmc_in, &UpgradeHmcOptions::default()).unwrap();
        assert!(!upgraded.audit.was_already_canonical);
        assert!(upgraded
            .audit
            .transformations
            .iter()
            .any(|t| t.rule_id == "HMC-STRIP-SUPERSEDED-RASTERS" && t.count == 1));
        let reader = BundleReader::parse_with_limits(&upgraded.bytes, BundleReadLimits::default())
            .unwrap();
        assert!(reader.get("outputs/surface-albedo.png").is_none());
        assert_eq!(reader.get(&ktx2_key).unwrap(), ktx2_bytes.as_slice());
    }
}
