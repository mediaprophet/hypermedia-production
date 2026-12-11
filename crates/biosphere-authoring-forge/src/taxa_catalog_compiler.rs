//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Data-driven flora/fauna biophysical and `Q42EMF64` optical compilers plus authored-review
//! verification checklists (`taxa_catalog_compiler.rs`). Accepts caller-supplied slices or UTF-8
//! JSON payloads without embedding static species tables or workspace paths.

use crate::botanical_morph_hydraulics::{LeafSpectralPigments, eval_prospect_leaf_emf_bands};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Deterministic 64-bit FNV-1a subject hash for taxon IRIs and ontology tokens.
#[inline]
pub const fn fnv1a_64(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut i = 0usize;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3_u64);
        i += 1;
    }
    hash
}

/// Declarative flora manifest entry supplied by external data or JSON catalogs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloraTaxonManifestEntry {
    pub taxon_slug: String,
    pub scientific_name: String,
    pub family: String,
    pub stratum: String,
    pub max_height_m: f32,
    pub canopy_width_m: f32,
    pub wood_density_kg_m3: f32,
    pub sla_m2_per_kg: f32,
    /// Chlorophyll a+b surface density (`ug/cm^2`) for `Q42EMF64` leaf reflectance.
    pub leaf_chlorophyll_ug_cm2: f32,
    /// Equivalent leaf water thickness (`cm`) for `Q42EMF64` SWIR absorption.
    pub leaf_water_ewt_cm: f32,
    /// Leaf dry matter per unit area (`g/cm^2`) for `Q42EMF64` structural scattering.
    pub leaf_dry_matter_g_cm2: f32,
    pub fire_strategy: String,
}

/// Declarative fauna manifest entry supplied by external data or JSON catalogs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FaunaTaxonManifestEntry {
    pub taxon_slug: String,
    pub scientific_name: String,
    pub common_name: String,
    #[serde(alias = "class")]
    pub taxonomic_class: String,
    #[serde(alias = "order")]
    pub taxonomic_order: String,
    pub biomechanical_archetype: String,
    pub adult_mass_kg: f32,
    pub body_length_m: f32,
    pub trophic_guild: String,
    pub activity_cycle: String,
    pub habitat_stratum: String,
}

/// Kingdom discriminant for compiled biophysical profiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaxonKingdom {
    Flora,
    Fauna,
}

/// Compiled biophysical, optical, allometric, and LOD profile for one taxon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaxonBiophysicalProfile {
    pub kingdom: TaxonKingdom,
    pub taxon_slug: String,
    pub scientific_name: String,
    pub subject_hash: u64,
    /// 6-band `[UV 360nm, Blue 450nm, Green 550nm, Red 660nm, NIR 850nm, SWIR 1600nm]` reflectance.
    pub q42_emf64_6band_refl: Option<[f32; 6]>,
    pub red_edge_inflection_nm: Option<f32>,
    pub allometric_scale_coeff: f32,
    pub natural_frequency_hz: f32,
    pub joint_or_branch_budget: u32,
    pub kleiber_bmr_watts: Option<f32>,
    pub lod_budgets_tris: [u32; 4],
    pub profile_sha256_hex: String,
}

/// Compiled catalog envelope containing validated taxon profiles and a canonical SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompiledTaxonCatalog {
    pub kingdom: TaxonKingdom,
    pub entry_count: usize,
    pub profiles: Vec<TaxonBiophysicalProfile>,
    pub catalog_sha256_hex: String,
}

/// Authored review and delivery-target readiness checklist for one taxon profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesAuthoredReviewChecklist {
    pub taxon_slug: String,
    pub subject_hash: u64,
    pub has_taxonomy_binding: bool,
    pub has_biophysical_bounds_verified: bool,
    pub has_q42_emf64_signature: bool,
    pub has_multi_tier_lod_budget: bool,
    pub has_provenance_sha256: bool,
    pub film_profile_ready: bool,
    pub open_world_game_profile_ready: bool,
    pub cartoon_profile_ready: bool,
    pub source_revision: u64,
    pub source_sha256: String,
    pub open_gaps: Vec<String>,
}

