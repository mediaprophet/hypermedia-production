//! Deterministic, Fail-Closed Ecosystem Asset Upgrader (`WP-SOTA-23`).
//!
//! Upgrades legacy `.10d`, legacy ZIP / unaligned `QBDL` v1 `.hmc`, and legacy `.q42.yaml`/`.n3`
//! manifests onto Holographic 10D v2 (`HOLO` `0x0306` + `MAT5`), 4 KB-aligned `QBDL` v1 Chronicles
//! with `qhmc:OntologicalIndex`, and v1.9 `https://ns.civics.au/*` + `PC-PAYDOWN-1.0` provenance
//! while preserving honest `M0`/`M1` epistemic labeling (never fabricating `M2`/`M3` citations).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

pub mod ktx2_hmc_cooker;
pub mod upgrade_10d;
pub mod upgrade_hmc;
pub mod upgrade_manifest;
#[cfg(test)]
mod tests;

use qualia_core_db::bundle::CommonsMaturityTier;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::{fmt, fs};

pub use upgrade_10d::{upgrade_10d_bytes, upgrade_10d_file, Upgrade10dOptions, Upgraded10dResult};
pub use upgrade_hmc::{
    detect_hmc_input_format, upgrade_hmc_bytes, upgrade_hmc_file, HmcInputFormat,
    UpgradeHmcOptions, UpgradedHmcResult,
};
pub use upgrade_manifest::{
    upgrade_manifest_file, upgrade_manifest_text, ManifestFormat, ManifestSubjectDomain,
    ManifestUpgradeOptions, UpgradedManifestResult,
};

pub const PC_PAYDOWN_POLICY_ID: &str = "PC-PAYDOWN-1.0";
pub const CIVICS_AU_NS_ROOT: &str = "https://ns.civics.au/";
pub const QAR_BACKUP_MAGIC: [u8; 4] = *b"QAR\0";
static UPGRADE_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Honest epistemic governance policy enforced fail-closed across every asset upgrade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpistemicUpgradePolicy {
    pub requested_maturity: CommonsMaturityTier,
    pub has_verified_empirical_citations: bool,
    pub empirical_citation_uris: Vec<String>,
    pub attested_by_human_steward: bool,
}

impl Default for EpistemicUpgradePolicy {
    fn default() -> Self { Self::honest_m0_provisional() }
}

impl EpistemicUpgradePolicy {
    pub fn honest_m0_provisional() -> Self {
        Self {
            requested_maturity: CommonsMaturityTier::M0AgentSeededProvisionalSketch,
            has_verified_empirical_citations: false,
            empirical_citation_uris: Vec::new(),
            attested_by_human_steward: false,
        }
    }

    pub fn honest_m1_provisional() -> Self {
        Self {
            requested_maturity: CommonsMaturityTier::M1StructurallyAndCohortParameterized,
            has_verified_empirical_citations: false,
            empirical_citation_uris: Vec::new(),
            attested_by_human_steward: false,
        }
    }

    /// Fail-closed check forbidding fabrication of `M2`/`M3` without verified citations & stewardship.
    pub fn validate(&self) -> Result<(), AssetUpgradeError> {
        if self.requested_maturity >= CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled {
            let ok = self.has_verified_empirical_citations
                && !self.empirical_citation_uris.is_empty()
                && self.empirical_citation_uris.iter().all(|u| !u.trim().is_empty() && !u.chars().any(char::is_control));
            if !ok || !self.attested_by_human_steward {
                return Err(AssetUpgradeError::UnverifiedMaturityFabrication {
                    requested: self.requested_maturity.as_canonical_tag().to_string(),
                });
            }
        }
        Ok(())
    }
}

/// One deterministic transformation applied during an asset upgrade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpgradeTransformation {
    pub rule_id: String,
    pub description: String,
    pub count: usize,
}

/// Structured provenance and transformation audit report emitted by every upgrade entry point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpgradeAuditReport {
    pub asset_kind: String,
    pub pre_upgrade_sha256_hex: String,
    pub post_upgrade_sha256_hex: String,
    pub was_already_canonical: bool,
    pub assigned_maturity_tier: String,
    pub prov_was_derived_from: String,
    pub archive_backup_path: Option<PathBuf>,
    pub transformations: Vec<UpgradeTransformation>,
}

impl UpgradeAuditReport {
    pub fn to_json_value(&self) -> Value {
        let transforms: Vec<Value> = self
            .transformations
            .iter()
            .map(|t| json!({ "rule_id": t.rule_id, "description": t.description, "count": t.count }))
            .collect();
        json!({
            "schema": "qualia.asset-upgrader.audit/v1",
            "asset_kind": self.asset_kind,
            "pre_upgrade_sha256": self.pre_upgrade_sha256_hex,
            "post_upgrade_sha256": self.post_upgrade_sha256_hex,
            "was_already_canonical": self.was_already_canonical,
            "assigned_maturity_tier": self.assigned_maturity_tier,
            "prov:wasDerivedFrom": self.prov_was_derived_from,
            "archive_backup_path": self.archive_backup_path.as_ref().map(|p| p.display().to_string()),
            "transformations": transforms,
        })
    }
}

