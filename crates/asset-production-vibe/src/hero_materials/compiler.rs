//! WP-SOTA-19 Phase 2 — Batch Procedural Material DAG, Tiled KTX2/EXR16 SVT, `MAT5`+`MM64`
//! `.10d` & Canonical 4 KB-Aligned `QBDL` v1 `.hmc` Chronicle Compiler + Phase 3 Reference
//! Vertical Slice Packager.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::catalog::{
    validate_catalog, validate_hero_material, validate_vertical_slice, HeroMaterialCatalog,
    HeroMaterialEntry, VerticalSliceCohort,
};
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
use bytemuck::{Pod, Zeroable};
use qualia_core_db::bundle::{
    MeronymyLink, OntologicalEntityRecord, StructuralCohortSelector, WaveTransductionLink,
    WavebandCoverageDescriptor, WavebandDomain,
};
use qualia_core_db::container_10d::{
    attach_material_section, attach_texture_coordinate_section,
    decode_mat5_matter_emf_sidecar_into, encode_mat5_matter_emf_sidecar,
    mat5_matter_emf_encoded_len, Mat5MatterEmfBinding, MaterialRecord, SubmeshRange,
    MM64_FLAG_SOLAR_THERMAL_COUPLED,
};
use qualia_core_db::render::asset_package::{exr_texture_hmc_key, svt_texture_hmc_key};
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
    Compile10dExtras,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Frozen 32-byte `CohortDescriptor` (Bridge §6.3 / `WP-SOTA-14`) for Phase 3 Vertical Slice.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct FrozenCohortDescriptor {
    pub instance_offset: u32,
    pub instance_count: u32,
    pub diameter_min_m: f32,
    pub diameter_max_m: f32,
    pub matter_id: u32,
    pub flexural_rigidity_ei: f32,
    pub structural_damping: f32,
    pub flags: u32,
}

const _: () = assert!(core::mem::size_of::<FrozenCohortDescriptor>() == 32);
const _: () = assert!(core::mem::align_of::<FrozenCohortDescriptor>() == 16);

impl From<&VerticalSliceCohort> for FrozenCohortDescriptor {
    fn from(c: &VerticalSliceCohort) -> Self {
        Self {
            instance_offset: c.instance_offset,
            instance_count: c.instance_count,
            diameter_min_m: c.diameter_min_m,
            diameter_max_m: c.diameter_max_m,
            matter_id: c.matter_id,
            flexural_rigidity_ei: c.flexural_rigidity_ei_n_m2,
            structural_damping: c.structural_damping,
            flags: c.flags,
        }
    }
}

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

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn build_lookdev_swatch_mesh() -> (Mesh, Vec<[f32; 2]>, Vec<[f32; 3]>, Vec<[f32; 4]>) {
    let positions = vec![
        [-0.5, 0.0, -0.5],
        [0.5, 0.0, -0.5],
        [0.5, 0.0, 0.5],
        [-0.5, 0.0, 0.5],
    ];
    let triangles = vec![[0, 1, 2], [0, 2, 3]];
    let mesh = Mesh {
        positions,
        triangles,
        min: [-0.5, 0.0, -0.5],
        max: [0.5, 0.0, 0.5],
    };
    let uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let normals = vec![[0.0, 1.0, 0.0]; 4];
    let tangents = vec![[1.0, 0.0, 0.0, 1.0]; 4];
    (mesh, uvs, normals, tangents)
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

fn encode_mm64_checked(bindings: &[Mat5MatterEmfBinding]) -> Result<Vec<u8>, String> {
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

    // Seal a canonical Holographic 10D v2 + MAT5 swatch container referencing the KTX2 digests.
    let (mesh, uvs, normals, tangents) = build_lookdev_swatch_mesh();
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
        index_count: 6,
        material_id: mat_record.id,
        semantic_id: u64::from(entry.numeric_matter_id),
    }];
    let mat5_10d = attach_material_section(&uv_10d, &[mat_record], &ranges, 6)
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