/// Verification receipt produced by [`verify_species_authored_review`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoredReviewVerificationReport {
    pub taxon_slug: String,
    pub subject_hash: u64,
    pub technical_gates_passed: bool,
    pub all_delivery_targets_ready: bool,
    pub checklist_digest_sha256_hex: String,
}

/// Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` flora manifest.
pub fn parse_flora_catalog_json(json_str: &str) -> Result<Vec<FloraTaxonManifestEntry>, String> {
    let val: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid flora JSON: {e}"))?;
    let target = if val.is_array() {
        val
    } else if let Some(arr) = val
        .get("taxa")
        .or_else(|| val.get("species"))
        .or_else(|| val.get("entries"))
    {
        arr.clone()
    } else {
        return Err(
            "Flora JSON must be an array or an object with `taxa`/`species`/`entries`".into(),
        );
    };
    serde_json::from_value(target).map_err(|e| format!("Flora entry schema mismatch: {e}"))
}

/// Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` fauna manifest.
pub fn parse_fauna_catalog_json(json_str: &str) -> Result<Vec<FaunaTaxonManifestEntry>, String> {
    let val: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid fauna JSON: {e}"))?;
    let target = if val.is_array() {
        val
    } else if let Some(arr) = val
        .get("taxa")
        .or_else(|| val.get("species"))
        .or_else(|| val.get("entries"))
    {
        arr.clone()
    } else {
        return Err(
            "Fauna JSON must be an array or an object with `taxa`/`species`/`entries`".into(),
        );
    };
    serde_json::from_value(target).map_err(|e| format!("Fauna entry schema mismatch: {e}"))
}

fn validate_flora_entry(entry: &FloraTaxonManifestEntry) -> Result<(), String> {
    let slug = entry.taxon_slug.trim();
    if slug.is_empty()
        || entry.scientific_name.trim().is_empty()
        || entry.family.trim().is_empty()
        || entry.stratum.trim().is_empty()
        || entry.fire_strategy.trim().is_empty()
    {
        return Err(format!(
            "Flora taxon `{slug}` has empty required metadata field"
        ));
    }
    if !entry.max_height_m.is_finite() || entry.max_height_m <= 0.0 || entry.max_height_m > 120.0 {
        return Err(format!(
            "Flora taxon `{slug}` max_height_m ({}) outside physical bounds (0, 120]",
            entry.max_height_m
        ));
    }
    if !entry.canopy_width_m.is_finite()
        || entry.canopy_width_m <= 0.0
        || entry.canopy_width_m > 80.0
    {
        return Err(format!(
            "Flora taxon `{slug}` canopy_width_m ({}) outside physical bounds (0, 80]",
            entry.canopy_width_m
        ));
    }
    if !entry.wood_density_kg_m3.is_finite() || !(40.0..=1500.0).contains(&entry.wood_density_kg_m3)
    {
        return Err(format!(
            "Flora taxon `{slug}` wood_density_kg_m3 ({}) outside [40, 1500]",
            entry.wood_density_kg_m3
        ));
    }
    if !entry.sla_m2_per_kg.is_finite() || entry.sla_m2_per_kg <= 0.5 || entry.sla_m2_per_kg > 100.0
    {
        return Err(format!(
            "Flora taxon `{slug}` sla_m2_per_kg ({}) outside (0.5, 100]",
            entry.sla_m2_per_kg
        ));
    }
    if !entry.leaf_chlorophyll_ug_cm2.is_finite()
        || !(0.0..=120.0).contains(&entry.leaf_chlorophyll_ug_cm2)
    {
        return Err(format!(
            "Flora taxon `{slug}` leaf_chlorophyll_ug_cm2 ({}) outside [0, 120]",
            entry.leaf_chlorophyll_ug_cm2
        ));
    }
    if !entry.leaf_water_ewt_cm.is_finite()
        || entry.leaf_water_ewt_cm <= 0.0005
        || entry.leaf_water_ewt_cm > 0.25
    {
        return Err(format!(
            "Flora taxon `{slug}` leaf_water_ewt_cm ({}) outside (0.0005, 0.25]",
            entry.leaf_water_ewt_cm
        ));
    }
    if !entry.leaf_dry_matter_g_cm2.is_finite()
        || entry.leaf_dry_matter_g_cm2 <= 0.0005
        || entry.leaf_dry_matter_g_cm2 > 0.10
    {
        return Err(format!(
            "Flora taxon `{slug}` leaf_dry_matter_g_cm2 ({}) outside (0.0005, 0.10]",
            entry.leaf_dry_matter_g_cm2
        ));
    }
    Ok(())
}

