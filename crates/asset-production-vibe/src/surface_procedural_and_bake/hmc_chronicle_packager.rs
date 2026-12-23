//! Canonical 4 KB-aligned `QBDL` v1 `.hmc` Chronicle packager with auto-populated
//! `qhmc:OntologicalIndex` (`manifest/ontological_index.cborld`), 5-tier parcel layout,
//! multi-scale meronymy (`10^2 m -> 10^-3 m -> 10^-6 m`), diameter-banded structural
//! cohorts, full-spectrum `.emf`/`.qac` wavebands, and `PC-PAYDOWN-1.0` provenance.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::bundle::{
    BundleWriter, CommonsMaturityTier, MeronymyLink, OntologicalEntityRecord, OntologicalIndex,
    StructuralCohortSelector, TierChunkEntry, WaveTransductionLink, WavebandCoverageDescriptor,
    WavebandDomain, MAX_HMC_STREAMING_TIER,
};
use serde_json::json;
use sha2::{Digest, Sha256};

/// Canonical Permissive Commons paydown provenance profile identifier.
pub const PC_PAYDOWN_PROVENANCE_TAG: &str = "PC-PAYDOWN-1.0";
/// Canonical parcel key for Chronicle provenance metadata inside a `QBDL` v1 `.hmc`.
pub const CHRONICLE_PROVENANCE_ENTRY_KEY: &str = "manifest/chronicle_provenance.json";

/// One progressive streaming tier parcel (`Tier-0..4`) to place at a 4 KB boundary.
#[derive(Debug, Clone)]
pub struct TierParcelInput {
    pub uri: String,
    pub tier: u8,
    pub entry_key: String,
    pub kind: String,
    pub bytes: Vec<u8>,
}

/// Complete authoring request for packaging a canonical `WP-SOTA-13B` `.hmc` Chronicle.
#[derive(Debug, Clone)]
pub struct ChroniclePackRequest {
    pub chronicle_did: String,
    pub maturity_tier: CommonsMaturityTier,
    pub attested_solely_by_probabilistic_agent: bool,
    pub uses_legacy_hex_color_fallback: bool,
    pub licence_profile: String,
    pub author_attribution: String,
    pub entities: Vec<OntologicalEntityRecord>,
    pub meronymy_links: Vec<MeronymyLink>,
    pub tier_parcels: Vec<TierParcelInput>,
    pub structural_cohorts: Vec<StructuralCohortSelector>,
    pub waveband_coverage: Vec<WavebandCoverageDescriptor>,
    pub transduction_links: Vec<WaveTransductionLink>,
    pub extra_parcels: Vec<(String, String, Vec<u8>)>,
}

/// Sealed canonical `QBDL` v1 `.hmc` Chronicle output.
#[derive(Debug, Clone)]
pub struct PackedChronicleHmc {
    pub bundle_bytes: Vec<u8>,
    pub ontological_index: OntologicalIndex,
    pub total_bytes: u64,
    pub sha256_hex: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Package a canonical 4 KB-aligned `QBDL` v1 `.hmc` Chronicle whose
/// `manifest/ontological_index.cborld` has zero-drift `tier_chunk_table` offsets
/// derived directly from the written `QBDL` layout.
pub fn package_canonical_chronicle_hmc(
    req: &ChroniclePackRequest,
) -> Result<PackedChronicleHmc, String> {
    if req.licence_profile.trim().is_empty() {
        return Err("Chronicle licence_profile must be non-empty (e.g. PC-PAYDOWN-1.0)".into());
    }
    if req.author_attribution.trim().is_empty() {
        return Err("Chronicle author_attribution must be non-empty".into());
    }
    if req.tier_parcels.is_empty() {
        return Err("Chronicle requires at least one tier parcel".into());
    }

    let mut writer = BundleWriter::new().with_page_align_4096(true);
    for parcel in &req.tier_parcels {
        if parcel.tier > MAX_HMC_STREAMING_TIER {
            return Err(format!(
                "Tier parcel '{}' has invalid tier {} (expected 0..=4)",
                parcel.entry_key, parcel.tier
            ));
        }
        if parcel.bytes.is_empty() {
            return Err(format!(
                "Tier parcel '{}' must be non-empty",
                parcel.entry_key
            ));
        }
        let meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
            None,
            parcel.entry_key.as_str(),
            parcel.kind.as_str(),
            &parcel.bytes,
            None,
        )?;
        writer
            .add_file(
                parcel.entry_key.as_str(),
                parcel.kind.as_str(),
                parcel.bytes.clone(),
                meta,
            )
            .map_err(|e| format!("Failed adding tier parcel '{}': {e}", parcel.entry_key))?;
    }

