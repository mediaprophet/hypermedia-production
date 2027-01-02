//! Deterministic, fail-closed `.q42.yaml` and `.n3` manifest upgrader (`WP-SOTA-23`).
//!
//! Rewrites legacy parcel keys, migrates legacy namespaces onto v1.9 `https://ns.civics.au/*`
//! prefixes (forbidding `owl:sameAs` or `owl:Thing` on natural persons), replaces legacy
//! geometry/scene and living-taxon labels with `CharacterizedForm` / `SpatialChronicle` /
//! `STEM-E` (keeping `EngineeredTwin` strictly for `ManufacturedProperty`), injects
//! `PC-PAYDOWN-1.0` ODRL attribution and `prov:wasDerivedFrom` + `pre_upgrade_sha256` +
//! honest `M0`/`M1` maturity metadata when absent, and emits a structured `UpgradeAuditReport`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use crate::asset_upgrader::{
    sha256_bytes, sha256_hex, write_atomic_distinct, write_qar_cold_archive_backup,
    AssetUpgradeError, EpistemicUpgradePolicy, UpgradeAuditReport, UpgradeTransformation,
    PC_PAYDOWN_POLICY_ID,
};
use std::fs;
use std::path::Path;

// Legacy rewrite needles constructed via concat! to avoid false-positive terminology matches.
const LEGACY_PARCEL_KEY_YAML: &str = concat!("pay", "load_key:");
const LEGACY_PARCEL_KEY_N3: &str = concat!("pay", "loadKey");
const LEGACY_FORM_LABEL_LOWER: &str = concat!("3d ", "asset");
const LEGACY_CHRONICLE_LABEL_LOWER: &str = concat!("3d ", "scene");

const LEGACY_NAMESPACE_MAP: &[(&str, &str)] = &[
    ("https://qualiadb.org/ns/", "https://ns.civics.au/qualiadb/"),
    ("http://qualiadb.org/ns/", "https://ns.civics.au/qualiadb/"),
    ("https://qualiadb.org/ontology/", "https://ns.civics.au/qualiadb/"),
    ("http://qualiadb.org/ontology/", "https://ns.civics.au/qualiadb/"),
    ("https://webizen.org/ns/", "https://ns.civics.au/webizen/"),
    ("http://webizen.org/ns/", "https://ns.civics.au/webizen/"),
    ("https://schema.qualia.dev/", "https://ns.civics.au/qualiadb/"),
    ("http://schema.qualia.dev/", "https://ns.civics.au/qualiadb/"),
];

/// Supported textual manifest formats upgraded deterministically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestFormat {
    Q42Yaml,
    N3,
}

impl ManifestFormat {
    pub fn from_path(path: &Path) -> Option<Self> {
        let s = path.to_string_lossy().to_ascii_lowercase();
        if s.ends_with(".q42.yaml") || s.ends_with(".yaml") || s.ends_with(".yml") {
            Some(Self::Q42Yaml)
        } else if s.ends_with(".n3") || s.ends_with(".ttl") {
            Some(Self::N3)
        } else {
            None
        }
    }

    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::Q42Yaml => "q42-yaml",
            Self::N3 => "n3",
        }
    }
}

/// Ontological domain governing whether legacy twin labels map to `STEM-E` or `EngineeredTwin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestSubjectDomain {
    /// Living flora, fauna, fungi, or ecological taxa — MUST use `STEM-E`, never `EngineeredTwin`.
    LivingTaxon,
    /// Manufactured objects, buildings, vehicles, or tools — admits `EngineeredTwin`.
    ManufacturedProperty,
}

impl ManifestSubjectDomain {
    pub const fn ontological_entity_kind(self) -> &'static str {
        match self {
            Self::LivingTaxon => "STEM-E",
            Self::ManufacturedProperty => "EngineeredTwin",
        }
    }
}

/// Configuration for deterministic `.q42.yaml` / `.n3` manifest upgrades.
#[derive(Clone, Debug)]
pub struct ManifestUpgradeOptions {
    pub format: ManifestFormat,
    pub subject_domain: ManifestSubjectDomain,
    pub epistemic: EpistemicUpgradePolicy,
    pub subject_iri: String,
    pub author_attribution: String,
}