fn validate_fauna_entry(entry: &FaunaTaxonManifestEntry) -> Result<(), String> {
    let slug = entry.taxon_slug.trim();
    if slug.is_empty()
        || entry.scientific_name.trim().is_empty()
        || entry.common_name.trim().is_empty()
        || entry.taxonomic_class.trim().is_empty()
        || entry.taxonomic_order.trim().is_empty()
        || entry.biomechanical_archetype.trim().is_empty()
        || entry.trophic_guild.trim().is_empty()
        || entry.activity_cycle.trim().is_empty()
        || entry.habitat_stratum.trim().is_empty()
    {
        return Err(format!(
            "Fauna taxon `{slug}` has empty required metadata field"
        ));
    }
    if !entry.adult_mass_kg.is_finite()
        || entry.adult_mass_kg <= 0.0
        || entry.adult_mass_kg > 200_000.0
    {
        return Err(format!(
            "Fauna taxon `{slug}` adult_mass_kg ({}) outside (0, 200000]",
            entry.adult_mass_kg
        ));
    }
    if !entry.body_length_m.is_finite() || entry.body_length_m <= 0.0 || entry.body_length_m > 35.0
    {
        return Err(format!(
            "Fauna taxon `{slug}` body_length_m ({}) outside (0, 35]",
            entry.body_length_m
        ));
    }
    let len3 = entry.body_length_m * entry.body_length_m * entry.body_length_m;
    let apparent_density = entry.adult_mass_kg / len3.max(1e-9);
    if apparent_density > 25_000.0 {
        return Err(format!(
            "Fauna taxon `{slug}` violates physical mass-to-volume allometric bound ({apparent_density:.1} kg/m^3)"
        ));
    }
    Ok(())
}

/// Validates and compiles a caller-supplied flora slice into biophysical + `Q42EMF64` profiles.
pub fn compile_flora_catalog_manifest(
    entries: &[FloraTaxonManifestEntry],
) -> Result<CompiledTaxonCatalog, String> {
    let mut seen = BTreeSet::new();
    let mut profiles = Vec::with_capacity(entries.len());

    for entry in entries {
        validate_flora_entry(entry)?;
        if !seen.insert(entry.taxon_slug.clone()) {
            return Err(format!("Duplicate flora taxon_slug `{}`", entry.taxon_slug));
        }

        let iri = format!("urn:qualia:taxon:{}", entry.taxon_slug);
        let subject_hash = fnv1a_64(&iri);

        let mut leaf = LeafSpectralPigments {
            chl_ug_cm2: entry.leaf_chlorophyll_ug_cm2,
            car_ug_cm2: (entry.leaf_chlorophyll_ug_cm2 * 0.22).clamp(1.0, 25.0),
            ant_ug_cm2: 1.0,
            water_ewt_cm: entry.leaf_water_ewt_cm,
            dry_matter_g_cm2: entry.leaf_dry_matter_g_cm2,
            structure_n: 1.8,
            red_edge_nm: 720.0,
            refl_bands: [0.0; 4],
            senescence_rate: 0.0,
        };
        let mut refl_6 = [0.0_f32; 6];
        let mut trans_6 = [0.0_f32; 6];
        eval_prospect_leaf_emf_bands(&mut leaf, 0.0, 0.0, &mut refl_6, &mut trans_6);

        // Pipe-model allometric stem-slenderness scaling coefficient and modal wind eigenfrequency.
        let allometric_scale_coeff =
            (entry.canopy_width_m / entry.max_height_m.max(0.1)).clamp(0.05, 4.0);
        let stiffness_factor = (entry.wood_density_kg_m3 / 750.0).sqrt();
        let natural_frequency_hz =
            ((1.85 / entry.max_height_m.max(0.25).sqrt()) * stiffness_factor).clamp(0.15, 12.0);
        let lod0_tris = if entry.max_height_m > 25.0 {
            48_000
        } else if entry.max_height_m > 8.0 {
            24_000
        } else {
            6_400
        };
        let lod_budgets_tris = [lod0_tris, lod0_tris / 4, lod0_tris / 16, 64];
        let branch_budget = ((entry.max_height_m * 14.0).round() as u32).clamp(24, 512);

        let mut profile = TaxonBiophysicalProfile {
            kingdom: TaxonKingdom::Flora,
            taxon_slug: entry.taxon_slug.clone(),
            scientific_name: entry.scientific_name.clone(),
            subject_hash,
            q42_emf64_6band_refl: Some(refl_6),
            red_edge_inflection_nm: Some(leaf.red_edge_nm),
            allometric_scale_coeff,
            natural_frequency_hz,
            joint_or_branch_budget: branch_budget,
            kleiber_bmr_watts: None,
            lod_budgets_tris,
            profile_sha256_hex: String::new(),
        };
        profile.profile_sha256_hex = hash_profile_sha256(&profile);
        profiles.push(profile);
    }

    let catalog_sha256_hex = hash_catalog_sha256(TaxonKingdom::Flora, &profiles);
    Ok(CompiledTaxonCatalog {
        kingdom: TaxonKingdom::Flora,
        entry_count: profiles.len(),
        profiles,
        catalog_sha256_hex,
    })
}