    for (key, kind, bytes) in &req.extra_parcels {
        let meta = crate::hmc_toc_metadata::encode_enriched_hmc_entry_meta(
            None,
            key.as_str(),
            kind.as_str(),
            bytes,
            None,
        )?;
        writer
            .add_file(key.as_str(), kind.as_str(), bytes.clone(), meta)
            .map_err(|e| format!("Failed adding extra parcel '{key}': {e}"))?;
    }

    let provenance_doc = json!({
        "schema": "qualia.chronicle-provenance/v1",
        "chronicle_did": req.chronicle_did,
        "licence_profile": req.licence_profile,
        "maturity_tier": req.maturity_tier.as_canonical_tag(),
        "author_attribution": req.author_attribution,
    });
    let provenance_bytes = serde_json::to_vec(&provenance_doc)
        .map_err(|e| format!("Failed serializing chronicle provenance: {e}"))?;
    writer
        .add_file(
            CHRONICLE_PROVENANCE_ENTRY_KEY,
            "json",
            provenance_bytes,
            None,
        )
        .map_err(|e| format!("Failed adding chronicle provenance parcel: {e}"))?;

    // Compute exact deterministic 4 KB-aligned offsets before appending the ontological index.
    let planned = writer
        .planned_entries()
        .map_err(|e| format!("Failed planning QBDL layout: {e}"))?;
    let mut index = OntologicalIndex::new(req.chronicle_did.clone(), req.maturity_tier);
    index.attested_solely_by_probabilistic_agent = req.attested_solely_by_probabilistic_agent;
    index.uses_legacy_hex_color_fallback = req.uses_legacy_hex_color_fallback;
    index.entities = req.entities.clone();
    index.meronymy_links = req.meronymy_links.clone();
    index.structural_cohorts = req.structural_cohorts.clone();
    index.waveband_coverage = req.waveband_coverage.clone();
    index.transduction_links = req.transduction_links.clone();

    for parcel in &req.tier_parcels {
        let Some(entry) = planned.iter().find(|e| e.key == parcel.entry_key) else {
            return Err(format!(
                "Planned QBDL layout missing tier parcel '{}'",
                parcel.entry_key
            ));
        };
        index.tier_chunk_table.push(TierChunkEntry {
            uri: parcel.uri.clone(),
            tier: parcel.tier,
            entry_key: entry.key.clone(),
            byte_offset: entry.offset,
            byte_length: entry.length,
            sha256_hex: bytes_to_hex(&entry.sha256),
        });
    }

    writer
        .add_ontological_index(&index)
        .map_err(|e| format!("OntologicalIndex admission failed: {e}"))?;
    let bundle_bytes = writer
        .build()
        .map_err(|e| format!("QBDL build failed: {e}"))?;
    let total_bytes = bundle_bytes.len() as u64;
    let digest = sha256_hex(&bundle_bytes);
    Ok(PackedChronicleHmc {
        bundle_bytes,
        ontological_index: index,
        total_bytes,
        sha256_hex: digest,
    })
}

