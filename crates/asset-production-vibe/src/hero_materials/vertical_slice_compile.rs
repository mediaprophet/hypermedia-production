// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0.
//! Phase 3 Reference Vertical Slice `.hmc` compiler with multi-material Eucalyptus `STEM-E`
//! cohorts, paired clearcoat vehicle/container panels, glazing canopy, riparian water basin,
//! cooked non-zero KTX2 SVT textures, `MAT5`+`MM64` bindings, and `HOLO 0x0306` sealing.

use super::catalog::{
    validate_catalog, validate_vertical_slice, HeroMaterialCatalog, HeroMaterialEntry,
    VerticalSliceCohort,
};
use super::compiler::{
    build_mat5_and_mm64_binding, compile_hero_material_to_hmc, encode_mm64_checked, sha256_bytes,
    sha256_hex, CompiledHeroBatch, CompiledVerticalSliceHmc, HeroCompileOptions,
};
use super::vertical_slice_mesh::{
    build_phase3_vertical_slice_geometry, VerticalSliceMaterialIds,
};
use crate::surface_procedural_and_bake::hmc_chronicle_packager::{
    package_canonical_chronicle_hmc, ChroniclePackRequest, TierParcelInput,
    PC_PAYDOWN_PROVENANCE_TAG,
};
use crate::surface_procedural_and_bake::svt_dag_cook::{cook_svt_ktx2_pyramid, SvtPbrChannel};
use crate::surface_procedural_and_bake::svt_ktx2::decode_and_validate_svt_ktx2;
use bytemuck::{Pod, Zeroable};
use qualia_core_db::bundle::{MeronymyLink, StructuralCohortSelector};
use qualia_core_db::container_10d::{
    attach_material_section, attach_texture_coordinate_section, Mat5MatterEmfBinding,
    MaterialRecord, OpacityMode,
};
use qualia_core_db::render::asset_package::svt_texture_hmc_key;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
    Compile10dExtras,
};
use serde_json::json;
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

struct CookedSliceMaterial {
    record: MaterialRecord,
    binding: Mat5MatterEmfBinding,
}

fn cook_slice_material_textures(
    entry: &HeroMaterialEntry,
    options: HeroCompileOptions,
    seen_keys: &mut BTreeSet<String>,
    extra_parcels: &mut Vec<(String, String, Vec<u8>)>,
    is_foliage_card: bool,
) -> Result<CookedSliceMaterial, String> {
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

    let normal_ktx2 = cook_svt_ktx2_pyramid(
        &entry.dag_recipe,
        options.resident_base_res,
        target_virtual,
        target_virtual,
        options.tile_size,
        tier_profile,
        SvtPbrChannel::NormalHeight,
    )?;
    decode_and_validate_svt_ktx2(&normal_ktx2)?;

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

    let albedo_digest = sha256_bytes(&albedo_ktx2);
    let normal_digest = sha256_bytes(&normal_ktx2);
    let orm_digest = sha256_bytes(&orm_ktx2);

    let mut push_unique = |digest: [u8; 32], bytes: Vec<u8>| {
        let key = svt_texture_hmc_key(&digest);
        if seen_keys.insert(key.clone()) {
            extra_parcels.push((key, "ktx2".to_string(), bytes));
        }
    };
    push_unique(albedo_digest, albedo_ktx2);
    push_unique(normal_digest, normal_ktx2);
    push_unique(orm_digest, orm_ktx2);

    let (mut record, binding) =
        build_mat5_and_mm64_binding(entry, albedo_digest, normal_digest, orm_digest)?;
    if is_foliage_card {
        // SHD-11: Activate PROSPECT-D foliar optics, cutout alpha masking, and wind animation.
        record.opacity_mode = OpacityMode::Mask;
        record.alpha_cutoff = 0.45;
        record.double_sided = true;
        record.wind_animated = true;
    }
    Ok(CookedSliceMaterial { record, binding })
}