/// Validates and compiles a caller-supplied fauna slice into biomechanical & allometric profiles.
pub fn compile_fauna_catalog_manifest(
    entries: &[FaunaTaxonManifestEntry],
) -> Result<CompiledTaxonCatalog, String> {
    let mut seen = BTreeSet::new();
    let mut profiles = Vec::with_capacity(entries.len());

    for entry in entries {
        validate_fauna_entry(entry)?;
        if !seen.insert(entry.taxon_slug.clone()) {
            return Err(format!("Duplicate fauna taxon_slug `{}`", entry.taxon_slug));
        }

        let iri = format!("urn:qualia:taxon:{}", entry.taxon_slug);
        let subject_hash = fnv1a_64(&iri);
        let kleiber_bmr_watts = 3.4 * entry.adult_mass_kg.powf(0.75);
        let natural_frequency_hz =
            (2.6 * entry.adult_mass_kg.max(1e-4).powf(-0.18)).clamp(0.4, 18.0);
        let allometric_scale_coeff =
            (entry.adult_mass_kg.powf(0.333_333) / entry.body_length_m).clamp(0.05, 5.0);

        let arch_lc = entry.biomechanical_archetype.to_ascii_lowercase();
        let joint_budget = if arch_lc.contains("serpent")
            || arch_lc.contains("macropod")
            || arch_lc.contains("squamate")
            || arch_lc.contains("dasyurid")
        {
            18
        } else if arch_lc.contains("arthropod") || arch_lc.contains("hexapod") {
            24
        } else {
            16
        };

        let lod0_tris = if entry.adult_mass_kg >= 10.0 {
            36_000
        } else if entry.adult_mass_kg >= 0.5 {
            18_000
        } else {
            8_000
        };

        let mut profile = TaxonBiophysicalProfile {
            kingdom: TaxonKingdom::Fauna,
            taxon_slug: entry.taxon_slug.clone(),
            scientific_name: entry.scientific_name.clone(),
            subject_hash,
            q42_emf64_6band_refl: None,
            red_edge_inflection_nm: None,
            allometric_scale_coeff,
            natural_frequency_hz,
            joint_or_branch_budget: joint_budget,
            kleiber_bmr_watts: Some(kleiber_bmr_watts),
            lod_budgets_tris: [lod0_tris, lod0_tris / 4, lod0_tris / 16, 48],
            profile_sha256_hex: String::new(),
        };
        profile.profile_sha256_hex = hash_profile_sha256(&profile);
        profiles.push(profile);
    }

    let catalog_sha256_hex = hash_catalog_sha256(TaxonKingdom::Fauna, &profiles);
    Ok(CompiledTaxonCatalog {
        kingdom: TaxonKingdom::Fauna,
        entry_count: profiles.len(),
        profiles,
        catalog_sha256_hex,
    })
}