/// Fail-closed error hierarchy for all `WP-SOTA-23` upgrader operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetUpgradeError {
    EmptyInput,
    CorruptContainer(String),
    UnsupportedFormat(String),
    UnsafeEntryPath(String),
    ZipBombLimitExceeded(String),
    UnverifiedMaturityFabrication { requested: String },
    ProhibitedNaturalPersonOntologyTerm(String),
    InvalidOption(String),
    DistinctPathViolation(String),
    Container10dError(String),
    BundleError(String),
    IoError(String),
}

impl fmt::Display for AssetUpgradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for AssetUpgradeError {}

pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] { Sha256::digest(bytes).into() }

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sha256_hex(bytes: &[u8]) -> String { encode_hex(&sha256_bytes(bytes)) }

/// Fail-closed path-traversal guard for embedded archive/bundle entry keys.
pub fn is_safe_relative_entry_key(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with('/')
        && !key.contains('\\')
        && !key.contains('\0')
        && !key.chars().any(char::is_control)
        && key.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

fn resolve_deepest_ancestor(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) { return canon; }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_or_else(|_| path.to_path_buf(), |cwd| cwd.join(path))
    };
    let comps: Vec<Component<'_>> = abs.components().collect();
    let (mut resolved, mut base_idx) = (PathBuf::new(), 0usize);
    for i in (1..=comps.len()).rev() {
        let prefix: PathBuf = comps[..i].iter().collect();
        if let Ok(canon) = fs::canonicalize(&prefix) {
            resolved = canon;
            base_idx = i;
            break;
        }
    }
    if base_idx == 0 { return abs; }
    for comp in &comps[base_idx..] {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => { resolved.pop(); }
            Component::Normal(seg) => resolved.push(seg),
            other => resolved.push(other.as_os_str()),
        }
        if let Ok(c) = fs::canonicalize(&resolved) { resolved = c; }
    }
    resolved
}

pub fn ensure_distinct_paths(a: &Path, b: &Path) -> Result<(), AssetUpgradeError> {
    if resolve_deepest_ancestor(a) == resolve_deepest_ancestor(b) {
        return Err(AssetUpgradeError::DistinctPathViolation(format!("'{}' collides with '{}'", a.display(), b.display())));
    }
    Ok(())
}

/// Write `bytes` atomically via PID + monotonic `.upgrade.tmp` + rename while protecting `protected` paths.
pub fn write_atomic_distinct(target: &Path, protected: &[&Path], bytes: &[u8]) -> Result<(), AssetUpgradeError> {
    for p in protected { ensure_distinct_paths(target, p)?; }
    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| AssetUpgradeError::IoError(format!("mkdir '{}': {e}", parent.display())))?;
    }
    for p in protected { ensure_distinct_paths(target, p)?; }
    let seq = UPGRADE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let mut tmp_os = target.as_os_str().to_os_string();
    tmp_os.push(format!(".upgrade.{}.{seq}.tmp", std::process::id()));
    let tmp_path = PathBuf::from(tmp_os);
    for p in protected { ensure_distinct_paths(&tmp_path, p)?; }
    fs::write(&tmp_path, bytes).map_err(|e| AssetUpgradeError::IoError(format!("write '{}': {e}", tmp_path.display())))?;
    if let Err(e) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(AssetUpgradeError::IoError(format!("rename '{}' -> '{}': {e}", tmp_path.display(), target.display())));
    }
    Ok(())
}

/// Preserve exact pre-upgrade original bytes inside a `.qar`-compatible cold-archive envelope.
pub fn write_qar_cold_archive_backup(backup_path: &Path, protected: &[&Path], original_bytes: &[u8]) -> Result<[u8; 32], AssetUpgradeError> {
    for p in protected { ensure_distinct_paths(backup_path, p)?; }
    let digest = sha256_bytes(original_bytes);
    let mut env = Vec::with_capacity(64 + original_bytes.len());
    env.extend_from_slice(&QAR_BACKUP_MAGIC);
    env.extend_from_slice(&1u16.to_le_bytes());
    env.extend_from_slice(&0u16.to_le_bytes());
    env.extend_from_slice(&(original_bytes.len() as u64).to_le_bytes());
    env.extend_from_slice(&digest);
    env.resize(64, 0);
    env.extend_from_slice(original_bytes);
    write_atomic_distinct(backup_path, protected, &env)?;
    Ok(digest)
}
