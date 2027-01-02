// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Bounded, composable adapters over the existing production libraries.
//! This module owns handles and admission, not geometry/image/audio algorithms.
mod acoustics_discourse_chronicle_ext;
mod acoustics_ops;
pub mod actuation_aliases;
pub mod asset_upgrader;
mod boolean_conforming;
mod chronicle_ops;
mod chronicle_sequence;
pub mod cotter_watercourse;
mod discourse_docs;
pub mod domain_extensions;
pub mod flora_lod_textures;
pub mod hmc_toc_metadata;
pub mod m64_domain_emitters;
mod emf_multibackend_ops;
pub mod emf_qac_anatomy_bridge;
mod electromagnetics_geodesy_ext;
mod electromagnetics_ops;
mod electromagnetics_compile;
mod electromagnetics_current;
mod geodesy_ops;
mod geometry;
mod glyph;
mod glyph_layout_diegetic;
mod graphics;
mod graphics_pack;
pub mod hero_materials;
pub mod mesh_opt_cook;
mod kinetics_ops;
mod kinetics_sim;
mod layout_ops;
pub mod living_world_anatomy;
mod locus_generative;
mod locus_ops;
mod manifold_fields_sdf;
mod native_authenticated_mpc_psi_gate;
mod native_public_print_attribution;
mod native_public_sdfb_attribution;
mod native_poet_event_grant;
mod synthetic_chamber_resection;
mod civics_infrastructure_ops;
mod additive_and_cam_fabrication;
mod cad_brep_and_sculpting;
mod anatomy_and_botany_mechanics;
mod wave_optics_and_npr_render;
mod cosmos_planetary_physics;
mod openqasm_circuit_simulator;
mod geoscience_and_biosphere;
mod formal_kernels_and_biophysics;
mod media_and_clinical_codecs;
mod industrial_and_scene_interchange;
mod privacy_provenance_and_accessibility;
mod autodiff_inverse_fitting;
mod continuum_multiphysics;
mod acoustics_synthesis_mastering;
mod kinetics_skeletal_skl2;
mod kinetics_articulation_sweep;
mod kinetics_semantic_solvers;
mod kinetics_shallow_water;
mod kinetics_marine_vehicle;
mod kinetics_navmesh;
mod qualia_symbolic_and_network_ops;
mod qualia_domain_bridges;
mod hmc_pack_and_diff;
mod qualia_topology_ternary_and_twins;
mod fiduciary_instruments_and_sealing;
mod studio_solver_and_format_ops;
mod manifold_ops;
mod manifold_lod_sections;
mod native_absm;
mod geodesy_ocean_water;
mod native_ephemeris;
mod native_rve_homogenization;
mod native_licensed_10d;
mod native_branch_colonization;
mod native_drafting;
mod electromagnetics_yee;
mod native_cartoon_kinetics;
mod native_cosserat;
mod native_aov_graph;
mod native_attribute_transfer;
mod native_domain_governance;
mod native_geospatial_analysis;
mod native_knowledge_query;
mod native_motion_schedule;
mod native_radiance_scopes;
mod native_raw_hdr;
mod native_sfnt;
mod native_skin_bind;
mod native_structural_fea;
mod native_surface_paint;
mod native_terrain_stages;
mod native_vbd_soft_tissue;
mod native_video_master;
mod native_vision_track;
mod acoustics_continuum_wave;
mod native_sewn_garment;
mod geodesy_ocean_spectrum;
mod native_p64_polynomial_model;
mod native_spatiotemporal_semiotics;
mod scientific_qudt_interchange;
mod native_laban_choreography;
mod p64_and_datacube_export;
mod categorical_graph_limits;
mod native_tactile_braille_10d;
mod semantic_metrology_and_curation;
mod native_room_hoa;
mod primal_replay;
mod native_path_trace;
mod native_pbr_layers;
mod geodesy_volumetric_cloud;
mod native_biome_scatter;
mod compute_wgsl_forge;
mod native_ssm1_affordances;
mod native_persistent_topology;
mod native_visual_hull;
mod native_workbook_cube;
mod manifold_interactive_cutaway;
mod manifold_topology;
mod mesh_edit_policy;
pub mod my_agents_10d_provenance;
pub mod ontology;
mod operations_catalog;
mod preview;
mod radiance_color;
mod radiance_precision;
mod radiance_compositor_gi;
mod radiance_photo;
mod raster;
mod sound;
mod surface_bsdf_uv;
mod surface_procedural_and_bake;
mod parametric_cad_and_multibody;
mod vector_drafting_and_print;
mod biosphere_forge_and_provenance;
mod domain_codecs_and_studio;
mod tier2_containers_and_abi;
mod tier2_crypto_governance_and_studio;
mod tier3_structural_inverses;
mod tier4_formal_and_interchange;
mod tier3_adjoint_inverses;
mod tier4_multiphysics_clinical_civic;
mod tier5_vfx_3dgs_rigging_xr;
mod tier5_extreme_physics_and_phonology;
mod plenum_pillar19_relativity_astro_eclss;
mod plenum_pillar20_emf_haptics_chemosensory;
mod plenum_pillar21_materials_fab_energy;
mod plenum_pillar22_biomed_omics_sanctuary;
mod plenum_pillar23_fiduciary_law_heritage;
mod plenum_pillar24_mindware_silicon_millennial;
mod vol3_pillar13a_openworld_geodesy_geospatial;
mod vol3_pillar13b_cosmos_earth_urban;
mod vol3_pillar14_life_sciences;
mod vol3_pillar15_physics_quantum_robotics;
mod vol3_pillar16_math_logic_fab;
mod vol3_pillar17_knowledge_ai_vibe;
mod vol3_pillar18_governance_privacy_storage;
mod vol2_pillars1_to_4_imaging_3d_surface;
mod vol2_pillars5_to_8_rig_game_vfx_nle;
mod vol2_pillars9_to_12_audio_dtp_cad_hypermedia;
mod workspace_bridge;
mod arg_helpers;
mod artifact;
mod invoke_dispatch;
mod wave15_atomic_primitives;
mod workspace_store;