/// Builds an initial unaccepted [`SpeciesAuthoredReviewChecklist`] bound to a compiled profile.
pub fn build_default_review_checklist(
    profile: &TaxonBiophysicalProfile,
    source_revision: u64,
    source_sha256: &str,
) -> SpeciesAuthoredReviewChecklist {
    SpeciesAuthoredReviewChecklist {
        taxon_slug: profile.taxon_slug.clone(),
        subject_hash: profile.subject_hash,
        has_taxonomy_binding: !profile.scientific_name.trim().is_empty(),
        has_biophysical_bounds_verified: profile.allometric_scale_coeff.is_finite()
            && profile.natural_frequency_hz.is_finite(),
        has_q42_emf64_signature: match profile.kingdom {
            TaxonKingdom::Flora => profile.q42_emf64_6band_refl.is_some(),
            TaxonKingdom::Fauna => true,
        },
        has_multi_tier_lod_budget: profile.lod_budgets_tris[0] >= profile.lod_budgets_tris[1]
            && profile.lod_budgets_tris[1] >= profile.lod_budgets_tris[2]
            && profile.lod_budgets_tris[2] >= profile.lod_budgets_tris[3],
        has_provenance_sha256: source_sha256.len() == 64
            && source_sha256.bytes().all(|b| b.is_ascii_hexdigit()),
        film_profile_ready: false,
        open_world_game_profile_ready: false,
        cartoon_profile_ready: false,
        source_revision,
        source_sha256: source_sha256.to_string(),
        open_gaps: vec!["Awaiting human visual review of film, game, and stylized profiles".into()],
    }
}

/// Verifies a [`SpeciesAuthoredReviewChecklist`] against its [`TaxonBiophysicalProfile`] fail-closed.
pub fn verify_species_authored_review(
    profile: &TaxonBiophysicalProfile,
    checklist: &SpeciesAuthoredReviewChecklist,
) -> Result<AuthoredReviewVerificationReport, String> {
    if checklist.taxon_slug != profile.taxon_slug {
        return Err(format!(
            "Review checklist taxon_slug `{}` does not match profile `{}`",
            checklist.taxon_slug, profile.taxon_slug
        ));
    }
    if checklist.subject_hash != profile.subject_hash {
        return Err("Review checklist subject_hash mismatch".into());
    }
    if checklist.source_revision == 0 {
        return Err("Review checklist requires source_revision >= 1".into());
    }
    if checklist.source_sha256.len() != 64
        || !checklist
            .source_sha256
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    {
        return Err("Review checklist requires 64-char hex source_sha256".into());
    }

    let technical_gates_passed = checklist.has_taxonomy_binding
        && checklist.has_biophysical_bounds_verified
        && checklist.has_q42_emf64_signature
        && checklist.has_multi_tier_lod_budget
        && checklist.has_provenance_sha256;

    if !technical_gates_passed {
        return Err(format!(
            "Authored review technical gates incomplete for `{}`",
            checklist.taxon_slug
        ));
    }

    let all_delivery_targets_ready = checklist.film_profile_ready
        && checklist.open_world_game_profile_ready
        && checklist.cartoon_profile_ready;

    if all_delivery_targets_ready && !checklist.open_gaps.is_empty() {
        return Err("Cannot declare all delivery targets ready while open_gaps remain".into());
    }

    let payload = serde_json::to_vec(checklist)
        .map_err(|e| format!("Failed to serialize review checklist: {e}"))?;
    let digest = Sha256::digest(&payload);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }

    Ok(AuthoredReviewVerificationReport {
        taxon_slug: checklist.taxon_slug.clone(),
        subject_hash: checklist.subject_hash,
        technical_gates_passed,
        all_delivery_targets_ready,
        checklist_digest_sha256_hex: hex,
    })
}

