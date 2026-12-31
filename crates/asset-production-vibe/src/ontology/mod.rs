//! Category-theoretic & ontological taxonomy, `vibescript-abi` provider descriptors,
//! 5-field parity-sealed `NQuin48` ontology triples, and `AgenticUtility` metadata.
//!
//! Every asset production operation is modeled as a pure, bounded morphism
//! `f: Domain -> Codomain` within a mathematical/physical category rather than a
//! legacy desktop-application "craft" namespace.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use vibescript_abi::{FuncDescriptor, ResourceEnvelope};

mod categories;
pub use categories::{CategoryDescriptor, CATEGORIES};

/// Agentic utility and ontological grounding for a single asset production morphism.
#[derive(Debug, Clone, Copy)]
pub struct AgenticMorphismSpec {
    /// Canonical categorical identifier (`hypermedia.<category>.<morphism>`).
    pub id: &'static str,
    /// Historical `hypermedia.*` or `synth.*` compatibility aliases that resolve to `id`.
    pub aliases: &'static [&'static str],
    /// Category identifier (`locus`, `manifold`, `surface`, `radiance`, etc.).
    pub category: &'static str,
    /// Morphism short name within the category.
    pub morphism: &'static str,
    /// Underlying owner crate/module in `hypermedia-production`, `qualia-core-db`, or `etalon`.
    pub owner: &'static str,
    /// Concise human & agent summary.
    pub summary: &'static str,
    /// Formal domain object signature.
    pub domain: &'static str,
    /// Formal codomain object signature.
    pub codomain: &'static str,
    /// Category-theoretic morphism classification (`Constructor`, `Endomorphism`, `Functor`, `NaturalTransformation`, `CoalgebricProjection`, `AlgebraicFold`).
    pub morphism_kind: &'static str,
    /// Teleological grounding: why an agent invokes this morphism and what real-world/UI problem it solves.
    pub teleology: &'static str,
    /// Physical units, coordinate conventions, and color/numerical invariants.
    pub units_and_frames: &'static str,
    /// Argument schema specification.
    pub arguments: &'static str,
    /// Upstream/downstream canonical morphism IDs that naturally compose with this morphism.
    pub composable_with: &'static [&'static str],
    /// How human reviewers and agents visually/auditorily inspect the codomain.
    pub human_preview_affordance: &'static str,
    /// VibeScript ABI function descriptor with 5-field parity `NQuin48` spans.
    pub abi_descriptor: FuncDescriptor,
}

pub(super) const DEFAULT_ENVELOPE: ResourceEnvelope = ResourceEnvelope {
    max_ticks: 50_000_000,
    max_scratch_bytes: 64 * 1024 * 1024,
    max_vram_bytes: 0,
    max_output_bytes: 16 * 1024 * 1024,
    max_spawned_tasks: 0,
    flags: 0,
};

macro_rules! morphism_func {
    (
        $name:expr, $iri:expr, $sub_id:expr, $func_id:expr, $sig:expr, $span_idx:expr,
        $params:expr, $effects:expr, $determinism:expr, $reversibility:expr $(,)?
    ) => {
        FuncDescriptor::const_new(
            $name,
            $iri,
            StableFuncId::new($sub_id, $func_id),
            $sig,
            $params,
            PrimitiveKind::U64,
            1,
            $effects,
            $determinism,
            $reversibility,
            DEFAULT_ENVELOPE,
            (($span_idx as u32) * 3, 1),
            (($span_idx as u32) * 3 + 1, 1),
            (($span_idx as u32) * 3 + 2, 1),
        )
    };
}