pub(crate) use arg_helpers::{extract_textures, propagate_textures};
pub(crate) use arg_helpers::{boolean, count, fields, integer, list, num, number, record, required, text, vector, Args};
pub use artifact::{Artifact, TypedArtifact};
pub use workspace_store::AssetWorkspace;
use workspace_store::WorkspaceEntry;

pub use biosphere_authoring_forge;
pub use cad_brep_and_sculpting::{
    validate_impostor_rayquery_wgsl, BakedEmfImpostorV2, FoliageAggregateLodResult,
    OrganComponentClass, OrganMaterialEmf, IMPOSTOR_ORTHO_RAYQUERY_WGSL,
};
pub use manifold_ops::{
    bind_wave_matter_preset_to_mat5, compile_10d_impostor_lod, compile_10d_slim_wire,
    compile_10d_two_tier,
};
pub use manifold_topology::compute_smooth_normals;
pub use operations_catalog::OPERATIONS;
pub use surface_procedural_and_bake::{
    hmc_chronicle_packager, svt_dag_cook, svt_dag_recipe, svt_exr, svt_formats, svt_ktx2,
};

/// An intact retained input or encoded output; the application owns persistence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    pub key: String,
    pub kind: String,
    pub bytes: Vec<u8>,
}

/// Logical payload/work admission. Applications may impose stricter budgets.
#[derive(Clone, Debug)]
pub struct ToolLimits {
    pub resources: usize,
    pub resource_bytes: usize,
    pub total_resource_bytes: usize,
    pub asset_work_units: u64,
}
impl Default for ToolLimits {
    fn default() -> Self {
        Self {
            resources: 512,
            resource_bytes: 16 * 1024 * 1024,
            total_resource_bytes: 64 * 1024 * 1024,
            asset_work_units: 50_000_000,
        }
    }
}
pub(crate) use qualia_core_db::render::assets::Mesh;
pub(crate) use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
pub(crate) use vibe::Value;

pub fn catalogue() -> serde_json::Value {
    serde_json::json!({
        "schema":"hypermedia.asset-operations/v1",
        "contract":"1",
        "naming_paradigm":"category-theoretic",
        "invocation":"capability.invoke",
        "declaration":"requires [capability(\"capability.invoke\")];",
        "export":"let asset = {files:[{key:\"output.ext\",resource:encodedHandle}]};",
        "ontology": ontology::categories_json(),
        "operations": ontology::MORPHISMS.iter().map(ontology::morphism_to_json).collect::<Vec<_>>()
    })
}
pub fn arguments(id: &str) -> &'static str {
    ontology::resolve_morphism(id).map(|m| m.arguments).unwrap_or("")
}

fn asset_entity_iri(authored: Option<&Value>, encoded_geometry: &[u8]) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    match authored {
        Some(iri) => Ok(text(iri)?.to_owned()),
        None => Ok(format!("urn:sha256:{:x}", Sha256::digest(encoded_geometry))),
    }
}