/// Build a canonical multi-scale (`10^2 m -> 10^-3 m -> 10^-6 m`), 5-tier (`Tier-0..4`),
/// full-spectrum `.emf` + `.qac` Chronicle packaging request for verification & authoring.
pub fn build_reference_multiscale_chronicle_request(
    chronicle_did: &str,
    maturity_tier: CommonsMaturityTier,
    tier0_bytes: usize,
) -> ChroniclePackRequest {
    let tier0_len = tier0_bytes.max(4096);
    ChroniclePackRequest {
        chronicle_did: chronicle_did.to_string(),
        maturity_tier,
        attested_solely_by_probabilistic_agent: false,
        uses_legacy_hex_color_fallback: false,
        licence_profile: PC_PAYDOWN_PROVENANCE_TAG.to_string(),
        author_attribution: "Timothy Charles Holborn".to_string(),
        entities: vec![
            OntologicalEntityRecord {
                uri: "urn:qualia:stem-e:riparian-corridor".into(),
                kind: "STEM-E".into(),
                scale_min_m: 1e-6,
                scale_max_m: 250.0,
                cohort_ids: vec![1, 2],
            },
            OntologicalEntityRecord {
                uri: "urn:qualia:step:granite-cobble-reach".into(),
                kind: "STEP".into(),
                scale_min_m: 0.02,
                scale_max_m: 120.0,
                cohort_ids: vec![1, 2],
            },
        ],
        meronymy_links: vec![
            MeronymyLink {
                parent_uri: "urn:qualia:stem-e:riparian-corridor".into(),
                child_uri: "urn:qualia:step:granite-cobble-reach".into(),
                relation: "hasStructuralPart".into(),
                scale_min_m: 0.2,
                scale_max_m: 250.0,
            },
            MeronymyLink {
                parent_uri: "urn:qualia:step:granite-cobble-reach".into(),
                child_uri: "urn:qualia:stem-e:benthic-biofilm-mat".into(),
                relation: "hostsMicroOrganism".into(),
                scale_min_m: 2e-4,
                scale_max_m: 5e-3,
            },
            MeronymyLink {
                parent_uri: "urn:qualia:stem-e:benthic-biofilm-mat".into(),
                child_uri: "urn:qualia:stem-e:diatom-cell-sample".into(),
                relation: "hasCellularSample".into(),
                scale_min_m: 5e-7,
                scale_max_m: 2e-5,
            },
        ],
        tier_parcels: vec![
            TierParcelInput {
                uri: "urn:qualia:tier:0-reference-master".into(),
                tier: 0,
                entry_key: "tiers/tier0_reference_master.10d".into(),
                kind: "10d".into(),
                bytes: vec![0x10; tier0_len],
            },
            TierParcelInput {
                uri: "urn:qualia:tier:1-hero-near-field".into(),
                tier: 1,
                entry_key: "tiers/tier1_hero_near_field.10d".into(),
                kind: "10d".into(),
                bytes: vec![0x11; 262_144],
            },
            TierParcelInput {
                uri: "urn:qualia:tier:2-mid-range-detail".into(),
                tier: 2,
                entry_key: "tiers/tier2_mid_range_detail.10d".into(),
                kind: "10d".into(),
                bytes: vec![0x12; 131_072],
            },
            TierParcelInput {
                uri: "urn:qualia:tier:3-far-field-proxy".into(),
                tier: 3,
                entry_key: "tiers/tier3_far_field_proxy.10d".into(),
                kind: "10d".into(),
                bytes: vec![0x13; 32_768],
            },
            TierParcelInput {
                uri: "urn:qualia:tier:4-horizon-proxy".into(),
                tier: 4,
                entry_key: "tiers/tier4_horizon_proxy.10d".into(),
                kind: "10d".into(),
                bytes: vec![0x14; 8_192],
            },
        ],
        structural_cohorts: vec![
            StructuralCohortSelector {
                cohort_id: 1,
                q42_uri: "urn:qualia:q42:cohort:granite-boulder".into(),
                diameter_min_m: 0.45,
                diameter_max_m: 3.5,
                matter_id: 1001,
                semantic_instrument_uri: "urn:qualia:instrument:lithology-granite-v1".into(),
            },
            StructuralCohortSelector {
                cohort_id: 2,
                q42_uri: "urn:qualia:q42:cohort:river-cobble".into(),
                diameter_min_m: 0.03,
                diameter_max_m: 0.25,
                matter_id: 1002,
                semantic_instrument_uri: "urn:qualia:instrument:fluvial-cobble-v1".into(),
            },
        ],
        waveband_coverage: vec![
            WavebandCoverageDescriptor {
                wave_domain: WavebandDomain::ElectromagneticEmf,
                min_freq_hz: 2.5e13,
                max_freq_hz: 1.0e15,
                representation: "emf-lwir-vis-uv-spectral-v1".into(),
                provenance_uri: "urn:qualia:prov:spectral-survey-v1".into(),
            },
            WavebandCoverageDescriptor {
                wave_domain: WavebandDomain::MechanicalAcousticQac,
                min_freq_hz: 0.1,
                max_freq_hz: 96_000.0,
                representation: "qac-infrasound-audible-ultrasound-v1".into(),
                provenance_uri: "urn:qualia:prov:hydrophone-array-v1".into(),
            },
        ],
        transduction_links: vec![WaveTransductionLink {
            emf_uri: "urn:qualia:emf:riffle-surface-glint".into(),
            qac_uri: "urn:qualia:qac:riffle-bubble-cavitation".into(),
            transducer_kind: "hydrodynamic-free-surface-coupling".into(),
        }],
        extra_parcels: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::bundle::{
        read_ontological_index_via_range, BundleReader, CountingByteRangeReader,
        BUNDLE_PAGE_ALIGN_4096,
    };

    #[test]
    fn packager_emits_zero_drift_4096_chronicle_readable_via_small_range_fetches() {
        let req = build_reference_multiscale_chronicle_request(
            "did:q42:chronicle:hypermedia-packager-test",
            CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled,
            1_703_936, // > 2 MiB total with Tier-1..4
        );
        let packed = package_canonical_chronicle_hmc(&req).unwrap();
        assert!(packed.total_bytes >= 2 * 1024 * 1024);

        let mut counting = CountingByteRangeReader::new(packed.bundle_bytes.as_slice());
        let read = read_ontological_index_via_range(&mut counting, 32_768).unwrap();
        assert!(counting.bytes_read() < 32_768);
        assert_eq!(read.index.tier_chunk_table.len(), 5);
        for chunk in &read.index.tier_chunk_table {
            assert_eq!(chunk.byte_offset % BUNDLE_PAGE_ALIGN_4096 as u64, 0);
        }
        assert_eq!(read.index.select_meronymy_for_micro_lens(100.0).len(), 1);
        assert_eq!(read.index.select_meronymy_for_micro_lens(1e-3).len(), 1);
        assert_eq!(read.index.select_meronymy_for_micro_lens(1e-6).len(), 1);

        let reader = BundleReader::parse(&packed.bundle_bytes).unwrap();
        let prov: serde_json::Value =
            serde_json::from_slice(reader.get(CHRONICLE_PROVENANCE_ENTRY_KEY).unwrap()).unwrap();
        assert_eq!(prov["licence_profile"], PC_PAYDOWN_PROVENANCE_TAG);
    }

    #[test]
    fn packager_fails_closed_on_m2_or_m3_maturity_violations() {
        let mut req = build_reference_multiscale_chronicle_request(
            "did:q42:chronicle:m2-rejected",
            CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled,
            4096,
        );
        req.attested_solely_by_probabilistic_agent = true;
        assert!(package_canonical_chronicle_hmc(&req).is_err());

        req.attested_solely_by_probabilistic_agent = false;
        req.uses_legacy_hex_color_fallback = true;
        req.maturity_tier = CommonsMaturityTier::M3SpecialistAndCommunityAttestedBenchmark;
        assert!(package_canonical_chronicle_hmc(&req).is_err());
    }
}