mod base_locus_manifold_radiance_acoustics;
mod base_vector_rgba_surface_glyph;
mod base_layout_color_photo_csg;
mod base_pbr_emf_geodesy_kinetics_chronicle;
mod base_discourse_generative_locus_topology;
mod base_sdf_botany_uv_gi_bidi;
mod base_diegetic_xpbd_bus_vox0_continuum;
mod base_anatomy_sketch_bim_materialx;
mod base_hdr_foliation_fem_garment_clinical;
mod expansion_holographic_skl2_and_qualia_bridges;
mod expansion_cutaway_vehicle_dca_surfels;
mod expansion_studio_media_navmesh_vbd_rights;
mod expansion_multiphase_gtop_p64_ethogram;
mod expansion_instruments_coop_cardiac_qdnf;
mod expansion_passivity_ddg_bioacoustics_cof;
mod expansion_broadcast_csi_hydrology_office_roto;
mod expansion_category_kan;
mod expansion_scientific_qudt;
mod expansion_tactile_braille;
mod expansion_laban_choreography;
mod expansion_p64_and_datacube;
mod expansion_semantic_metrology_and_working_set;
mod expansion_continuum_acoustics_and_codecs;
mod expansion_anatomy_botany_and_cosmos;
mod expansion_cad_fabrication_and_infrastructure;
mod expansion_optics_geoscience_and_provenance;
mod expansion_clinical_biosphere_and_neuro;
mod expansion_stego_immunology_and_sar;
mod expansion_emf_impostor_and_multibackend;
mod expansion_cad_tsdf_enclosure;
mod expansion_surface_procedural_and_bake;
mod expansion_parametric_cad_and_multibody;
mod expansion_vector_drafting_and_print;
mod expansion_biosphere_forge_and_provenance;
mod expansion_domain_codecs_and_studio;
mod expansion_tier2_containers_and_abi;
mod expansion_tier2_crypto_governance_and_studio;
mod expansion_tier3_structural_inverses;
mod expansion_tier4_formal_and_interchange;
mod expansion_tier3_adjoint_inverses;
mod expansion_tier4_multiphysics_clinical_civic;
mod expansion_tier5_vfx_3dgs_rigging_xr;
mod expansion_tier5_extreme_physics_and_phonology;
mod expansion_plenum_pillar19_relativity_astro_eclss;
mod expansion_plenum_pillar20_emf_haptics_chemosensory;
mod expansion_plenum_pillar21_materials_fab_energy;
mod expansion_plenum_pillar22_biomed_omics_sanctuary;
mod expansion_plenum_pillar23_fiduciary_law_heritage;
mod expansion_plenum_pillar24_mindware_silicon_millennial;
mod expansion_vol3_pillar13a_openworld_geodesy_geospatial;
mod expansion_vol3_pillar13b_cosmos_earth_urban;
mod expansion_vol3_pillar14_life_sciences;
mod expansion_vol3_pillar15_physics_quantum_robotics;
mod expansion_vol3_pillar16_math_logic_fab;
mod expansion_vol3_pillar17_knowledge_ai_vibe;
mod expansion_vol3_pillar18_governance_privacy_storage;
mod expansion_vol2_wave12_imaging_3d_surface;
mod expansion_vol2_wave13_rig_game_vfx_nle;
mod expansion_vol2_wave14_audio_dtp_cad_hypermedia;
mod nquins;
mod qudt_bounds_vol2_vol3;
mod vibe_descriptors;

mod expansion_wave15_atomic;
mod json_views;
mod qudt_bounds_base;
mod qudt_bounds_wave15;

#[cfg(test)]
mod tests;

pub use json_views::{categories_json, morphism_to_json, morphisms_json};
pub use nquins::ONTOLOGY_NQUINS;
pub use qudt_bounds_base::morphism_param_qudt_bounds;
pub use vibe_descriptors::{HypermediaOntologyProvider, HYPERMEDIA_PROVIDER_DESCRIPTOR};