#[derive(Clone)]
pub struct Raster {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}
#[derive(Clone)]
pub struct AssetHost<'a> {
    pub workspace: AssetWorkspace,
    pub inputs: &'a [Resource],
    pub limits: &'a ToolLimits,
    pub cancel: &'a AtomicBool,
    pub work: u64,
}
impl AssetHost<'_> {
    /// Admit a typed payload using the same handle and workspace limits as encoded resources.
    pub fn admit_artifact(&mut self, artifact: TypedArtifact) -> Result<Value, String> {
        self.charge(0, 0)?;
        let remaining = self.limits.total_resource_bytes.saturating_sub(self.workspace.bytes);
        let bytes = artifact.bytes(self.limits.resource_bytes.min(remaining))?;
        self.workspace.insert_entry(WorkspaceEntry::Typed(artifact), bytes, self.limits)
    }

    fn charge(&mut self, work: usize, scratch: usize) -> Result<(), String> {
        if self.cancel.load(Ordering::Acquire) {
            return Err("Production cancelled".into());
        }
        self.work = self
            .work
            .checked_add(work as u64)
            .ok_or("Production work overflow")?;
        // Logical work and scratch bounds, not an OS memory guarantee.
        if self.work > self.limits.asset_work_units || scratch > self.limits.total_resource_bytes {
            return Err("Production operation exceeds work/scratch budget".into());
        }
        Ok(())
    }
    fn encode(&mut self, kind: &str, bytes: Vec<u8>) -> Result<Value, String> {
        self.admit_encoded(kind, bytes)
    }

    /// Admit bytes the production host already holds. The files producer accepts the handle.
    pub fn admit_encoded(&mut self, kind: &str, bytes: Vec<u8>) -> Result<Value, String> {
        self.workspace.insert(
            Artifact::Encoded(Resource {
                key: String::new(),
                kind: kind.into(),
                bytes,
            }),
            self.limits,
        )
    }
    pub fn invoke(&mut self, id: &str, value: &Value) -> Result<Value, String> {
        let mark = (self.workspace.entries.len(), self.workspace.bytes);
        let result = self.invoke_inner(id, value);
        if result.is_err() {
            self.workspace.entries.truncate(mark.0);
            self.workspace.imported.truncate(mark.0);
            self.workspace.bytes = mark.1;
        }
        result
    }
    fn invoke_inner(&mut self, id: &str, value: &Value) -> Result<Value, String> {
        let Some(canonical_id) = ontology::canonical_morphism_id(id) else {
            return Err(format!("Production capability not admitted: {id}"));
        };
        self.charge(1, 0)?;
        let original_args = record(value)?;
        if actuation_aliases::resolve_actuation_alias(id).is_some() {
            let result = self.dispatch_actuation_alias(id, canonical_id, original_args)?;
            self.charge(0, 0)?;
            return Ok(result);
        }
        let prepared_args = self.prepare_geometry_edit(canonical_id, original_args)?;
        let args = prepared_args.as_ref().unwrap_or(original_args);
        let result = self.dispatch_canonical(canonical_id, args)?;
        self.charge(0, 0)?;
        Ok(result)
    }

    /// When unwrap sealed UV01 into `.10d`, public compile_10d_pbr consumes it.
    fn consume_unwrap_uv01(&mut self, a: &Args, compiled: Value) -> Result<Value, String> {
        let Some(src) = a.get("source_10d") else {
            return Ok(compiled);
        };
        let nv = match self.workspace.get(required(a, "mesh")?)? {
            Artifact::Mesh(m) => m.positions.len(),
            _ => {
                return Err("source_10d UV01 consume requires a mesh handle".into());
            }
        };
        if nv == 0 {
            return Err("source_10d UV01 consume requires a non-empty mesh".into());
        }
        let mut uvs = vec![[0.0f32; 2]; nv];
        let src_bytes = self.workspace.encoded(src)?.bytes.as_slice();
        let n = qualia_core_db::container_10d::read_texture_coordinate_section_into(
            src_bytes, nv, &mut uvs,
        )
        .map_err(|e| format!("source_10d UV01 consume failed: {e:?}"))?;
        if n != nv {
            return Err(format!(
                "source_10d UV01 count {n} != mesh vertex count {nv}"
            ));
        }
        let compiled_bytes = self.workspace.encoded(&compiled)?.bytes.as_slice();
        let mut existing = vec![[0.0f32; 2]; nv];
        if let Ok(n) = qualia_core_db::container_10d::read_texture_coordinate_section_into(
            compiled_bytes,
            nv,
            &mut existing,
        ) {
            if n != nv {
                return Err(format!(
                    "compiled UV01 count {n} != mesh vertex count {nv}"
                ));
            }
            return Ok(compiled);
        }
        let with_uv = qualia_core_db::container_10d::attach_texture_coordinate_section(
            compiled_bytes,
            &uvs,
        )
        .map_err(|e| format!("UV01 attach failed: {e:?}"))?;
        let mut resealed = self.encode("10d", with_uv)?;
        propagate_textures(&compiled, &mut resealed);
        Ok(resealed)
    }
}
