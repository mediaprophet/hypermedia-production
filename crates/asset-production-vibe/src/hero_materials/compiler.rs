// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! WP-SOTA-19 Phase 2 — Batch Procedural Material DAG, Tiled KTX2/EXR16 SVT, `MAT5`+`MM64`
//! `.10d` & Canonical 4 KB-Aligned `QBDL` v1 `.hmc` Chronicle Compiler.

use super::catalog::{validate_hero_material, HeroMaterialEntry};
use super::vertical_slice_mesh::build_material_preview_sphere_mesh;
use crate::surface_procedural_and_bake::hmc_chronicle_packager::{
    package_canonical_chronicle_hmc, ChroniclePackRequest, PackedChronicleHmc, TierParcelInput,
    PC_PAYDOWN_PROVENANCE_TAG,
};
use crate::surface_procedural_and_bake::svt_dag_cook::{
    cook_exr_16bit_layer, cook_svt_ktx2_pyramid, SvtPbrChannel,
};
use crate::surface_procedural_and_bake::svt_dag_recipe::HardwareDensityTier;
use crate::surface_procedural_and_bake::svt_exr::decode_openexr2_rgba16f;
use crate::surface_procedural_and_bake::svt_ktx2::decode_and_validate_svt_ktx2;
use qualia_core_db::bundle::{
    OntologicalEntityRecord, StructuralCohortSelector, WaveTransductionLink,
    WavebandCoverageDescriptor, WavebandDomain,
};
use qualia_core_db::container_10d::{
    attach_material_section, attach_texture_coordinate_section,
    decode_mat5_matter_emf_sidecar_into, encode_mat5_matter_emf_sidecar,
    mat5_matter_emf_encoded_len, Mat5MatterEmfBinding, MaterialRecord, SubmeshRange,
    MM64_FLAG_SOLAR_THERMAL_COUPLED,
};
use qualia_core_db::render::asset_package::{exr_texture_hmc_key, svt_texture_hmc_key};
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
    Compile10dExtras,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub use super::vertical_slice_compile::FrozenCohortDescriptor;

/// Compilation options parameterized by hardware density tier (`H0`–`H6`) so every tier
/// cooks deterministically from the exact same immutable Master DAG recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroCompileOptions {
    pub density_tier: HardwareDensityTier,
    /// Resident KTX2 base pyramid resolution (power of two `64..=2048`).
    pub resident_base_res: u32,
    /// SVT tile size (`64`, `128`, or `256`).
    pub tile_size: u32,
    /// Whether to also cook and seal a lossless 16-bit half-float OpenEXR 2.0 master layer.
    pub include_exr16_master: bool,
}

impl HeroCompileOptions {
    /// Fast bounded-tile preset for unit/CI tests while preserving target virtual dimensions.
    pub fn fast_for_tier(density_tier: HardwareDensityTier) -> Self {
        Self {
            density_tier,
            resident_base_res: 64,
            tile_size: 64,
            include_exr16_master: matches!(
                density_tier,
                HardwareDensityTier::H4 | HardwareDensityTier::H5 | HardwareDensityTier::H6
            ),
        }
    }

    /// Production tile-pyramid preset (`256`-px tiles) capped cleanly to resident KTX2 bounds.
    pub fn production_for_tier(density_tier: HardwareDensityTier) -> Self {
        let base_res = density_tier.target_resolution().min(2048);
        Self {
            density_tier,
            resident_base_res: base_res,
            tile_size: 256.min(base_res),
            include_exr16_master: matches!(
                density_tier,
                HardwareDensityTier::H4 | HardwareDensityTier::H5 | HardwareDensityTier::H6
            ),
        }
    }
}

/// Compiled canonical `QBDL` v1 `.hmc` Chronicle for a single hero material.
#[derive(Debug, Clone)]
pub struct CompiledHeroMaterialHmc {
    pub material_id: String,
    pub family: String,
    pub density_tier: HardwareDensityTier,
    pub master_dag_sha256: String,
    pub albedo_ktx2_digest: [u8; 32],
    pub normal_height_ktx2_digest: [u8; 32],
    pub orm_ktx2_digest: [u8; 32],
    pub exr16_digest: Option<[u8; 32]>,
    pub albedo_ktx2_sha256: String,
    pub normal_height_ktx2_sha256: String,
    pub orm_ktx2_sha256: String,
    pub exr16_sha256: Option<String>,
    pub mm64_binding: Mat5MatterEmfBinding,
    pub container_10d_bytes: Vec<u8>,
    pub packed_hmc: PackedChronicleHmc,
}