#[allow(long_running_const_eval)]
pub(crate) const EXPANSION: &[AgenticMorphismSpec] = &concat_morphisms::<{
    expansion_holographic_skl2_and_qualia_bridges::BATCH.len()
        + expansion_multiphase_gtop_p64_ethogram::BATCH.len()
        + expansion_instruments_coop_cardiac_qdnf::BATCH.len()
        + expansion_passivity_ddg_bioacoustics_cof::BATCH.len()
        + expansion_cutaway_vehicle_dca_surfels::BATCH.len()
        + expansion_broadcast_csi_hydrology_office_roto::BATCH.len()
        + expansion_studio_media_navmesh_vbd_rights::BATCH.len()
        + expansion_scientific_qudt::BATCH.len()
        + expansion_laban_choreography::BATCH.len()
        + expansion_p64_and_datacube::BATCH.len()
        + expansion_category_kan::BATCH.len()
        + expansion_tactile_braille::BATCH.len()
        + expansion_continuum_acoustics_and_codecs::BATCH.len()
        + expansion_anatomy_botany_and_cosmos::BATCH.len()
        + expansion_cad_fabrication_and_infrastructure::BATCH.len()
        + expansion_optics_geoscience_and_provenance::BATCH.len()
        + expansion_clinical_biosphere_and_neuro::BATCH.len()
        + expansion_stego_immunology_and_sar::BATCH.len()
        + expansion_semantic_metrology_and_working_set::BATCH.len()
        + expansion_emf_impostor_and_multibackend::BATCH.len()
        + expansion_cad_tsdf_enclosure::BATCH.len()
        + expansion_surface_procedural_and_bake::BATCH.len()
        + expansion_parametric_cad_and_multibody::BATCH.len()
        + expansion_vector_drafting_and_print::BATCH.len()
        + expansion_biosphere_forge_and_provenance::BATCH.len()
        + expansion_domain_codecs_and_studio::BATCH.len()
        + expansion_tier2_containers_and_abi::BATCH.len()
        + expansion_tier2_crypto_governance_and_studio::BATCH.len()
        + expansion_tier3_structural_inverses::BATCH.len()
        + expansion_tier4_formal_and_interchange::BATCH.len()
        + expansion_tier3_adjoint_inverses::BATCH.len()
        + expansion_tier4_multiphysics_clinical_civic::BATCH.len()
        + expansion_tier5_vfx_3dgs_rigging_xr::BATCH.len()
        + expansion_tier5_extreme_physics_and_phonology::BATCH.len()
        + expansion_plenum_pillar19_relativity_astro_eclss::BATCH.len()
        + expansion_plenum_pillar20_emf_haptics_chemosensory::BATCH.len()
        + expansion_plenum_pillar21_materials_fab_energy::BATCH.len()
        + expansion_plenum_pillar22_biomed_omics_sanctuary::BATCH.len()
        + expansion_plenum_pillar23_fiduciary_law_heritage::BATCH.len()
        + expansion_plenum_pillar24_mindware_silicon_millennial::BATCH.len()
        + expansion_vol3_pillar13a_openworld_geodesy_geospatial::BATCH.len()
        + expansion_vol3_pillar13b_cosmos_earth_urban::BATCH.len()
        + expansion_vol3_pillar14_life_sciences::BATCH.len()
        + expansion_vol3_pillar15_physics_quantum_robotics::BATCH.len()
        + expansion_vol3_pillar16_math_logic_fab::BATCH.len()
        + expansion_vol3_pillar17_knowledge_ai_vibe::BATCH.len()
        + expansion_vol3_pillar18_governance_privacy_storage::BATCH.len()
        + expansion_vol2_wave12_imaging_3d_surface::BATCH.len()
        + expansion_vol2_wave13_rig_game_vfx_nle::BATCH.len()
        + expansion_vol2_wave14_audio_dtp_cad_hypermedia::BATCH.len()
        + expansion_wave15_atomic::BATCH.len()
}>(&[
    expansion_holographic_skl2_and_qualia_bridges::BATCH,
    expansion_multiphase_gtop_p64_ethogram::BATCH,
    expansion_instruments_coop_cardiac_qdnf::BATCH,
    expansion_passivity_ddg_bioacoustics_cof::BATCH,
    expansion_cutaway_vehicle_dca_surfels::BATCH,
    expansion_broadcast_csi_hydrology_office_roto::BATCH,
    expansion_studio_media_navmesh_vbd_rights::BATCH,
    expansion_scientific_qudt::BATCH,
    expansion_laban_choreography::BATCH,
    expansion_p64_and_datacube::BATCH,
    expansion_category_kan::BATCH,
    expansion_tactile_braille::BATCH,
    expansion_continuum_acoustics_and_codecs::BATCH,
    expansion_anatomy_botany_and_cosmos::BATCH,
    expansion_cad_fabrication_and_infrastructure::BATCH,
    expansion_optics_geoscience_and_provenance::BATCH,
    expansion_clinical_biosphere_and_neuro::BATCH,
    expansion_stego_immunology_and_sar::BATCH,
    expansion_semantic_metrology_and_working_set::BATCH,
    expansion_emf_impostor_and_multibackend::BATCH,
    expansion_cad_tsdf_enclosure::BATCH,
    expansion_surface_procedural_and_bake::BATCH,
    expansion_parametric_cad_and_multibody::BATCH,
    expansion_vector_drafting_and_print::BATCH,
    expansion_biosphere_forge_and_provenance::BATCH,
    expansion_domain_codecs_and_studio::BATCH,
    expansion_tier2_containers_and_abi::BATCH,
    expansion_tier2_crypto_governance_and_studio::BATCH,
    expansion_tier3_structural_inverses::BATCH,
    expansion_tier4_formal_and_interchange::BATCH,
    expansion_tier3_adjoint_inverses::BATCH,
    expansion_tier4_multiphysics_clinical_civic::BATCH,
    expansion_tier5_vfx_3dgs_rigging_xr::BATCH,
    expansion_tier5_extreme_physics_and_phonology::BATCH,
    expansion_plenum_pillar19_relativity_astro_eclss::BATCH,
    expansion_plenum_pillar20_emf_haptics_chemosensory::BATCH,
    expansion_plenum_pillar21_materials_fab_energy::BATCH,
    expansion_plenum_pillar22_biomed_omics_sanctuary::BATCH,
    expansion_plenum_pillar23_fiduciary_law_heritage::BATCH,
    expansion_plenum_pillar24_mindware_silicon_millennial::BATCH,
    expansion_vol3_pillar13a_openworld_geodesy_geospatial::BATCH,
    expansion_vol3_pillar13b_cosmos_earth_urban::BATCH,
    expansion_vol3_pillar14_life_sciences::BATCH,
    expansion_vol3_pillar15_physics_quantum_robotics::BATCH,
    expansion_vol3_pillar16_math_logic_fab::BATCH,
    expansion_vol3_pillar17_knowledge_ai_vibe::BATCH,
    expansion_vol3_pillar18_governance_privacy_storage::BATCH,
    expansion_vol2_wave12_imaging_3d_surface::BATCH,
    expansion_vol2_wave13_rig_game_vfx_nle::BATCH,
    expansion_vol2_wave14_audio_dtp_cad_hypermedia::BATCH,
    expansion_wave15_atomic::BATCH,
]);