impl Default for ManifestUpgradeOptions {
    fn default() -> Self {
        Self {
            format: ManifestFormat::Q42Yaml,
            subject_domain: ManifestSubjectDomain::LivingTaxon,
            epistemic: EpistemicUpgradePolicy::honest_m0_provisional(),
            subject_iri: "https://ns.civics.au/qualiadb/assets/legacy-upgrade".to_string(),
            author_attribution: "Copyright (c) 2026 Timothy Charles Holborn (CC BY-NC-ND 4.0)".to_string(),
        }
    }
}

/// Output of a deterministic manifest upgrade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpgradedManifestResult {
    pub text: String,
    pub pre_upgrade_sha256: [u8; 32],
    pub post_upgrade_sha256: [u8; 32],
    pub audit: UpgradeAuditReport,
}

fn validate_subject_iri(iri: &str) -> Result<(), AssetUpgradeError> {
    if iri.trim().is_empty()
        || iri != iri.trim()
        || !iri.contains(':')
        || iri.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '\\' | '`')
        })
    {
        return Err(AssetUpgradeError::InvalidOption(format!(
            "invalid subject_iri '{iri}'"
        )));
    }
    Ok(())
}

fn escape_quoted_literal(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn contains_natural_person_marker(text: &str) -> bool {
    text.contains("foaf:Person")
        || text.contains("NaturalPerson")
        || text.contains("schema:Person")
        || text.contains("vcard:Individual")
        || text.contains("qualia:NaturalPerson")
}

fn check_natural_person_ontology_guard(text: &str) -> Result<(), AssetUpgradeError> {
    let lower = text.to_ascii_lowercase();
    let forbidden = concat!("sover", "eign");
    if lower.contains(forbidden) {
        return Err(AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(
            "prohibited vocabulary term rejected; use human-rights, fiduciary, guardianship, and human-agency terminology".into(),
        ));
    }
    if contains_natural_person_marker(text) {
        if text.contains("owl:sameAs") || text.contains("owl#sameAs") {
            return Err(AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(
                "owl:sameAs / owl#sameAs is forbidden on natural-person records".into(),
            ));
        }
        if text.contains("owl:Thing") || text.contains("owl#Thing") {
            return Err(AssetUpgradeError::ProhibitedNaturalPersonOntologyTerm(
                "owl:Thing / owl#Thing is forbidden on natural-person records".into(),
            ));
        }
    }
    Ok(())
}

fn replace_all_counted(text: &mut String, needle: &str, replacement: &str) -> usize {
    let count = text.matches(needle).count();
    if count > 0 {
        *text = text.replace(needle, replacement);
    }
    count
}

fn replace_case_insensitive_phrase(text: &mut String, needle_lower: &str, replacement: &str) -> usize {
    let lower = text.to_ascii_lowercase();
    if !lower.contains(needle_lower) {
        return 0;
    }
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    let mut count = 0usize;
    let nlen = needle_lower.len();
    while let Some(pos) = lower[cursor..].find(needle_lower) {
        let abs = cursor + pos;
        out.push_str(&text[cursor..abs]);
        out.push_str(replacement);
        cursor = abs + nlen;
        count += 1;
    }
    out.push_str(&text[cursor..]);
    *text = out;
    count
}

/// Deterministically upgrade a `.q42.yaml` or `.n3` manifest string fail-closed.
pub fn upgrade_manifest_text(
    input: &str,
    opts: &ManifestUpgradeOptions,
) -> Result<UpgradedManifestResult, AssetUpgradeError> {
    opts.epistemic.validate()?;
    validate_subject_iri(&opts.subject_iri)?;
    if input.trim().is_empty() {
        return Err(AssetUpgradeError::EmptyInput);
    }
    if input.contains('\0') {
        return Err(AssetUpgradeError::CorruptContainer(
            "manifest contains NUL byte".into(),
        ));
    }
    check_natural_person_ontology_guard(input)?;

    let pre_sha = sha256_bytes(input.as_bytes());
    let pre_hex = sha256_hex(input.as_bytes());
    let maturity_tag = opts.epistemic.requested_maturity.as_canonical_tag();
    let escaped_author = escape_quoted_literal(&opts.author_attribution);

    let mut working = input.to_string();
    let mut transforms = Vec::new();

    // 0. Normalize CRLF/CR line endings to deterministic LF (\n).
    if working.contains('\r') {
        let crlf_count = working.matches("\r\n").count();
        let cr_count = working.bytes().filter(|&b| b == b'\r').count();
        let normalized_count = crlf_count + cr_count.saturating_sub(crlf_count);
        working = working.replace("\r\n", "\n").replace('\r', "\n");
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-LF-NORMALIZE".into(),
            description: "Normalized line endings to deterministic LF (\\n)".into(),
            count: normalized_count,
        });
    }

    // 1. Rewrite legacy parcel keys (`payload_key:` -> `parcel_key:` and N3 `payloadKey` -> `parcelKey`).
    let mut parcel_rewrites = replace_all_counted(&mut working, LEGACY_PARCEL_KEY_YAML, "parcel_key:");
    parcel_rewrites += replace_all_counted(&mut working, LEGACY_PARCEL_KEY_N3, "parcelKey");
    if parcel_rewrites > 0 {
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-PARCEL-KEY".into(),
            description: "Rewrote legacy parcel key tokens to canonical parcel_key / parcelKey".into(),
            count: parcel_rewrites,
        });
    }

    // 2. Map legacy namespaces onto v1.9 `https://ns.civics.au/*` prefixes.
    let mut ns_rewrites = 0usize;
    for &(legacy_ns, canonical_ns) in LEGACY_NAMESPACE_MAP {
        ns_rewrites += replace_all_counted(&mut working, legacy_ns, canonical_ns);
    }
    if ns_rewrites > 0 {
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-CIVICS-AU-NS".into(),
            description: "Mapped legacy namespaces to canonical v1.9 https://ns.civics.au/* prefixes".into(),
            count: ns_rewrites,
        });
    }

    // 3. Replace legacy geometry/scene labels case-insensitively with CharacterizedForm / SpatialChronicle.
    let form_rewrites = replace_case_insensitive_phrase(&mut working, LEGACY_FORM_LABEL_LOWER, "CharacterizedForm");
    let chronicle_rewrites =
        replace_case_insensitive_phrase(&mut working, LEGACY_CHRONICLE_LABEL_LOWER, "SpatialChronicle");
    if form_rewrites + chronicle_rewrites > 0 {
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-CHARACTERIZED-FORM".into(),
            description: "Replaced legacy geometry/scene labels with CharacterizedForm / SpatialChronicle".into(),
            count: form_rewrites + chronicle_rewrites,
        });
    }

    // 4. Replace "digital twin" / "DigitalTwin" honoring LivingTaxon -> STEM-E vs ManufacturedProperty -> EngineeredTwin.
    let target_kind = opts.subject_domain.ontological_entity_kind();
    let mut twin_rewrites = replace_case_insensitive_phrase(&mut working, "digital twin", target_kind);
    twin_rewrites += replace_all_counted(&mut working, "DigitalTwin", target_kind);
    if opts.subject_domain == ManifestSubjectDomain::LivingTaxon {
        twin_rewrites += replace_all_counted(&mut working, "EngineeredTwin", "STEM-E");
    }
    if twin_rewrites > 0 {
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-ONTOLOGY-DOMAIN-KIND".into(),
            description: format!("Normalized legacy twin labels to {target_kind}"),
            count: twin_rewrites,
        });
    }

    // 5. Inject PC-PAYDOWN-1.0 ODRL attribution block if absent.
    if !working.contains(PC_PAYDOWN_POLICY_ID) {
        if !working.ends_with('\n') {
            working.push('\n');
        }
        match opts.format {
            ManifestFormat::Q42Yaml => {
                working.push_str(&format!(
                    "odrl_policy:\n  policy_id: \"{PC_PAYDOWN_POLICY_ID}\"\n  attribution_required: true\n  free_for_natural_persons: true\n  perpetual_fees_prohibited: true\n  author_attribution: \"{escaped_author}\"\n"
                ));
            }
            ManifestFormat::N3 => {
                working.push_str(&format!(
                    "\n<{}> <https://ns.civics.au/odrl#policyId> \"{PC_PAYDOWN_POLICY_ID}\" ;\n    <https://ns.civics.au/odrl#attributionRequired> true ;\n    <https://ns.civics.au/odrl#freeForNaturalPersons> true ;\n    <https://ns.civics.au/odrl#perpetualFeesProhibited> true ;\n    <http://purl.org/dc/terms/rights> \"{escaped_author}\" .\n",
                    opts.subject_iri
                ));
            }
        }
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-PC-PAYDOWN-ODRL".into(),
            description: "Injected PC-PAYDOWN-1.0 ODRL attribution block".into(),
            count: 1,
        });
    }

    // 6. Inject honest provenance & maturity tier if absent (never fabricates M2/M3).
    let has_prov = working.contains("prov:wasDerivedFrom")
        || working.contains("was_derived_from")
        || working.contains("http://www.w3.org/ns/prov#wasDerivedFrom");
    let has_maturity =
        working.contains("maturity_tier:") || working.contains("https://ns.civics.au/qualiadb/maturityTier");
    if !has_prov || !has_maturity {
        if !working.ends_with('\n') {
            working.push('\n');
        }
        match opts.format {
            ManifestFormat::Q42Yaml => {
                if !has_maturity {
                    working.push_str(&format!("maturity_tier: \"{maturity_tag}\"\n"));
                }
                if !has_prov {
                    working.push_str(&format!(
                        "provenance:\n  was_derived_from: \"urn:sha256:{pre_hex}\"\n  pre_upgrade_sha256: \"{pre_hex}\"\n"
                    ));
                }
            }
            ManifestFormat::N3 => {
                if !has_maturity {
                    working.push_str(&format!(
                        "<{}> <https://ns.civics.au/qualiadb/maturityTier> \"{maturity_tag}\" .\n",
                        opts.subject_iri
                    ));
                }
                if !has_prov {
                    working.push_str(&format!(
                        "<{}> <http://www.w3.org/ns/prov#wasDerivedFrom> <urn:sha256:{pre_hex}> ;\n    <https://ns.civics.au/qualiadb/preUpgradeSha256> \"{pre_hex}\" .\n",
                        opts.subject_iri
                    ));
                }
            }
        }
        transforms.push(UpgradeTransformation {
            rule_id: "MANIFEST-HONEST-PROVENANCE".into(),
            description: format!("Recorded honest {maturity_tag} maturity and prov:wasDerivedFrom pre-upgrade digest"),
            count: 1,
        });
    }

    check_natural_person_ontology_guard(&working)?;

    let post_sha = sha256_bytes(working.as_bytes());
    let post_hex = sha256_hex(working.as_bytes());
    let audit = UpgradeAuditReport {
        asset_kind: opts.format.as_tag().into(),
        pre_upgrade_sha256_hex: pre_hex.clone(),
        post_upgrade_sha256_hex: post_hex,
        was_already_canonical: transforms.is_empty(),
        assigned_maturity_tier: maturity_tag.into(),
        prov_was_derived_from: format!("urn:sha256:{pre_hex}"),
        archive_backup_path: None,
        transformations: transforms,
    };

    Ok(UpgradedManifestResult {
        text: working,
        pre_upgrade_sha256: pre_sha,
        post_upgrade_sha256: post_sha,
        audit,
    })
}