/// Batch compilation result for any subset or all 32 hero materials.
#[derive(Debug, Clone)]
pub struct CompiledHeroBatch {
    pub compiled_materials: Vec<CompiledHeroMaterialHmc>,
    pub catalog_manifest_json: Vec<u8>,
    pub catalog_manifest_sha256: String,
}

/// Compiled canonical `QBDL` v1 `.hmc` Chronicle for the Phase 3 Reference Vertical Slice.
#[derive(Debug, Clone)]
pub struct CompiledVerticalSliceHmc {
    pub place_did: String,
    pub cohort_descriptors: Vec<FrozenCohortDescriptor>,
    pub thermal_mm64_bindings: Vec<Mat5MatterEmfBinding>,
    pub thermal_mm64_bytes: Vec<u8>,
    pub descriptor_json: Vec<u8>,
    pub packed_hmc: PackedChronicleHmc,
}

pub(super) fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Convert a [`HeroMaterialEntry`] into a canonical `MAT5` [`MaterialRecord`] + validated
/// [`Mat5MatterEmfBinding`] (`MM64`) with emergent linear RGB albedo and KTX2 digests.
pub fn build_mat5_and_mm64_binding(
    entry: &HeroMaterialEntry,
    albedo_digest: [u8; 32],
    normal_digest: [u8; 32],
    orm_digest: [u8; 32],
) -> Result<(MaterialRecord, Mat5MatterEmfBinding), String> {
    let mat_id = u64::from(entry.numeric_matter_id);
    let vis_rgb = entry.optical_bands.visible_linear_rgb();
    let m5 = &entry.mat5;
    let mat = MaterialRecord {
        id: mat_id,
        base_color: [vis_rgb[0], vis_rgb[1], vis_rgb[2], 1.0],
        metallic: m5.base_metallic,
        roughness: m5.base_roughness,
        base_color_texture: albedo_digest,
        normal_texture: normal_digest,
        metallic_roughness_texture: orm_digest,
        occlusion_texture: orm_digest,
        clearcoat_weight: m5.clearcoat_weight,
        clearcoat_roughness: m5.clearcoat_roughness,
        clearcoat_ior: m5.clearcoat_ior,
        subsurface_weight: m5.subsurface_weight,
        subsurface_radius_rgb: m5.subsurface_radius_rgb,
        subsurface_anisotropy: m5.subsurface_anisotropy,
        sheen_color: m5.sheen_color,
        sheen_roughness: m5.sheen_roughness,
        anisotropy_strength: m5.anisotropy_strength,
        anisotropy_rotation: m5.anisotropy_rotation,
        transmission_weight: m5.transmission_weight,
        ior: m5.ior,
        attenuation_color: m5.attenuation_color,
        attenuation_distance: m5.attenuation_distance,
        thin_walled: m5.thin_walled,
        thin_film_nm: m5.thin_film_nm,
        height_scale: m5.height_scale,
        detail_scale_m: m5.detail_scale_m,
        detail_normal_strength: m5.detail_normal_strength,
        detail_roughness_strength: m5.detail_roughness_strength,
        normal_alpha_height: m5.normal_alpha_height,
        occlusion_red_height: m5.occlusion_red_height,
        ..MaterialRecord::legacy_default()
    };

    let binding = Mat5MatterEmfBinding {
        material_id: mat_id,
        flags: MM64_FLAG_SOLAR_THERMAL_COUPLED,
        waveband_profile_id: entry.initial_wave.waveband_profile_id,
        matter64: entry.matter64,
        emf_wave_state: entry.initial_wave,
        optical_bands: entry.optical_bands,
    };
    binding
        .validate(0)
        .map_err(|e| format!("MM64 binding validation failed for `{}`: {e:?}", entry.material_id))?;
    Ok((mat, binding))
}