pub(super) const fn concat_morphisms<const N: usize>(batches: &[&[AgenticMorphismSpec]]) -> [AgenticMorphismSpec; N] {
    let mut out = [base_locus_manifold_radiance_acoustics::BATCH[0]; N];
    let mut offset = 0;
    let mut batch = 0;
    while batch < batches.len() {
        let mut index = 0;
        while index < batches[batch].len() {
            out[offset] = batches[batch][index];
            offset += 1;
            index += 1;
        }
        batch += 1;
    }
    assert!(offset == N);
    out
}

const BASE_MORPHISM_COUNT: usize = 150;
#[allow(long_running_const_eval)]
const ALL_MORPHISMS: [AgenticMorphismSpec; BASE_MORPHISM_COUNT + EXPANSION.len()] = {
    let mut out = [base_locus_manifold_radiance_acoustics::BATCH[0]; BASE_MORPHISM_COUNT + EXPANSION.len()];
    let batches: [&[AgenticMorphismSpec]; 10] = [
        base_locus_manifold_radiance_acoustics::BATCH,
        base_vector_rgba_surface_glyph::BATCH,
        base_layout_color_photo_csg::BATCH,
        base_pbr_emf_geodesy_kinetics_chronicle::BATCH,
        base_discourse_generative_locus_topology::BATCH,
        base_sdf_botany_uv_gi_bidi::BATCH,
        base_diegetic_xpbd_bus_vox0_continuum::BATCH,
        base_anatomy_sketch_bim_materialx::BATCH,
        base_hdr_foliation_fem_garment_clinical::BATCH,
        EXPANSION,
    ];
    let mut idx = 0;
    let mut b = 0;
    while b < batches.len() {
        let slice = batches[b];
        let mut i = 0;
        while i < slice.len() {
            out[idx] = slice[i];
            idx += 1;
            i += 1;
        }
        b += 1;
    }
    assert!(idx == out.len());
    out
};

/// Complete ontological & agentic utility specification for all admitted morphisms.
pub static MORPHISMS: &[AgenticMorphismSpec] = &ALL_MORPHISMS;

fn morphism_index() -> &'static std::collections::HashMap<&'static str, &'static AgenticMorphismSpec> {
    static INDEX: std::sync::OnceLock<
        std::collections::HashMap<&'static str, &'static AgenticMorphismSpec>,
    > = std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = std::collections::HashMap::with_capacity(MORPHISMS.len() * 2);
        for m in MORPHISMS {
            map.entry(m.id).or_insert(m);
            for &alias in m.aliases {
                map.entry(alias).or_insert(m);
            }
        }
        map
    })
}

/// Resolves any canonical categorical ID or historical `hypermedia.*`/`synth.*` alias
/// to its `AgenticMorphismSpec` in O(1).
pub fn resolve_morphism(id: &str) -> Option<&'static AgenticMorphismSpec> {
    morphism_index().get(id).copied()
}

/// Resolves any operation identifier to its canonical categorical ID (`hypermedia.<category>.<morphism>`).
pub fn canonical_morphism_id(id: &str) -> Option<&'static str> {
    resolve_morphism(id).map(|m| m.id)
}