/// Compile the Phase 3 Reference Vertical Slice into a 4 KB-aligned `QBDL` v1 `.hmc` Chronicle
/// carrying genuine multi-material Eucalyptus `STEM-E` cohorts, paired vehicle/container
/// clearcoat shells, glazing canopy, and riparian water basin (> 5,000 triangles), cooked
/// non-zero KTX2 SVT texture SHA-256 digests, valid `MAT5`+`MM64` bindings, and `HOLO 0x0306`.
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

    let ribbed_bark = catalog
        .get("eucalyptus_viminalis_ribbed_bark")
        .ok_or("Missing eucalyptus_viminalis_ribbed_bark")?;
    let smooth_bark = catalog
        .get("eucalyptus_camaldulensis_smooth_bark")
        .ok_or("Missing eucalyptus_camaldulensis_smooth_bark")?;
    let leaf = catalog
        .get(&vs.foliar_material_id)
        .ok_or("Missing foliar material")?;
    let black = catalog
        .get("carbon_black_enamel_panel")
        .ok_or("Missing carbon_black_enamel_panel")?;
    let white = catalog
        .get("titanium_white_enamel_panel")
        .ok_or("Missing titanium_white_enamel_panel")?;
    let glass = catalog
        .get("clear_soda_lime_glass")
        .ok_or("Missing clear_soda_lime_glass")?;
    let water = catalog
        .get("clear_freshwater_river")
        .ok_or("Missing clear_freshwater_river")?;

    let mut seen_keys = BTreeSet::new();
    let mut texture_parcels: Vec<(String, String, Vec<u8>)> = Vec::new();

    let c_rib = cook_slice_material_textures(
        ribbed_bark, options, &mut seen_keys, &mut texture_parcels, false,
    )?;
    let c_smooth = cook_slice_material_textures(
        smooth_bark, options, &mut seen_keys, &mut texture_parcels, false,
    )?;
    let c_leaf = cook_slice_material_textures(
        leaf, options, &mut seen_keys, &mut texture_parcels, true,
    )?;
    let c_black = cook_slice_material_textures(
        black, options, &mut seen_keys, &mut texture_parcels, false,
    )?;
    let c_white = cook_slice_material_textures(
        white, options, &mut seen_keys, &mut texture_parcels, false,
    )?;
    let c_glass = cook_slice_material_textures(
        glass, options, &mut seen_keys, &mut texture_parcels, false,
    )?;
    let c_water = cook_slice_material_textures(
        water, options, &mut seen_keys, &mut texture_parcels, false,
    )?;

    let thermal_mm64_bindings = vec![c_black.binding, c_white.binding, c_water.binding];
    let thermal_mm64_bytes = encode_mm64_checked(&thermal_mm64_bindings)?;

    let mat_ids = VerticalSliceMaterialIds {
        ribbed_bark: c_rib.record.id,
        smooth_bark: c_smooth.record.id,
        glaucous_leaf: c_leaf.record.id,
        black_enamel: c_black.record.id,
        white_enamel: c_white.record.id,
        clear_glass: c_glass.record.id,
        freshwater: c_water.record.id,
    };

    let (mesh, uvs, normals, tangents, ranges) = build_phase3_vertical_slice_geometry(mat_ids);
    let triangle_count = mesh.triangles.len();
    let mesh_index_count = (triangle_count * 3) as u32;

    let mut mat_records = vec![
        c_rib.record,
        c_smooth.record,
        c_leaf.record,
        c_black.record,
        c_white.record,
        c_glass.record,
        c_water.record,
    ];
    mat_records.sort_by_key(|m| m.id);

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
    let mat5_10d = attach_material_section(&uv_10d, &mat_records, &ranges, mesh_index_count)
        .map_err(|e| format!("Vertical slice MAT5 attach failed: {e:?}"))?;
    let tier0_10d = upgrade_legacy_10d_to_holographic_v2(
        &mat5_10d,
        &vs.place_did,
        triangle_count as u64,
        [0.0; 10],
    )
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
        "triangle_count": triangle_count,
        "material_binding_count": mat_records.len(),
        "texture_parcel_count": texture_parcels.len(),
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

    let mut extra_parcels = vec![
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
    ];
    extra_parcels.extend(texture_parcels);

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
        extra_parcels,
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