pub(super) fn encode_mm64_checked(bindings: &[Mat5MatterEmfBinding]) -> Result<Vec<u8>, String> {
    if bindings.is_empty() {
        return Err("MM64 sidecar encoding requires at least one binding".into());
    }
    let encoded_len = mat5_matter_emf_encoded_len(bindings.len())
        .ok_or("Invalid MM64 binding count for sidecar encoding")?;
    let mut bytes = vec![0u8; encoded_len];
    encode_mat5_matter_emf_sidecar(bindings, &mut bytes)
        .map_err(|e| format!("MM64 encode failed: {e:?}"))?;
    let mut roundtrip = vec![bindings[0]; bindings.len()];
    let decoded_count = decode_mat5_matter_emf_sidecar_into(&bytes, &mut roundtrip)
        .map_err(|e| format!("MM64 decode verification failed: {e:?}"))?;
    if decoded_count != bindings.len() || roundtrip != bindings {
        return Err("MM64 round-trip mismatch".into());
    }
    Ok(bytes)
}

/// Compile a single validated [`HeroMaterialEntry`] into tiled KTX2 SVT pyramids, optional
/// 16-bit lossless OpenEXR master layer, `MAT5`+`HOLO` `.10d` swatch, `MM64` sidecar, and
/// a 4 KB-aligned canonical `QBDL` v1 `.hmc` Chronicle with `qhmc:OntologicalIndex`.
pub fn compile_hero_material_to_hmc(
    entry: &HeroMaterialEntry,
    options: HeroCompileOptions,
) -> Result<CompiledHeroMaterialHmc, String> {
    validate_hero_material(entry)?;

    let master_dag_json = entry.dag_recipe.to_canonical_json_bytes()?;
    let master_dag_sha256 = entry.dag_recipe.sha256_hex()?;
    let dag_entry_key = entry.dag_recipe.hmc_entry_key()?;

    let target_virtual = options.density_tier.target_resolution();
    let tier_profile = options.density_tier.tier_profile();

    let albedo_ktx2 = cook_svt_ktx2_pyramid(
        &entry.dag_recipe,
        options.resident_base_res,
        target_virtual,
        target_virtual,
        options.tile_size,
        tier_profile,
        SvtPbrChannel::Albedo,
    )?;
    decode_and_validate_svt_ktx2(&albedo_ktx2)?;

    let normal_height_ktx2 = cook_svt_ktx2_pyramid(
        &entry.dag_recipe,
        options.resident_base_res,
        target_virtual,
        target_virtual,
        options.tile_size,
        tier_profile,
        SvtPbrChannel::NormalHeight,
    )?;
    decode_and_validate_svt_ktx2(&normal_height_ktx2)?;

    let orm_ktx2 = cook_svt_ktx2_pyramid(
        &entry.dag_recipe,
        options.resident_base_res,
        target_virtual,
        target_virtual,
        options.tile_size,
        tier_profile,
        SvtPbrChannel::Orm,
    )?;
    decode_and_validate_svt_ktx2(&orm_ktx2)?;

    let exr16_bytes = if options.include_exr16_master {
        let exr = cook_exr_16bit_layer(
            &entry.dag_recipe,
            options.resident_base_res,
            options.resident_base_res,
            options.tile_size,
            0,
            0,
        )?;
        decode_openexr2_rgba16f(&exr)?;
        Some(exr)
    } else {
        None
    };

    let albedo_digest = sha256_bytes(&albedo_ktx2);
    let normal_digest = sha256_bytes(&normal_height_ktx2);
    let orm_digest = sha256_bytes(&orm_ktx2);

    let (mat_record, mm64_binding) =
        build_mat5_and_mm64_binding(entry, albedo_digest, normal_digest, orm_digest)?;
    let mm64_bytes = encode_mm64_checked(&[mm64_binding])?;

    // Seal a canonical Holographic 10D v2 + MAT5 look-dev sphere referencing the KTX2 digests.
    let (mesh, uvs, normals, tangents) = build_material_preview_sphere_mesh();
    let mesh_index_count = (mesh.triangles.len() * 3) as u32;
    let base_10d = compile_mesh_to_10d_with_extras_and_frames(
        &mesh,
        &[],
        None,
        Compile10dExtras {
            topology: false,
            spatial_index: true,
        },
        None,
        Some(&normals),
        Some(&tangents),
    )
    .map_err(|e| format!("10D compile failed for `{}`: {e:?}", entry.material_id))?;
    let uv_10d = attach_texture_coordinate_section(&base_10d, &uvs)
        .map_err(|e| format!("UV01 attach failed for `{}`: {e:?}", entry.material_id))?;
    let ranges = [SubmeshRange {
        first_index: 0,
        index_count: mesh_index_count,
        material_id: mat_record.id,
        semantic_id: u64::from(entry.numeric_matter_id),
    }];
    let mat5_10d = attach_material_section(&uv_10d, &[mat_record], &ranges, mesh_index_count)
        .map_err(|e| format!("MAT5 attach failed for `{}`: {e:?}", entry.material_id))?;
    let holo_10d = upgrade_legacy_10d_to_holographic_v2(
        &mat5_10d,
        &entry.did,
        u64::from(entry.numeric_matter_id),
        [0.0; 10],
    )
    .map_err(|e| format!("HOLO v2 upgrade failed for `{}`: {e:?}", entry.material_id))?;

    let qac_profile_json = serde_json::to_vec_pretty(&json!({
        "material_id": entry.material_id,
        "wave_domain": entry.dag_qac_profile.qac_acoustic_profile.wave_domain,
        "static_audio_loop_prohibited": entry.dag_qac_profile.qac_acoustic_profile.static_audio_loop_prohibited,
        "zero_cpu_readback_required": entry.dag_qac_profile.qac_acoustic_profile.zero_cpu_readback_required,
        "transduction_predicate": entry.dag_qac_profile.qac_acoustic_profile.transduction_predicate,
        "source_driver_uri": entry.dag_qac_profile.qac_acoustic_profile.source_driver_uri,
        "target_qac_stream_uri": entry.dag_qac_profile.qac_acoustic_profile.target_qac_stream_uri,
        "fundamental_hz": entry.dag_qac_profile.qac_acoustic_profile.fundamental_hz,
        "formant_bands_hz": entry.dag_qac_profile.qac_acoustic_profile.formant_bands_hz,
        "q_factors": entry.dag_qac_profile.qac_acoustic_profile.q_factors,
        "kinetic_energy_to_spl_gain": entry.dag_qac_profile.qac_acoustic_profile.kinetic_energy_to_spl_gain,
        "wind_coupled": entry.dag_qac_profile.qac_acoustic_profile.wind_coupled,
        "strouhal_number": entry.dag_qac_profile.qac_acoustic_profile.strouhal_number,
        "flutter_onset_wind_m_s": entry.dag_qac_profile.qac_acoustic_profile.flutter_onset_wind_m_s,
    }))
    .map_err(|e| format!("Failed serializing qac profile: {e}"))?;

    let odrl_json = serde_json::to_vec_pretty(&json!({
        "licence_class": entry.licensing_odrl.licence_class,
        "perpetual_fees_prohibited": entry.licensing_odrl.perpetual_fees_prohibited,
        "free_for_natural_persons": entry.licensing_odrl.free_for_natural_persons,
        "odrl:Policy": entry.licensing_odrl.odrl_policy_iri,
        "prov:wasAttributedTo": entry.licensing_odrl.prov_was_attributed_to,
        "master_dag_sha256": master_dag_sha256,
        "density_tier": options.density_tier.as_str(),
    }))
    .map_err(|e| format!("Failed serializing ODRL metadata: {e}"))?;

    let slug = &entry.material_id;
    let entity_kind = if entry.entity_domain == "EngineeredTwin" {
        "EngineeredTwin"
    } else {
        "STEM-E"
    };

    // Use canonical content-addressed `textures/svt/<sha256>.ktx2` and `textures/exr/<sha256>.exr`
    // keys matching `PortalGpu`, `resolve_hmc_texture_resource`, and `verify_hmc_bundle_integrity`,
    // deduplicating keys if two channels ever share identical bytes.
    let mut seen_keys = BTreeSet::new();
    let mut extra_parcels = Vec::new();
    let mut push_unique = |key: String, kind: &str, bytes: Vec<u8>| {
        if seen_keys.insert(key.clone()) {
            extra_parcels.push((key, kind.to_string(), bytes));
        }
    };
    push_unique(dag_entry_key, "json", master_dag_json);
    push_unique(format!("materials/mm64/{slug}.mm64"), "mm64", mm64_bytes);
    push_unique(svt_texture_hmc_key(&albedo_digest), "ktx2", albedo_ktx2.clone());
    push_unique(
        svt_texture_hmc_key(&normal_digest),
        "ktx2",
        normal_height_ktx2.clone(),
    );
    push_unique(svt_texture_hmc_key(&orm_digest), "ktx2", orm_ktx2.clone());
    push_unique(format!("qac/{slug}_acoustic_profile.json"), "json", qac_profile_json);
    push_unique(format!("manifest/odrl_{slug}.json"), "json", odrl_json);

    let (exr16_digest, exr16_sha256) = if let Some(exr) = exr16_bytes {
        let digest = sha256_bytes(&exr);
        let hex = sha256_hex(&exr);
        push_unique(exr_texture_hmc_key(&digest), "exr", exr);
        (Some(digest), Some(hex))
    } else {
        (None, None)
    };

    let qac = &entry.dag_qac_profile.qac_acoustic_profile;
    let qac_min_hz = qac
        .formant_bands_hz
        .iter()
        .copied()
        .fold(qac.fundamental_hz, f64::min);
    let qac_max_hz = qac
        .formant_bands_hz
        .iter()
        .copied()
        .fold(qac.fundamental_hz, f64::max);

    let pack_req = ChroniclePackRequest {
        chronicle_did: format!("did:q42:ecopunk:chronicle:material:{slug}:v1"),
        maturity_tier: entry.maturity.maturity_tier,
        attested_solely_by_probabilistic_agent: entry
            .maturity
            .attested_solely_by_probabilistic_agent,
        uses_legacy_hex_color_fallback: entry.maturity.uses_legacy_hex_color_fallback,
        licence_profile: PC_PAYDOWN_PROVENANCE_TAG.to_string(),
        author_attribution: entry.licensing_odrl.prov_was_attributed_to.clone(),
        entities: vec![OntologicalEntityRecord {
            uri: entry.did.clone(),
            kind: entity_kind.to_string(),
            scale_min_m: 1.0e-4,
            scale_max_m: 10.0,
            cohort_ids: vec![entry.numeric_matter_id],
        }],
        meronymy_links: Vec::new(),
        tier_parcels: vec![TierParcelInput {
            uri: entry.did.clone(),
            tier: 0,
            entry_key: format!("tiers/{slug}_lod0.10d"),
            kind: "10d".to_string(),
            bytes: holo_10d.clone(),
        }],
        structural_cohorts: vec![StructuralCohortSelector {
            cohort_id: entry.numeric_matter_id,
            q42_uri: entry.did.clone(),
            diameter_min_m: 0.01,
            diameter_max_m: 1.0,
            matter_id: entry.numeric_matter_id,
            semantic_instrument_uri: "did:q42:qualia:instrument:svt-mat5-mm64-cooker:v1".into(),
        }],
        waveband_coverage: vec![
            WavebandCoverageDescriptor {
                wave_domain: WavebandDomain::ElectromagneticEmf,
                min_freq_hz: 2.141_374_7e13,
                max_freq_hz: 1.070_687_3e15,
                representation: "BROADBAND_SOLAR_THERMAL_8BAND_EMF".into(),
                provenance_uri: entry.did.clone(),
            },
            WavebandCoverageDescriptor {
                wave_domain: WavebandDomain::MechanicalAcousticQac,
                min_freq_hz: qac_min_hz,
                max_freq_hz: qac_max_hz,
                representation: qac.excitation_mechanism.clone(),
                provenance_uri: qac.target_qac_stream_uri.clone(),
            },
        ],
        transduction_links: vec![WaveTransductionLink {
            emf_uri: qac.source_driver_uri.clone(),
            qac_uri: qac.target_qac_stream_uri.clone(),
            transducer_kind: qac.transduction_predicate.clone(),
        }],
        extra_parcels,
    };

    let packed_hmc = package_canonical_chronicle_hmc(&pack_req)?;

    Ok(CompiledHeroMaterialHmc {
        material_id: entry.material_id.clone(),
        family: entry.family.clone(),
        density_tier: options.density_tier,
        master_dag_sha256,
        albedo_ktx2_digest: albedo_digest,
        normal_height_ktx2_digest: normal_digest,
        orm_ktx2_digest: orm_digest,
        exr16_digest,
        albedo_ktx2_sha256: sha256_hex(&albedo_ktx2),
        normal_height_ktx2_sha256: sha256_hex(&normal_height_ktx2),
        orm_ktx2_sha256: sha256_hex(&orm_ktx2),
        exr16_sha256,
        mm64_binding,
        container_10d_bytes: holo_10d,
        packed_hmc,
    })
}

pub use super::vertical_slice_compile::{
    compile_hero_material_batch, compile_phase3_vertical_slice_hmc,
};