/// Batch-compile selected material IDs (or all 32 when `material_ids` is `None`) and emit
/// a deterministic 32-material manifest recording every immutable Master DAG SHA-256.
pub fn compile_hero_material_batch(
    catalog: &HeroMaterialCatalog,
    material_ids: Option<&[&str]>,
    options: HeroCompileOptions,
) -> Result<CompiledHeroBatch, String> {
    validate_catalog(catalog)?;
    let selected: Vec<&HeroMaterialEntry> = match material_ids {
        Some(ids) => ids
            .iter()
            .map(|id| {
                catalog
                    .get(id)
                    .ok_or_else(|| format!("Unknown hero material_id `{id}`"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        None => catalog.materials.iter().collect(),
    };

    let mut compiled_materials = Vec::with_capacity(selected.len());
    let mut compiled_index = std::collections::BTreeMap::new();
    for entry in selected {
        let compiled = compile_hero_material_to_hmc(entry, options)?;
        compiled_index.insert(
            compiled.material_id.clone(),
            json!({
                "hmc_sha256": compiled.packed_hmc.sha256_hex,
                "hmc_bytes": compiled.packed_hmc.total_bytes,
                "albedo_ktx2_sha256": compiled.albedo_ktx2_sha256,
                "normal_height_ktx2_sha256": compiled.normal_height_ktx2_sha256,
                "orm_ktx2_sha256": compiled.orm_ktx2_sha256,
                "exr16_sha256": compiled.exr16_sha256,
            }),
        );
        compiled_materials.push(compiled);
    }

    // Full 32-material manifest preserving every immutable Master DAG SHA-256 and ODRL metadata.
    let mut manifest_entries = Vec::with_capacity(catalog.materials.len());
    for entry in &catalog.materials {
        manifest_entries.push(json!({
            "material_id": entry.material_id,
            "did": entry.did,
            "numeric_matter_id": entry.numeric_matter_id,
            "family": entry.family,
            "entity_domain": entry.entity_domain,
            "maturity_tier": entry.maturity.maturity_tier.as_canonical_tag(),
            "master_dag_sha256": entry.dag_recipe.sha256_hex()?,
            "solar_band_absorptance": entry.initial_wave.solar_band_absorptance,
            "thermal_emissivity_lwir": entry.matter64.thermal_emissivity_lwir,
            "static_audio_loop_prohibited": entry.dag_qac_profile.qac_acoustic_profile.static_audio_loop_prohibited,
            "licence_class": entry.licensing_odrl.licence_class,
            "compiled_artifact": compiled_index.get(&entry.material_id),
        }));
    }
    let manifest_doc = json!({
        "schema": "qualia.ecopunk.hero-material-batch-manifest/v1",
        "work_packet": "WP-SOTA-19",
        "density_tier": options.density_tier.as_str(),
        "total_catalog_materials": catalog.materials.len(),
        "compiled_count": compiled_materials.len(),
        "licence_class": PC_PAYDOWN_PROVENANCE_TAG,
        "materials": manifest_entries,
    });
    let catalog_manifest_json = serde_json::to_vec_pretty(&manifest_doc)
        .map_err(|e| format!("Failed serializing batch manifest: {e}"))?;
    let catalog_manifest_sha256 = sha256_hex(&catalog_manifest_json);

    Ok(CompiledHeroBatch {
        compiled_materials,
        catalog_manifest_json,
        catalog_manifest_sha256,
    })
}

/// Compile the Phase 3 Reference Vertical Slice into a 4 KB-aligned `QBDL` v1 `.hmc` Chronicle
/// carrying the 5 Eucalyptus `STEM-E` `CohortDescriptor`s ($EI \propto r^4$), foliar `.qac`
/// flutter profile (`static_loops == 0`), multi-scale meronymy, and the Black vs. White solar
/// water-container / vehicle-panel `MM64` pair.
pub fn compile_phase3_vertical_slice_hmc(
    catalog: &HeroMaterialCatalog,
    options: HeroCompileOptions,
) -> Result<CompiledVerticalSliceHmc, String> {
    validate_catalog(catalog)?;
    let vs = &catalog.vertical_slice;
    validate_vertical_slice(vs, catalog)?;

    let cohort_descriptors: Vec<FrozenCohortDescriptor> =
        vs.cohorts.iter().map(FrozenCohortDescriptor::from).collect();
    let cohort_bytes: Vec<u8> = bytemuck::cast_slice(&cohort_descriptors).to_vec();

    // Build validated MM64 constitutive bindings for Black enamel, White enamel, and Freshwater.
    let black = catalog
        .get("carbon_black_enamel_panel")
        .ok_or("Missing carbon_black_enamel_panel")?;
    let white = catalog
        .get("titanium_white_enamel_panel")
        .ok_or("Missing titanium_white_enamel_panel")?;
    let water = catalog
        .get("clear_freshwater_river")
        .ok_or("Missing clear_freshwater_river")?;
    let leaf = catalog
        .get(&vs.foliar_material_id)
        .ok_or("Missing foliar material")?;

    let (_, b_black) = build_mat5_and_mm64_binding(black, [0; 32], [0; 32], [0; 32])?;
    let (_, b_white) = build_mat5_and_mm64_binding(white, [0; 32], [0; 32], [0; 32])?;
    let (_, b_water) = build_mat5_and_mm64_binding(water, [0; 32], [0; 32], [0; 32])?;
    let thermal_mm64_bindings = vec![b_black, b_white, b_water];
    let thermal_mm64_bytes = encode_mm64_checked(&thermal_mm64_bindings)?;

    // Seal a canonical look-dev .10d tier-0 master carrying the benchmark material bindings.
    let (mesh, uvs, normals, tangents) = build_lookdev_swatch_mesh();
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
    .map_err(|e| format!("Vertical slice 10D compile failed: {e:?}"))?;
    let uv_10d = attach_texture_coordinate_section(&base_10d, &uvs)
        .map_err(|e| format!("Vertical slice UV01 attach failed: {e:?}"))?;
    let (m_blk, _) = build_mat5_and_mm64_binding(black, [0; 32], [0; 32], [0; 32])?;
    let (m_wht, _) = build_mat5_and_mm64_binding(white, [0; 32], [0; 32], [0; 32])?;
    let ranges = [
        SubmeshRange {
            first_index: 0,
            index_count: 3,
            material_id: m_blk.id,
            semantic_id: 1,
        },
        SubmeshRange {
            first_index: 3,
            index_count: 3,
            material_id: m_wht.id,
            semantic_id: 2,
        },
    ];
    let mat5_10d = attach_material_section(&uv_10d, &[m_blk, m_wht], &ranges, 6)
        .map_err(|e| format!("Vertical slice MAT5 attach failed: {e:?}"))?;
    let tier0_10d = upgrade_legacy_10d_to_holographic_v2(&mat5_10d, &vs.place_did, 1, [0.0; 10])
        .map_err(|e| format!("Vertical slice HOLO v2 upgrade failed: {e:?}"))?;

    let leaf_qac = &leaf.dag_qac_profile.qac_acoustic_profile;
    let descriptor_doc = json!({
        "schema": "qualia.ecopunk.phase3-vertical-slice-bundle/v1",
        "work_packet": "WP-SOTA-19",
        "density_tier": options.density_tier.as_str(),
        "place_did": vs.place_did,
        "place_kind": vs.place_kind,
        "tree_did": vs.tree_did,
        "taxon_scientific_name": vs.taxon_scientific_name,
        "cohort_count": cohort_descriptors.len(),
        "static_loops": 0,
        "foliar_qac_flutter": {
            "material_id": leaf.material_id,
            "fundamental_hz": leaf_qac.fundamental_hz,
            "formant_bands_hz": leaf_qac.formant_bands_hz,
            "strouhal_number": leaf_qac.strouhal_number,
            "flutter_onset_wind_m_s": leaf_qac.flutter_onset_wind_m_s,
            "static_audio_loop_prohibited": leaf_qac.static_audio_loop_prohibited,
        },
        "thermal_benchmark": {
            "benchmark_did": vs.benchmark_did,
            "incident_solar_w_m2": vs.incident_solar_w_m2,
            "black_alpha_solar": black.initial_wave.solar_band_absorptance,
            "white_alpha_solar": white.initial_wave.solar_band_absorptance,
            "black_eps_lwir": black.matter64.thermal_emissivity_lwir,
            "white_eps_lwir": white.matter64.thermal_emissivity_lwir,
            "water_optical_ior": water.initial_wave.refractive_index_real,
            "h_conv_still_w_m2_k": vs.h_conv_still_w_m2_k,
            "h_conv_breeze_w_m2_k": vs.h_conv_breeze_w_m2_k,
            "h_conv_gust_w_m2_k": vs.h_conv_gust_w_m2_k,
        },
        "licensing_odrl": {
            "licence_class": vs.licensing_odrl.licence_class,
            "perpetual_fees_prohibited": vs.licensing_odrl.perpetual_fees_prohibited,
            "free_for_natural_persons": vs.licensing_odrl.free_for_natural_persons,
            "odrl:Policy": vs.licensing_odrl.odrl_policy_iri,
            "prov:wasAttributedTo": vs.licensing_odrl.prov_was_attributed_to,
        },
    });
    let descriptor_json = serde_json::to_vec_pretty(&descriptor_doc)
        .map_err(|e| format!("Failed serializing vertical slice descriptor: {e}"))?;

    let structural_cohorts: Vec<StructuralCohortSelector> = vs
        .cohorts
        .iter()
        .map(|c| StructuralCohortSelector {
            cohort_id: c.cohort_id,
            q42_uri: c.q42_uri.clone(),
            diameter_min_m: c.diameter_min_m,
            diameter_max_m: c.diameter_max_m,
            matter_id: c.matter_id,
            semantic_instrument_uri: c.semantic_instrument_uri.clone(),
        })
        .collect();

    let meronymy_links: Vec<MeronymyLink> = vs.meronymy_links.clone();

    let pack_req = ChroniclePackRequest {
        chronicle_did: vs.chronicle_did.clone(),
        maturity_tier: vs.maturity.maturity_tier,
        attested_solely_by_probabilistic_agent: vs.maturity.attested_solely_by_probabilistic_agent,
        uses_legacy_hex_color_fallback: vs.maturity.uses_legacy_hex_color_fallback,
        licence_profile: PC_PAYDOWN_PROVENANCE_TAG.to_string(),
        author_attribution: vs.licensing_odrl.prov_was_attributed_to.clone(),
        entities: vs.entities.clone(),
        meronymy_links,
        tier_parcels: vec![TierParcelInput {
            uri: vs.tree_did.clone(),
            tier: 0,
            entry_key: "tiers/phase3_vertical_slice_lod0.10d".into(),
            kind: "10d".into(),
            bytes: tier0_10d,
        }],
        structural_cohorts,
        waveband_coverage: vs.waveband_coverage.clone(),
        transduction_links: vs.transduction_links.clone(),
        extra_parcels: vec![
            (
                "vertical_slice/eucalyptus_cohorts.bin".into(),
                "bin".into(),
                cohort_bytes,
            ),
            (
                "vertical_slice/thermal_benchmark.mm64".into(),
                "mm64".into(),
                thermal_mm64_bytes.clone(),
            ),
            (
                "vertical_slice/phase3_vertical_slice_descriptor.json".into(),
                "json".into(),
                descriptor_json.clone(),
            ),
        ],
    };

    let packed_hmc = package_canonical_chronicle_hmc(&pack_req)?;

    Ok(CompiledVerticalSliceHmc {
        place_did: vs.place_did.clone(),
        cohort_descriptors,
        thermal_mm64_bindings,
        thermal_mm64_bytes,
        descriptor_json,
        packed_hmc,
    })
}