fn hash_profile_sha256(profile: &TaxonBiophysicalProfile) -> String {
    let mut hasher = Sha256::new();
    hasher.update(profile.taxon_slug.as_bytes());
    hasher.update(profile.scientific_name.as_bytes());
    hasher.update(profile.subject_hash.to_le_bytes());
    hasher.update(profile.allometric_scale_coeff.to_le_bytes());
    hasher.update(profile.natural_frequency_hz.to_le_bytes());
    hasher.update(profile.joint_or_branch_budget.to_le_bytes());
    if let Some(bands) = profile.q42_emf64_6band_refl {
        for b in bands {
            hasher.update(b.to_le_bytes());
        }
    }
    for tris in profile.lod_budgets_tris {
        hasher.update(tris.to_le_bytes());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn hash_catalog_sha256(kingdom: TaxonKingdom, profiles: &[TaxonBiophysicalProfile]) -> String {
    let mut hasher = Sha256::new();
    hasher.update([match kingdom {
        TaxonKingdom::Flora => 1,
        TaxonKingdom::Fauna => 2,
    }]);
    hasher.update((profiles.len() as u64).to_le_bytes());
    for p in profiles {
        hasher.update(p.profile_sha256_hex.as_bytes());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flora_catalog_json_parses_validates_and_computes_q42_emf64_bands() {
        let json_payload = r#"{
            "species": [
                {
                    "taxon_slug": "sample-white-gum",
                    "scientific_name": "Eucalyptus samplea",
                    "family": "Myrtaceae",
                    "stratum": "canopy",
                    "max_height_m": 24.0,
                    "canopy_width_m": 11.0,
                    "wood_density_kg_m3": 860.0,
                    "sla_m2_per_kg": 6.8,
                    "leaf_chlorophyll_ug_cm2": 58.0,
                    "leaf_water_ewt_cm": 0.018,
                    "leaf_dry_matter_g_cm2": 0.011,
                    "fire_strategy": "epicormic_resprouter"
                }
            ]
        }"#;
        let entries = parse_flora_catalog_json(json_payload).unwrap();
        let catalog = compile_flora_catalog_manifest(&entries).unwrap();
        assert_eq!(catalog.entry_count, 1);
        let prof = &catalog.profiles[0];
        assert_eq!(
            prof.subject_hash,
            fnv1a_64("urn:qualia:taxon:sample-white-gum")
        );
        let refl = prof
            .q42_emf64_6band_refl
            .expect("Q42EMF64 6-band reflectance");
        assert!(
            refl[4] > refl[3],
            "Healthy leaf NIR reflectance must exceed Red reflectance"
        );
        assert!(prof.red_edge_inflection_nm.unwrap() > 710.0);

        let rev_sha = "a".repeat(64);
        let checklist = build_default_review_checklist(prof, 1, &rev_sha);
        let report = verify_species_authored_review(prof, &checklist).unwrap();
        assert!(report.technical_gates_passed);
        assert!(!report.all_delivery_targets_ready);
    }

    #[test]
    fn fauna_catalog_compiler_rejects_impossible_allometry_and_verifies_valid_entry() {
        let valid_json = r#"[
            {
                "taxon_slug": "sample-macropod",
                "scientific_name": "Macropus examplei",
                "common_name": "Sample Wallaby",
                "class": "Mammalia",
                "order": "Diprotodontia",
                "biomechanical_archetype": "macropod_saltatorial",
                "adult_mass_kg": 22.0,
                "body_length_m": 1.15,
                "trophic_guild": "herbivore",
                "activity_cycle": "crepuscular",
                "habitat_stratum": "ground"
            }
        ]"#;
        let mut entries = parse_fauna_catalog_json(valid_json).unwrap();
        let catalog = compile_fauna_catalog_manifest(&entries).unwrap();
        assert_eq!(catalog.entry_count, 1);
        let prof = &catalog.profiles[0];
        assert_eq!(prof.joint_or_branch_budget, 18);
        assert!(prof.kleiber_bmr_watts.unwrap() > 30.0);

        let rev_sha = "b".repeat(64);
        let mut checklist = build_default_review_checklist(prof, 2, &rev_sha);
        checklist.film_profile_ready = true;
        checklist.open_world_game_profile_ready = true;
        checklist.cartoon_profile_ready = true;
        // Must fail while open_gaps is still non-empty.
        assert!(verify_species_authored_review(prof, &checklist).is_err());

        checklist.open_gaps.clear();
        let report = verify_species_authored_review(prof, &checklist).unwrap();
        assert!(report.all_delivery_targets_ready);

        // Physically impossible density (100 kg in 0.05 m) must fail validation.
        entries[0].adult_mass_kg = 100.0;
        entries[0].body_length_m = 0.05;
        assert!(compile_fauna_catalog_manifest(&entries).is_err());
    }
}