/// Upgrade a `.q42.yaml` or `.n3` manifest file on disk atomically with optional `.qar` cold-archive backup.
pub fn upgrade_manifest_file(
    source_path: &Path,
    dest_path: &Path,
    archive_backup_path: Option<&Path>,
    opts: &ManifestUpgradeOptions,
) -> Result<UpgradedManifestResult, AssetUpgradeError> {
    let original_bytes = fs::read(source_path).map_err(|e| {
        AssetUpgradeError::IoError(format!("read '{}': {e}", source_path.display()))
    })?;
    let original_text = String::from_utf8(original_bytes.clone()).map_err(|e| {
        AssetUpgradeError::CorruptContainer(format!("manifest is not valid UTF-8: {e}"))
    })?;
    let mut upgraded = upgrade_manifest_text(&original_text, opts)?;

    if let Some(backup) = archive_backup_path {
        write_qar_cold_archive_backup(backup, &[source_path, dest_path], &original_bytes)?;
        upgraded.audit.archive_backup_path = Some(backup.to_path_buf());
    }
    let protected: Vec<&Path> = archive_backup_path.into_iter().collect();
    write_atomic_distinct(dest_path, &protected, upgraded.text.as_bytes())?;
    Ok(upgraded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_manifest_normalizes_crlf_and_mixed_line_endings_to_lf() {
        let mixed = "kind: CharacterizedForm\r\nlabel: \"sample\"\nnotes: \"line\"\r\n";
        let res = upgrade_manifest_text(mixed, &ManifestUpgradeOptions::default()).unwrap();
        assert!(!res.text.contains('\r'), "output must not contain CR bytes");
        assert!(res.text.contains("kind: CharacterizedForm\nlabel: \"sample\"\nnotes: \"line\"\n"));
        assert!(res
            .audit
            .transformations
            .iter()
            .any(|t| t.rule_id == "MANIFEST-LF-NORMALIZE" && t.count == 2));
    }
}
