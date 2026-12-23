//! Botanical connected-component extraction and stochastic aggregate-card LOD builder.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::{BTreeMap, HashMap};

use bytemuck::Zeroable;
use qualia_core_db::{
    bundle::{entity_verifier::verify_entity_10d, semantic_model::SemanticModelBuilder},
    container_10d::{
        self as ten,
        archetype_ref_section::{
            decode_archetype_ref_record, decode_instance_batch_into,
            decode_instance_overrides_with_physiology_into, InstanceBatchRecord,
            SsmInstanceCoeff, INSTANCE_BATCH_HEADER_SIZE, INSTANCE_BATCH_RECORD_SIZE,
            MAX_INSTANCE_BATCH_RECORDS, MAX_INSTANCE_SSM_COEFFS,
        },
        cluster_dag_section::{
            cluster_dag_encoded_len, decode_cluster_dag_section, encode_cluster_dag_section,
            ClusterDagMiniHeader, MeshletClusterNode, MAX_MESHLET_TRIANGLES,
            MAX_MESHLET_VERTICES,
        },
        manifold_identity_container::decode_container_manifold_identity,
        manifold_identity_v2::{
            encode_manifold_identity_v2, encoded_len as manifold_identity_v2_encoded_len,
            FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_INSTANCE_BATCH, FIELD_KIND_INSTANCE_OVERRIDES,
            FIELD_KIND_SCALAR, MANIFOLD_IDENTITY_V2_MAX_FIELDS, TypedFieldRecord,
        },
        node_section::{parse_node_header, read_node},
        surface_reading::decode_surface_reading,
        Container10dHeader, MaterialRecord, OpacityMode, SectionType, SubmeshRange,
        TypedPayloadResolver,
    },
    q_hash,
    render::{
        assets::Mesh,
        compile_10d::{
            compile_mesh_to_10d_with_extras_and_frames, upgrade_legacy_10d_to_holographic_v2,
            Compile10dExtras,
        },
        skeletal::{valid_motor, Motor},
    },
    specialized_libs::computational_geometry::geometry_workspace::{
        production_budget::{BufferClass, CapacityPlan, ProductionBudget},
        Cancellation,
    },
};
use sha2::{Digest, Sha256};

use super::super::source_mesh;
use super::{enclosing_sphere, read_materials};
use crate::hmc_pack_and_diff::encoded_resource;
use crate::{
    boolean, count, fields, integer, list, number, record, required, text, vector, Args,
    AssetHost, Value,
};

pub const FOLIAGE_LOD_COUNT: usize = 6;
pub const DEFAULT_FOLIAGE_LOD_CELL_SIZES_M: [f32; FOLIAGE_LOD_COUNT] =
    [0.001, 0.004, 0.016, 0.032, 0.064, 0.128];
pub const DEFAULT_TIER_TRIANGLE_CAPS: [usize; FOLIAGE_LOD_COUNT] =
    [200_000, 96_000, 48_000, 24_000, 9_000, 3_000];
pub const MAX_FOLIAGE_LOD5_TRIANGLES: usize = 3_000;
pub const MAX_FOLIAGE_COVER: f32 = 4.0;
pub const MAX_ARCHETYPE_TRIANGLES: usize = 2_000;
pub const MAX_ORGAN_INSTANCES: usize = 250_000;
pub const MAX_DISCONNECTED_MESH_TRIANGLES: usize = 400_000;
pub const MAX_FOLIAGE_SCRATCH_BYTES: usize = 50 * 1024 * 1024;
pub const MAX_10D_RING_BYTES: usize = ten::GRAPHICS_ASSET_RING_BYTES;
pub const SILHOUETTE_RASTER_DIM: usize = 128;

const DEFAULT_WORK_LIMIT: u64 = 512_000_000;
const DEFAULT_SEED: u64 = 0x51A1_B07A_4E1F_9008;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrganComponentClass {
    WoodyStem,
    FoliarCard,
}

impl OrganComponentClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WoodyStem => "woody_stem",
            Self::FoliarCard => "foliar_card",
        }
    }
}

#[derive(Debug, Clone)]
pub struct OrganArchetype {
    pub mesh: Mesh,
    pub normals: Vec<[f32; 3]>,
    pub uv0: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub materials: Vec<MaterialRecord>,
    pub submeshes: Vec<SubmeshRange>,
    pub component_override: Option<OrganComponentClass>,
    pub archetype_iri: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrganInstanceRecord {
    pub archetype_index: u16,
    pub material_variant: u16,
    pub position: [f32; 3],
    pub pga_rotor: [f32; 4],
    pub uniform_scale: f32,
    pub proc_seed: u64,
    pub entity_id_hash: u64,
}

impl OrganInstanceRecord {
    pub fn from_local_pga_motor(
        archetype_index: u16,
        material_variant: u16,
        local_pga_motor: [f32; 8],
        uniform_scale: f32,
        proc_seed: u64,
        entity_id_hash: u64,
    ) -> Result<Self, String> {
        if !uniform_scale.is_finite() || uniform_scale <= 0.0 {
            return Err("Organ instance uniform_scale must be finite and positive".into());
        }
        let m = Motor {
            r_w: f64::from(local_pga_motor[0]),
            r_x: f64::from(local_pga_motor[1]),
            r_y: f64::from(local_pga_motor[2]),
            r_z: f64::from(local_pga_motor[3]),
            d_w: f64::from(local_pga_motor[7]),
            d_x: -f64::from(local_pga_motor[4]),
            d_y: -f64::from(local_pga_motor[5]),
            d_z: -f64::from(local_pga_motor[6]),
        };
        if !valid_motor(&m) {
            return Err("Organ instance local PGA motor failed norm/Plucker check".into());
        }
        let (rot, trans) = m.to_rotation_translation();
        Ok(Self {
            archetype_index,
            material_variant,
            position: [trans[0] as f32, trans[1] as f32, trans[2] as f32],
            pga_rotor: [rot[0] as f32, rot[1] as f32, rot[2] as f32, rot[3] as f32],
            uniform_scale,
            proc_seed,
            entity_id_hash,
        })
    }

    #[inline]
    pub fn rotate_vector(&self, v: [f32; 3]) -> [f32; 3] {
        let [w, x, y, z] = normalize_rotor(self.pga_rotor);
        let vx = v[0];
        let vy = v[1];
        let vz = v[2];
        let tx = 2.0 * (y * vz - z * vy);
        let ty = 2.0 * (z * vx - x * vz);
        let tz = 2.0 * (x * vy - y * vx);
        [
            vx + w * tx + (y * tz - z * ty),
            vy + w * ty + (z * tx - x * tz),
            vz + w * tz + (x * ty - y * tx),
        ]
    }

    #[inline]
    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 3] {
        let s = self.uniform_scale;
        let r = self.rotate_vector([p[0] * s, p[1] * s, p[2] * s]);
        [
            r[0] + self.position[0],
            r[1] + self.position[1],
            r[2] + self.position[2],
        ]
    }
}

#[derive(Debug, Clone)]
pub struct OrganInstanceAssembly {
    pub archetypes: Vec<OrganArchetype>,
    pub instances: Vec<OrganInstanceRecord>,
    pub root_entity_iri: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoliageCardCluster {
    pub cell_coord: [i32; 3],
    pub centroid: [f32; 3],
    pub normal: [f32; 3],
    pub tangent_u: [f32; 3],
    pub tangent_v: [f32; 3],
    pub half_extent_u: f32,
    pub half_extent_v: f32,
    pub base_area_m2: f32,
    pub optical_cover: f32,
    pub material_slot: u16,
    pub average_color: [f32; 4],
    pub merged_component_count: u32,
    pub stochastic_hash: u64,
    pub radial_depth: f32,
}

#[derive(Debug, Clone)]
pub struct FoliageLodMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv0: Vec<[f32; 2]>,
    pub cover: Vec<f32>,
    pub colors: Vec<[f32; 4]>,
    pub triangles: Vec<[u32; 3]>,
    pub triangle_classes: Vec<OrganComponentClass>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct FoliageAggregateLod {
    pub lod_index: u8,
    pub cell_size_m: f32,
    pub instanced_only: bool,
    pub mesh: Option<FoliageLodMesh>,
    pub effective_triangle_count: usize,
    pub effective_vertex_count: usize,
    pub card_cluster_count: usize,
    pub woody_component_count: usize,
    pub foliar_component_count: usize,
    pub surviving_foliar_count: usize,
    pub pruned_foliar_count: usize,
    pub stochastic_keep_probability: f32,
    pub area_inflation_factor: f32,
    pub mean_vertex_cover: f32,
    pub max_vertex_cover: f32,
    pub lod0_silhouette_coverage: f32,
    pub tier_silhouette_coverage: f32,
    pub silhouette_coverage_error: f32,
    pub silhouette_transmittance_error: f32,
    pub uv_quadrants_preserved: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FoliageLodSpec {
    pub cell_sizes_m: [f32; FOLIAGE_LOD_COUNT],
    pub tier_triangle_caps: [usize; FOLIAGE_LOD_COUNT],
    pub materialize_instanced_fine_cap: usize,
    pub seed: u64,
    pub card_alpha_coverage: f32,
    pub byte_budget: usize,
}

impl Default for FoliageLodSpec {
    fn default() -> Self {
        Self {
            cell_sizes_m: DEFAULT_FOLIAGE_LOD_CELL_SIZES_M,
            tier_triangle_caps: DEFAULT_TIER_TRIANGLE_CAPS,
            materialize_instanced_fine_cap: 48_000,
            seed: DEFAULT_SEED,
            card_alpha_coverage: 1.0,
            byte_budget: MAX_FOLIAGE_SCRATCH_BYTES,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FoliageAggregateLodResult {
    pub lods: [FoliageAggregateLod; FOLIAGE_LOD_COUNT],
    pub source_instance_count: usize,
    pub source_component_count: usize,
    pub source_woody_components: usize,
    pub source_foliar_components: usize,
    pub source_effective_triangles: usize,
    pub crown_min: [f32; 3],
    pub crown_max: [f32; 3],
    pub peak_scratch_bytes: usize,
}

pub struct FoliageAggregateLodBuilder;

impl FoliageAggregateLodBuilder {
    pub fn build_from_assembly(
        assembly: &OrganInstanceAssembly,
        spec: &FoliageLodSpec,
        cancel: &Cancellation,
    ) -> Result<FoliageAggregateLodResult, String> {
        validate_spec(spec)?;
        if assembly.archetypes.is_empty() || assembly.instances.is_empty() {
            return Err("AREF+INST foliage assembly requires >= 1 archetype and >= 1 instance".into());
        }
        if assembly.instances.len() > MAX_ORGAN_INSTANCES {
            return Err(format!(
                "AREF+INST instance count {} exceeds {MAX_ORGAN_INSTANCES} limit",
                assembly.instances.len()
            ));
        }

        let mut plan = CapacityPlan::default();
        plan.add_slice::<OrganInstanceRecord>(BufferClass::Input, assembly.instances.len())
            .map_err(|e| e.to_string())?;
        for arch in &assembly.archetypes {
            if arch.mesh.triangles.is_empty() || arch.mesh.triangles.len() > MAX_ARCHETYPE_TRIANGLES {
                return Err(format!(
                    "Organ archetype '{}' has {} triangles (allowed 1..={MAX_ARCHETYPE_TRIANGLES})",
                    arch.archetype_iri,
                    arch.mesh.triangles.len()
                ));
            }
            validate_mesh_buffers(
                &arch.mesh,
                &arch.normals,
                &arch.uv0,
                &arch.colors,
                &arch.archetype_iri,
            )?;
            plan.add_bytes(
                BufferClass::Input,
                arch.mesh.positions.len() * 44 + arch.mesh.triangles.len() * 24,
            )
            .map_err(|e| e.to_string())?;
        }
        let mut effective_tris_est = 0usize;
        for inst in &assembly.instances {
            if let Some(arch) = assembly.archetypes.get(usize::from(inst.archetype_index)) {
                effective_tris_est = effective_tris_est.saturating_add(arch.mesh.triangles.len());
            }
        }
        let max_tier_tris = if effective_tris_est > spec.materialize_instanced_fine_cap {
            spec.tier_triangle_caps[2..].iter().copied().max().unwrap_or(48_000)
        } else {
            spec.tier_triangle_caps.iter().copied().max().unwrap_or(48_000)
        };
        let approx_cell_map = (spec
            .tier_triangle_caps
            .iter()
            .skip(2)
            .copied()
            .max()
            .unwrap_or(48_000)
            / 2)
            .saturating_mul(4)
            .min(80_000);
        plan.add_slice::<CellAccum>(BufferClass::Scratch, approx_cell_map)
            .map_err(|e| e.to_string())?;
        plan.add_bytes(BufferClass::Scratch, std::mem::size_of::<OrthoSilhouette>())
            .map_err(|e| e.to_string())?;
        plan.add_bytes(BufferClass::Output, max_tier_tris.saturating_mul(112))
            .map_err(|e| e.to_string())?;

        let budget_limit = spec.byte_budget.min(MAX_FOLIAGE_SCRATCH_BYTES);
        let mut budget = ProductionBudget::admit(plan, budget_limit, DEFAULT_WORK_LIMIT, cancel)
            .map_err(|e| format!("Foliage LOD capacity budget exceeded: {e}"))?;
        let peak_scratch_bytes = budget.capacity_plan().total_bytes().unwrap_or(budget_limit);

        let mut arch_extracted = Vec::with_capacity(assembly.archetypes.len());
        for arch in &assembly.archetypes {
            arch_extracted.push(extract_mesh_components(
                &arch.mesh,
                &arch.normals,
                &arch.uv0,
                &arch.colors,
                &arch.materials,
                &arch.submeshes,
                arch.component_override,
            )?);
        }

        let arch_len = assembly.archetypes.len();
        let mut crown_min = [f32::INFINITY; 3];
        let mut crown_max = [f32::NEG_INFINITY; 3];
        let mut effective_tris = 0usize;
        let mut woody_comps = 0usize;
        let mut foliar_comps = 0usize;

        for (idx, inst) in assembly.instances.iter().enumerate() {
            if idx & 4095 == 0 {
                budget.checkpoint(4096).map_err(|e| e.to_string())?;
            }
            let arch_idx = usize::from(inst.archetype_index);
            if arch_idx >= arch_len {
                return Err(format!(
                    "Instance {idx} references archetype_index {arch_idx} >= {arch_len}"
                ));
            }
            if !inst.uniform_scale.is_finite()
                || inst.uniform_scale <= 0.0
                || inst.position.iter().any(|x| !x.is_finite())
                || inst.pga_rotor.iter().any(|x| !x.is_finite())
            {
                return Err(format!("Instance {idx} has non-finite or invalid transform"));
            }
            let arch = &assembly.archetypes[arch_idx];
            let ext = &arch_extracted[arch_idx];
            effective_tris = effective_tris.saturating_add(arch.mesh.triangles.len());
            woody_comps = woody_comps.saturating_add(ext.woody_count);
            foliar_comps = foliar_comps.saturating_add(ext.foliar_count);

            for p in bbox_corners(arch.mesh.min, arch.mesh.max) {
                let wp = inst.transform_point(p);
                for a in 0..3 {
                    crown_min[a] = crown_min[a].min(wp[a]);
                    crown_max[a] = crown_max[a].max(wp[a]);
                }
            }
        }

        let (crown_center, crown_radius) = crown_sphere(crown_min, crown_max)?;
        let (rast_min, rast_max) = padded_raster_bounds(crown_min, crown_max, spec.cell_sizes_m[5]);
        let mut lod0_rast = Box::new(OrthoSilhouette::new(rast_min, rast_max));

        for (idx, inst) in assembly.instances.iter().enumerate() {
            if idx & 4095 == 0 {
                budget.checkpoint(4096).map_err(|e| e.to_string())?;
            }
            let arch = &assembly.archetypes[usize::from(inst.archetype_index)];
            for tri in &arch.mesh.triangles {
                let p0 = inst.transform_point(arch.mesh.positions[tri[0] as usize]);
                let p1 = inst.transform_point(arch.mesh.positions[tri[1] as usize]);
                let p2 = inst.transform_point(arch.mesh.positions[tri[2] as usize]);
                lod0_rast.rasterize_triangle(p0, p1, p2);
            }
        }
        let lod0_cov = lod0_rast.mean_coverage();

        let source_summary = SourceStats {
            effective_tris,
            woody_comps,
            foliar_comps,
            crown_center,
            crown_radius,
            lod0_cov,
        };

        let mut lods: [Option<FoliageAggregateLod>; FOLIAGE_LOD_COUNT] =
            [None, None, None, None, None, None];

        for tier in 0..FOLIAGE_LOD_COUNT {
            budget.checkpoint(1024).map_err(|e| e.to_string())?;
            let lod = build_tier_from_assembly(
                tier as u8,
                spec.cell_sizes_m[tier],
                spec.tier_triangle_caps[tier],
                assembly,
                &arch_extracted,
                &source_summary,
                &lod0_rast,
                spec,
                &mut budget,
            )?;
            lods[tier] = Some(lod);
        }

        let lods = lods.map(|slot| slot.expect("all 6 foliage LOD tiers constructed"));
        Ok(FoliageAggregateLodResult {
            lods,
            source_instance_count: assembly.instances.len(),
            source_component_count: woody_comps + foliar_comps,
            source_woody_components: woody_comps,
            source_foliar_components: foliar_comps,
            source_effective_triangles: effective_tris,
            crown_min,
            crown_max,
            peak_scratch_bytes,
        })
    }

    pub fn build_from_mesh(
        mesh: &Mesh,
        normals: Option<&[[f32; 3]]>,
        uv0: Option<&[[f32; 2]]>,
        colors: Option<&[[f32; 4]]>,
        materials: &[MaterialRecord],
        submeshes: &[SubmeshRange],
        spec: &FoliageLodSpec,
        cancel: &Cancellation,
    ) -> Result<FoliageAggregateLodResult, String> {
        validate_spec(spec)?;
        if mesh.triangles.is_empty() || mesh.triangles.len() > MAX_DISCONNECTED_MESH_TRIANGLES {
            return Err(format!(
                "Canopy mesh triangle count {} outside 1..={MAX_DISCONNECTED_MESH_TRIANGLES}",
                mesh.triangles.len()
            ));
        }
        let nv = mesh.positions.len();
        let owned_normals: Vec<[f32; 3]> = match normals {
            Some(n) => {
                if n.len() != nv {
                    return Err("Mesh normal count differs from vertex count".into());
                }
                n.to_vec()
            }
            None => compute_vertex_normals(mesh),
        };
        let owned_uv0: Vec<[f32; 2]> = match uv0 {
            Some(u) => {
                if u.len() != nv {
                    return Err("Mesh UV0 count differs from vertex count".into());
                }
                u.to_vec()
            }
            None => synthesize_planar_uv0(mesh),
        };
        let owned_colors: Vec<[f32; 4]> = match colors {
            Some(c) => {
                if c.len() != nv {
                    return Err("Mesh color count differs from vertex count".into());
                }
                c.to_vec()
            }
            None => vec![[0.24, 0.44, 0.19, 1.0]; nv],
        };
        validate_mesh_buffers(mesh, &owned_normals, &owned_uv0, &owned_colors, "canopy_mesh")?;

        let mut plan = CapacityPlan::default();
        plan.add_bytes(
            BufferClass::Input,
            nv * 48 + mesh.triangles.len() * 24,
        )
        .map_err(|e| e.to_string())?;
        plan.add_slice::<u32>(BufferClass::Scratch, nv + mesh.triangles.len() * 4)
            .map_err(|e| e.to_string())?;
        plan.add_bytes(BufferClass::Scratch, std::mem::size_of::<OrthoSilhouette>())
            .map_err(|e| e.to_string())?;
        let max_tier_tris = spec.tier_triangle_caps.iter().copied().max().unwrap_or(200_000);
        plan.add_bytes(BufferClass::Output, max_tier_tris.saturating_mul(112))
            .map_err(|e| e.to_string())?;

        let budget_limit = spec.byte_budget.min(MAX_FOLIAGE_SCRATCH_BYTES);
        let mut budget = ProductionBudget::admit(plan, budget_limit, DEFAULT_WORK_LIMIT, cancel)
            .map_err(|e| format!("Foliage LOD mesh budget exceeded: {e}"))?;
        let peak_scratch_bytes = budget.capacity_plan().total_bytes().unwrap_or(budget_limit);

        let extracted = extract_mesh_components(
            mesh,
            &owned_normals,
            &owned_uv0,
            &owned_colors,
            materials,
            submeshes,
            None,
        )?;
        let (crown_center, crown_radius) = crown_sphere(mesh.min, mesh.max)?;
        let (rast_min, rast_max) = padded_raster_bounds(mesh.min, mesh.max, spec.cell_sizes_m[5]);
        let mut lod0_rast = Box::new(OrthoSilhouette::new(rast_min, rast_max));
        for tri in &mesh.triangles {
            lod0_rast.rasterize_triangle(
                mesh.positions[tri[0] as usize],
                mesh.positions[tri[1] as usize],
                mesh.positions[tri[2] as usize],
            );
        }
        let lod0_cov = lod0_rast.mean_coverage();

        let dummy_inst = OrganInstanceRecord {
            archetype_index: 0,
            material_variant: 0,
            position: [0.0, 0.0, 0.0],
            pga_rotor: [1.0, 0.0, 0.0, 0.0],
            uniform_scale: 1.0,
            proc_seed: spec.seed,
            entity_id_hash: 1,
        };
        let assembly = OrganInstanceAssembly {
            archetypes: vec![OrganArchetype {
                mesh: mesh.clone(),
                normals: owned_normals,
                uv0: owned_uv0,
                colors: owned_colors,
                materials: materials.to_vec(),
                submeshes: submeshes.to_vec(),
                component_override: None,
                archetype_iri: "urn:qualia:botany:canopy-mesh".into(),
            }],
            instances: vec![dummy_inst],
            root_entity_iri: "urn:qualia:botany:canopy-mesh".into(),
        };
        let source_summary = SourceStats {
            effective_tris: mesh.triangles.len(),
            woody_comps: extracted.woody_count,
            foliar_comps: extracted.foliar_count,
            crown_center,
            crown_radius,
            lod0_cov,
        };
        let arch_extracted = [extracted];

        let mut lods: [Option<FoliageAggregateLod>; FOLIAGE_LOD_COUNT] =
            [None, None, None, None, None, None];
        for tier in 0..FOLIAGE_LOD_COUNT {
            budget.checkpoint(1024).map_err(|e| e.to_string())?;
            let lod = build_tier_from_assembly(
                tier as u8,
                spec.cell_sizes_m[tier],
                spec.tier_triangle_caps[tier],
                &assembly,
                &arch_extracted,
                &source_summary,
                &lod0_rast,
                spec,
                &mut budget,
            )?;
            lods[tier] = Some(lod);
        }

        let lods = lods.map(|slot| slot.expect("all 6 foliage LOD tiers constructed"));
        Ok(FoliageAggregateLodResult {
            lods,
            source_instance_count: 1,
            source_component_count: arch_extracted[0].components.len(),
            source_woody_components: arch_extracted[0].woody_count,
            source_foliar_components: arch_extracted[0].foliar_count,
            source_effective_triangles: mesh.triangles.len(),
            crown_min: mesh.min,
            crown_max: mesh.max,
            peak_scratch_bytes,
        })
    }
}

struct ExtractedComponent {
    class: OrganComponentClass,
    triangles: Vec<u32>,
    material_slot: u16,
    centroid: [f32; 3],
    normal: [f32; 3],
    tangent_u: [f32; 3],
    tangent_v: [f32; 3],
    half_extent_u: f32,
    half_extent_v: f32,
    area_m2: f32,
    avg_color: [f32; 4],
}

struct ExtractedArchetype {
    components: Vec<ExtractedComponent>,
    woody_count: usize,
    foliar_count: usize,
    tri_classes: Vec<OrganComponentClass>,
}

struct SourceStats {
    effective_tris: usize,
    woody_comps: usize,
    foliar_comps: usize,
    crown_center: [f32; 3],
    crown_radius: f32,
    lod0_cov: f32,
}

#[derive(Clone, Copy)]
struct CellAccum {
    cell_coord: [i32; 3],
    material_slot: u16,
    weight_sum: f64,
    pos_sum: [f64; 3],
    normal_sum: [f64; 3],
    tu_sum: [f64; 3],
    tv_sum: [f64; 3],
    ref_normal: [f32; 3],
    span_min: [f32; 3],
    span_max: [f32; 3],
    max_half_u: f32,
    max_half_v: f32,
    color_sum: [f64; 4],
    comp_count: u32,
    hash_key: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct SpatialCellKey {
    ix: i32,
    iy: i32,
    iz: i32,
    material_slot: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct VertexClusterKey {
    ix: i32,
    iy: i32,
    iz: i32,
    uv_quad: u8,
    frame_oct: u8,
    class_tag: u8,
    material_slot: u16,
}

struct OrthoSilhouette {
    min: [f32; 3],
    max: [f32; 3],
    inv_span: [f32; 3],
    sub_masks: Vec<u16>,
}

impl OrthoSilhouette {
    fn new(min: [f32; 3], max: [f32; 3]) -> Self {
        let mut inv_span = [1.0f32; 3];
        for a in 0..3 {
            let ext = (max[a] - min[a]).max(1e-4);
            inv_span[a] = ext.recip();
        }
        Self {
            min,
            max,
            inv_span,
            sub_masks: vec![0u16; 3 * SILHOUETTE_RASTER_DIM * SILHOUETTE_RASTER_DIM],
        }
    }

    #[inline]
    fn clear(&mut self) {
        self.sub_masks.fill(0);
    }

    #[inline]
    fn project_axis(&self, axis: usize, p: [f32; 3]) -> [f32; 2] {
        let nx = ((p[0] - self.min[0]) * self.inv_span[0]).clamp(0.0, 1.0);
        let ny = ((p[1] - self.min[1]) * self.inv_span[1]).clamp(0.0, 1.0);
        let nz = ((p[2] - self.min[2]) * self.inv_span[2]).clamp(0.0, 1.0);
        match axis {
            0 => [ny, nz],
            1 => [nx, nz],
            _ => [nx, ny],
        }
    }

    fn rasterize_triangle(&mut self, p0: [f32; 3], p1: [f32; 3], p2: [f32; 3]) {
        let dim = SILHOUETTE_RASTER_DIM;
        let sub_dim = (dim * 4) as f32;
        for axis in 0..3 {
            let a = self.project_axis(axis, p0);
            let b = self.project_axis(axis, p1);
            let c = self.project_axis(axis, p2);
            let [ax, ay] = [a[0] * sub_dim, a[1] * sub_dim];
            let [bx, by] = [b[0] * sub_dim, b[1] * sub_dim];
            let [cx, cy] = [c[0] * sub_dim, c[1] * sub_dim];
            let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
            if area.abs() <= 1e-6 {
                continue;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            let min_sx = ax.min(bx).min(cx).floor().max(0.0) as usize;
            let max_sx = (ax.max(bx).max(cx).ceil() as usize).min(dim * 4 - 1);
            let min_sy = ay.min(by).min(cy).floor().max(0.0) as usize;
            let max_sy = (ay.max(by).max(cy).ceil() as usize).min(dim * 4 - 1);
            let plane_off = axis * dim * dim;

            let mut any_hit = false;
            for sy in min_sy..=max_sy {
                let py = sy as f32 + 0.5;
                let pix_y = sy >> 2;
                let sub_y = sy & 3;
                for sx in min_sx..=max_sx {
                    let px = sx as f32 + 0.5;
                    let e0 = ((bx - ax) * (py - ay) - (by - ay) * (px - ax)) * sign;
                    let e1 = ((cx - bx) * (py - by) - (cy - by) * (px - bx)) * sign;
                    let e2 = ((ax - cx) * (py - cy) - (ay - cy) * (px - cx)) * sign;
                    if e0 >= -1e-4 && e1 >= -1e-4 && e2 >= -1e-4 {
                        let pix_x = sx >> 2;
                        let sub_x = sx & 3;
                        let bit = 1u16 << (sub_y * 4 + sub_x);
                        self.sub_masks[plane_off + pix_y * dim + pix_x] |= bit;
                        any_hit = true;
                    }
                }
            }
            if !any_hit && area.abs() >= 0.04 {
                let mid_sx = (((ax + bx + cx) / 3.0).clamp(0.0, sub_dim - 1.0)) as usize;
                let mid_sy = (((ay + by + cy) / 3.0).clamp(0.0, sub_dim - 1.0)) as usize;
                let pix_x = mid_sx >> 2;
                let pix_y = mid_sy >> 2;
                let bit = 1u16 << ((mid_sy & 3) * 4 + (mid_sx & 3));
                self.sub_masks[plane_off + pix_y * dim + pix_x] |= bit;
            }
        }
    }

    fn mean_coverage(&self) -> f32 {
        let mut total_bits = 0u64;
        for &mask in &self.sub_masks {
            total_bits += u64::from(mask.count_ones());
        }
        let max_bits = (self.sub_masks.len() * 16) as f64;
        (total_bits as f64 / max_bits) as f32
    }
}

fn validate_spec(spec: &FoliageLodSpec) -> Result<(), String> {
    if spec.byte_budget == 0 || spec.byte_budget > MAX_10D_RING_BYTES {
        return Err("Foliage LOD byte_budget exceeds admitted container bounds".into());
    }
    if !spec.card_alpha_coverage.is_finite() || !(0.05..=1.0).contains(&spec.card_alpha_coverage) {
        return Err("card_alpha_coverage must be in 0.05..=1.0".into());
    }
    let mut prior_cell = 0.0f32;
    for (idx, (&cell, &cap)) in spec
        .cell_sizes_m
        .iter()
        .zip(spec.tier_triangle_caps.iter())
        .enumerate()
    {
        if !cell.is_finite() || cell <= 0.0 || cell < prior_cell {
            return Err(format!("LOD{idx} cell_size_m {cell} must be strictly positive and non-decreasing"));
        }
        if cap == 0 {
            return Err(format!("LOD{idx} triangle cap must be >= 1"));
        }
        prior_cell = cell;
    }
    if spec.tier_triangle_caps[5] > MAX_FOLIAGE_LOD5_TRIANGLES {
        return Err(format!(
            "LOD5 triangle cap {} exceeds {MAX_FOLIAGE_LOD5_TRIANGLES}",
            spec.tier_triangle_caps[5]
        ));
    }
    Ok(())
}

fn validate_mesh_buffers(
    mesh: &Mesh,
    normals: &[[f32; 3]],
    uv0: &[[f32; 2]],
    colors: &[[f32; 4]],
    label: &str,
) -> Result<(), String> {
    let nv = mesh.positions.len();
    if nv < 3 || normals.len() != nv || uv0.len() != nv || colors.len() != nv {
        return Err(format!("Organ '{label}' vertex attribute lengths mismatch"));
    }
    if mesh.positions.iter().flatten().any(|v| !v.is_finite() || v.abs() > 1e5)
        || normals.iter().flatten().any(|v| !v.is_finite())
        || uv0.iter().flatten().any(|v| !v.is_finite() || v.abs() > 1e5)
        || colors.iter().flatten().any(|v| !v.is_finite())
    {
        return Err(format!("Organ '{label}' has non-finite or out-of-range attributes"));
    }
    if mesh
        .triangles
        .iter()
        .flatten()
        .any(|&idx| idx as usize >= nv)
    {
        return Err(format!("Organ '{label}' has out-of-range triangle index"));
    }
    Ok(())
}

fn extract_mesh_components(
    mesh: &Mesh,
    normals: &[[f32; 3]],
    uv0: &[[f32; 2]],
    colors: &[[f32; 4]],
    materials: &[MaterialRecord],
    submeshes: &[SubmeshRange],
    component_override: Option<OrganComponentClass>,
) -> Result<ExtractedArchetype, String> {
    let nv = mesh.positions.len();
    let nt = mesh.triangles.len();
    let mut parent: Vec<u32> = (0..nv as u32).collect();
    for tri in &mesh.triangles {
        uf_union(&mut parent, tri[0], tri[1]);
        uf_union(&mut parent, tri[1], tri[2]);
    }

    let tri_mat_slots = resolve_tri_material_slots(nt, materials, submeshes);
    let mut comp_lookup: BTreeMap<u32, usize> = BTreeMap::new();
    let mut comp_tris: Vec<Vec<u32>> = Vec::new();
    for (ti, tri) in mesh.triangles.iter().enumerate() {
        let root = uf_find(&mut parent, tri[0]);
        let comp_idx = *comp_lookup.entry(root).or_insert_with(|| {
            let id = comp_tris.len();
            comp_tris.push(Vec::new());
            id
        });
        comp_tris[comp_idx].push(ti as u32);
    }

    let mut components = Vec::with_capacity(comp_tris.len());
    let mut tri_classes = vec![OrganComponentClass::FoliarCard; nt];
    let mut woody_count = 0usize;
    let mut foliar_count = 0usize;

    for tris in comp_tris {
        let mut area_sum = 0.0f64;
        let mut uv_area_sum = 0.0f64;
        let mut pos_area_sum = [0.0f64; 3];
        let mut normal_sum = [0.0f64; 3];
        let mut color_sum = [0.0f64; 4];
        let mut cmin = [f32::INFINITY; 3];
        let mut cmax = [f32::NEG_INFINITY; 3];
        let mut mat_slot = 0u16;
        let mut first_n = [0.0f32; 3];
        let mut opposing_dot_min = 1.0f32;
        let mut ref_tangent = [1.0f32, 0.0, 0.0];
        let mut has_first = false;

        let mut edge_counts: HashMap<(u32, u32), u8> = HashMap::new();
        for (idx_in_comp, &ti_u32) in tris.iter().enumerate() {
            let ti = ti_u32 as usize;
            if idx_in_comp == 0 {
                mat_slot = tri_mat_slots[ti];
            }
            let tri = mesh.triangles[ti];
            let p = tri.map(|vi| mesh.positions[vi as usize]);
            let uvs = tri.map(|vi| uv0[vi as usize]);
            let uv_cross = (uvs[1][0] - uvs[0][0]) * (uvs[2][1] - uvs[0][1])
                - (uvs[1][1] - uvs[0][1]) * (uvs[2][0] - uvs[0][0]);
            uv_area_sum += 0.5 * f64::from(uv_cross.abs());
            for pt in p {
                for a in 0..3 {
                    cmin[a] = cmin[a].min(pt[a]);
                    cmax[a] = cmax[a].max(pt[a]);
                }
            }
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let cross_v = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let c_len = (cross_v[0] * cross_v[0] + cross_v[1] * cross_v[1] + cross_v[2] * cross_v[2])
                .sqrt();
            let tri_area = 0.5 * f64::from(c_len);
            let n_tri = if c_len > 1e-8 {
                [cross_v[0] / c_len, cross_v[1] / c_len, cross_v[2] / c_len]
            } else {
                normals[tri[0] as usize]
            };
            if !has_first {
                first_n = n_tri;
                if c_len > 1e-8 {
                    ref_tangent = normalize3(e1);
                }
                has_first = true;
            } else {
                let d = first_n[0] * n_tri[0] + first_n[1] * n_tri[1] + first_n[2] * n_tri[2];
                opposing_dot_min = opposing_dot_min.min(d);
            }
            let aligned_n = if (first_n[0] * n_tri[0] + first_n[1] * n_tri[1] + first_n[2] * n_tri[2])
                >= 0.0
            {
                n_tri
            } else {
                [-n_tri[0], -n_tri[1], -n_tri[2]]
            };

            let w = tri_area.max(1e-10);
            area_sum += w;
            let tri_cen = [
                f64::from(p[0][0] + p[1][0] + p[2][0]) / 3.0,
                f64::from(p[0][1] + p[1][1] + p[2][1]) / 3.0,
                f64::from(p[0][2] + p[1][2] + p[2][2]) / 3.0,
            ];
            for a in 0..3 {
                pos_area_sum[a] += tri_cen[a] * w;
                normal_sum[a] += f64::from(aligned_n[a]) * w;
            }
            for &vi in &tri {
                let col = colors[vi as usize];
                for c in 0..4 {
                    color_sum[c] += f64::from(col[c]) * (w / 3.0);
                }
            }
            for k in 0..3 {
                let u = tri[k];
                let v = tri[(k + 1) % 3];
                let key = (u.min(v), u.max(v));
                let entry = edge_counts.entry(key).or_insert(0);
                *entry = entry.saturating_add(1);
            }
        }

        let boundary_edges = edge_counts.values().filter(|&&c| c == 1).count();
        let mut exts = [
            (cmax[0] - cmin[0]).abs(),
            (cmax[1] - cmin[1]).abs(),
            (cmax[2] - cmin[2]).abs(),
        ];
        exts.sort_by(|a, b| a.total_cmp(b));
        let thin_sheet = exts[0] <= 0.22 * exts[1].max(1e-5);
        let closed_or_tubular =
            boundary_edges <= 6 && opposing_dot_min < -0.25 && !thin_sheet && uv_area_sum >= 0.0;
        let mat = materials.get(usize::from(mat_slot));

        let class = match component_override {
            Some(explicit) => explicit,
            None => {
                if let Some(m) = mat {
                    if m.opacity_mode != OpacityMode::Opaque || m.wind_animated || m.double_sided {
                        OrganComponentClass::FoliarCard
                    } else if closed_or_tubular {
                        OrganComponentClass::WoodyStem
                    } else {
                        OrganComponentClass::FoliarCard
                    }
                } else if closed_or_tubular && tris.len() >= 8 {
                    OrganComponentClass::WoodyStem
                } else {
                    OrganComponentClass::FoliarCard
                }
            }
        };

        for &ti in &tris {
            tri_classes[ti as usize] = class;
        }
        match class {
            OrganComponentClass::WoodyStem => woody_count += 1,
            OrganComponentClass::FoliarCard => foliar_count += 1,
        }

        let centroid = [
            (pos_area_sum[0] / area_sum) as f32,
            (pos_area_sum[1] / area_sum) as f32,
            (pos_area_sum[2] / area_sum) as f32,
        ];
        let avg_color = [
            (color_sum[0] / area_sum) as f32,
            (color_sum[1] / area_sum) as f32,
            (color_sum[2] / area_sum) as f32,
            (color_sum[3] / area_sum).clamp(0.0, 1.0) as f32,
        ];
        let normal = normalize3([
            normal_sum[0] as f32,
            normal_sum[1] as f32,
            normal_sum[2] as f32,
        ]);
        let (tangent_u, tangent_v) = build_tangent_frame(normal, ref_tangent);

        let mut max_u = 1e-4f32;
        let mut max_v = 1e-4f32;
        for &ti in &tris {
            for vi in mesh.triangles[ti as usize] {
                let p = mesh.positions[vi as usize];
                let d = [p[0] - centroid[0], p[1] - centroid[1], p[2] - centroid[2]];
                max_u = max_u.max((d[0] * tangent_u[0] + d[1] * tangent_u[1] + d[2] * tangent_u[2]).abs());
                max_v = max_v.max((d[0] * tangent_v[0] + d[1] * tangent_v[1] + d[2] * tangent_v[2]).abs());
            }
        }
        let uv_area_scale = ((area_sum as f32) / (4.0 * max_u * max_v)).sqrt().clamp(0.5, 1.25);

        components.push(ExtractedComponent {
            class,
            triangles: tris,
            material_slot: mat_slot,
            centroid,
            normal,
            tangent_u,
            tangent_v,
            half_extent_u: (max_u * uv_area_scale).max(1e-3),
            half_extent_v: (max_v * uv_area_scale).max(1e-3),
            area_m2: area_sum as f32,
            avg_color,
        });
    }

    Ok(ExtractedArchetype {
        components,
        woody_count,
        foliar_count,
        tri_classes,
    })
}

fn build_tier_from_assembly(
    lod_index: u8,
    cell_size_m: f32,
    tri_cap: usize,
    assembly: &OrganInstanceAssembly,
    extracted: &[ExtractedArchetype],
    source: &SourceStats,
    lod0_rast: &OrthoSilhouette,
    spec: &FoliageLodSpec,
    budget: &mut ProductionBudget<'_>,
) -> Result<FoliageAggregateLod, String> {
    if lod_index <= 1 && source.effective_tris > spec.materialize_instanced_fine_cap {
        let mut total_eff_tris = 0usize;
        let mut total_eff_verts = 0usize;
        for (a_idx, inst_arch) in assembly.archetypes.iter().enumerate() {
            let count = assembly
                .instances
                .iter()
                .filter(|inst| usize::from(inst.archetype_index) == a_idx)
                .count();
            if count == 0 {
                continue;
            }
            let clustered = cluster_mesh_vertices_with_uv_quadrants(
                &inst_arch.mesh,
                &inst_arch.normals,
                &inst_arch.uv0,
                &inst_arch.colors,
                &extracted[a_idx].tri_classes,
                cell_size_m,
            )?;
            total_eff_tris = total_eff_tris.saturating_add(clustered.triangles.len() * count);
            total_eff_verts = total_eff_verts.saturating_add(clustered.positions.len() * count);
        }
        return Ok(FoliageAggregateLod {
            lod_index,
            cell_size_m,
            instanced_only: true,
            mesh: None,
            effective_triangle_count: total_eff_tris,
            effective_vertex_count: total_eff_verts,
            card_cluster_count: source.foliar_comps,
            woody_component_count: source.woody_comps,
            foliar_component_count: source.foliar_comps,
            surviving_foliar_count: source.foliar_comps,
            pruned_foliar_count: 0,
            stochastic_keep_probability: 1.0,
            area_inflation_factor: 1.0,
            mean_vertex_cover: 1.0,
            max_vertex_cover: 1.0,
            lod0_silhouette_coverage: source.lod0_cov,
            tier_silhouette_coverage: source.lod0_cov,
            silhouette_coverage_error: 0.0,
            silhouette_transmittance_error: 0.0,
            uv_quadrants_preserved: true,
        });
    }

    // Fine direct mesh clustering path when <= materialize_instanced_fine_cap triangles.
    if lod_index <= 1 {
        let mut direct_mesh = realize_bounded_mesh(assembly, extracted, spec.materialize_instanced_fine_cap)?;
        if lod_index == 1 {
            direct_mesh = cluster_lod_mesh_vertices(&direct_mesh, cell_size_m)?;
        }
        let mut rast = OrthoSilhouette::new(lod0_rast.min, lod0_rast.max);
        for tri in &direct_mesh.triangles {
            rast.rasterize_triangle(
                direct_mesh.positions[tri[0] as usize],
                direct_mesh.positions[tri[1] as usize],
                direct_mesh.positions[tri[2] as usize],
            );
        }
        let tier_cov = rast.mean_coverage();
        let cov_err = coverage_relative_error(source.lod0_cov, tier_cov);
        let trans_err = (tier_cov - source.lod0_cov).abs();
        let uv_ok = verify_uv_quadrants_preserved(&direct_mesh);
        return Ok(FoliageAggregateLod {
            lod_index,
            cell_size_m,
            instanced_only: false,
            effective_triangle_count: direct_mesh.triangles.len(),
            effective_vertex_count: direct_mesh.positions.len(),
            card_cluster_count: source.foliar_comps,
            woody_component_count: source.woody_comps,
            foliar_component_count: source.foliar_comps,
            surviving_foliar_count: source.foliar_comps,
            pruned_foliar_count: 0,
            stochastic_keep_probability: 1.0,
            area_inflation_factor: 1.0,
            mean_vertex_cover: 1.0,
            max_vertex_cover: 1.0,
            lod0_silhouette_coverage: source.lod0_cov,
            tier_silhouette_coverage: tier_cov,
            silhouette_coverage_error: cov_err,
            silhouette_transmittance_error: trans_err,
            uv_quadrants_preserved: uv_ok,
            mesh: Some(direct_mesh),
        });
    }

    // Coarse tiers (LOD2..LOD5): Woody stem clustering + Stochastic Aggregate-Detail Card Pruning.
    let stem_budget_tris = (tri_cap / 5).max(if source.woody_comps > 0 { 120 } else { 0 });
    let mut woody_mesh = cluster_woody_stems(
        assembly,
        extracted,
        cell_size_m,
        stem_budget_tris,
        budget,
    )?;

    let foliar_tri_budget = tri_cap.saturating_sub(woody_mesh.triangles.len()).max(2);
    let max_foliar_cards = (foliar_tri_budget / 2).max(1);

    let inv_cell = cell_size_m.recip();
    let max_accum_cells = max_foliar_cards.saturating_mul(4).min(80_000);
    let mut cell_map: HashMap<SpatialCellKey, CellAccum> =
        HashMap::with_capacity(max_accum_cells.min(4096));

    let pre_stream_keep = if source.foliar_comps > max_accum_cells.saturating_mul(3) {
        (max_accum_cells as f64 * 2.5 / source.foliar_comps as f64).clamp(0.05, 1.0)
    } else {
        1.0
    };

    for (inst_idx, inst) in assembly.instances.iter().enumerate() {
        if inst_idx & 4095 == 0 {
            budget.checkpoint(4096).map_err(|e| e.to_string())?;
        }
        let arch_ext = &extracted[usize::from(inst.archetype_index)];
        let s = inst.uniform_scale;
        let area_scale = s * s;

        for (comp_idx, comp) in arch_ext.components.iter().enumerate() {
            if comp.class != OrganComponentClass::FoliarCard {
                continue;
            }
            if pre_stream_keep < 1.0 {
                let h = splitmix64(
                    spec.seed
                        ^ (inst_idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ (comp_idx as u64),
                );
                let u01 = ((h >> 11) as f64) * (1.0 / 9007199254740992.0);
                if u01 > pre_stream_keep {
                    continue;
                }
            }
            let wc = inst.transform_point(comp.centroid);
            let cell_coord = [
                (wc[0] * inv_cell).floor() as i32,
                (wc[1] * inv_cell).floor() as i32,
                (wc[2] * inv_cell).floor() as i32,
            ];
            let wn = normalize3(inst.rotate_vector(comp.normal));
            let wtu = normalize3(inst.rotate_vector(comp.tangent_u));
            let wtv = normalize3(inst.rotate_vector(comp.tangent_v));
            let hu = comp.half_extent_u * s;
            let hv = comp.half_extent_v * s;
            let w = (f64::from(comp.area_m2 * area_scale) * f64::from(spec.card_alpha_coverage))
                .max(1e-7)
                / pre_stream_keep;
            let mat_slot = comp.material_slot ^ inst.material_variant;

            let key = SpatialCellKey {
                ix: cell_coord[0],
                iy: cell_coord[1],
                iz: cell_coord[2],
                material_slot: mat_slot,
            };

            if !cell_map.contains_key(&key) && cell_map.len() >= max_accum_cells {
                // Keep bounded cell table; fold into nearest occupied coarse cell slot via mask.
                let folded = SpatialCellKey {
                    ix: cell_coord[0] >> 1,
                    iy: cell_coord[1] >> 1,
                    iz: cell_coord[2] >> 1,
                    material_slot: mat_slot,
                };
                accumulate_cell(&mut cell_map, folded, cell_coord, wc, wn, wtu, wtv, hu, hv, w, comp.avg_color, spec.seed);
            } else {
                accumulate_cell(&mut cell_map, key, cell_coord, wc, wn, wtu, wtv, hu, hv, w, comp.avg_color, spec.seed);
            }
        }
    }

    let candidate_cell_count = cell_map.len();
    let mut cards: Vec<FoliageCardCluster> = Vec::with_capacity(candidate_cell_count);
    for (_, acc) in cell_map {
        let inv_w = acc.weight_sum.recip();
        let centroid = [
            (acc.pos_sum[0] * inv_w) as f32,
            (acc.pos_sum[1] * inv_w) as f32,
            (acc.pos_sum[2] * inv_w) as f32,
        ];
        let normal = normalize3([
            acc.normal_sum[0] as f32,
            acc.normal_sum[1] as f32,
            acc.normal_sum[2] as f32,
        ]);
        let rough_u = normalize3([
            acc.tu_sum[0] as f32,
            acc.tu_sum[1] as f32,
            acc.tu_sum[2] as f32,
        ]);
        let (tangent_u, tangent_v) = build_tangent_frame(normal, rough_u);

        let mut span_u = acc.max_half_u;
        let mut span_v = acc.max_half_v;
        for corners_axis in bbox_corners(acc.span_min, acc.span_max) {
            let d = [
                corners_axis[0] - centroid[0],
                corners_axis[1] - centroid[1],
                corners_axis[2] - centroid[2],
            ];
            span_u = span_u.max((d[0] * tangent_u[0] + d[1] * tangent_u[1] + d[2] * tangent_u[2]).abs());
            span_v = span_v.max((d[0] * tangent_v[0] + d[1] * tangent_v[1] + d[2] * tangent_v[2]).abs());
        }
        let base_area = (4.0 * span_u * span_v).max(acc.weight_sum as f32 * 0.25);
        let dx = centroid[0] - source.crown_center[0];
        let dy = centroid[1] - source.crown_center[1];
        let dz = centroid[2] - source.crown_center[2];
        let radial_depth = ((dx * dx + dy * dy + dz * dz).sqrt() / source.crown_radius).clamp(0.0, 1.0);

        cards.push(FoliageCardCluster {
            cell_coord: acc.cell_coord,
            centroid,
            normal,
            tangent_u,
            tangent_v,
            half_extent_u: span_u.max(cell_size_m * 0.35),
            half_extent_v: span_v.max(cell_size_m * 0.35),
            base_area_m2: base_area,
            optical_cover: 1.0,
            material_slot: acc.material_slot,
            average_color: [
                (acc.color_sum[0] * inv_w) as f32,
                (acc.color_sum[1] * inv_w) as f32,
                (acc.color_sum[2] * inv_w) as f32,
                (acc.color_sum[3] * inv_w).clamp(0.25, 1.0) as f32,
            ],
            merged_component_count: acc.comp_count,
            stochastic_hash: acc.hash_key,
            radial_depth,
        });
    }

    // Stochastic Aggregate-Detail Card Pruning prioritized against deep interior cards first.
    let mut keep_probability = if cards.len() > max_foliar_cards {
        (max_foliar_cards as f32) / (cards.len() as f32)
    } else {
        1.0
    };
    let tier_prune_floor = match lod_index {
        2 => 0.90,
        3 => 0.72,
        4 => 0.50,
        _ => 0.35,
    };
    if candidate_cell_count > 64 && keep_probability > tier_prune_floor {
        let target = ((candidate_cell_count as f32) * tier_prune_floor).round() as usize;
        if target >= 8 && target <= max_foliar_cards {
            keep_probability = (target as f32) / (candidate_cell_count as f32);
        }
    }

    let keep_count = ((cards.len() as f32) * keep_probability)
        .floor()
        .clamp(1.0, max_foliar_cards as f32) as usize;
    keep_probability = if cards.is_empty() {
        1.0
    } else {
        (keep_count as f32 / cards.len() as f32).clamp(1e-4, 1.0)
    };

    cards.sort_unstable_by(|a, b| {
        let wa = f64::from(0.42 + 1.25 * a.radial_depth * a.radial_depth);
        let wb = f64::from(0.42 + 1.25 * b.radial_depth * b.radial_depth);
        let ua = (((a.stochastic_hash >> 11) as f64) * (1.0 / 9007199254740992.0)).max(1e-12);
        let ub = (((b.stochastic_hash >> 11) as f64) * (1.0 / 9007199254740992.0)).max(1e-12);
        let ka = -ua.ln() / wa;
        let kb = -ub.ln() / wb;
        ka.total_cmp(&kb).then_with(|| a.cell_coord.cmp(&b.cell_coord))
    });

    let pruned_foliar_count = cards.len().saturating_sub(keep_count);
    cards.truncate(keep_count);

    let inv_sqrt_p = (1.0 / keep_probability.sqrt()).max(1.0);
    let optical_cover_val = (inv_sqrt_p / spec.card_alpha_coverage.sqrt()).clamp(1.0, MAX_FOLIAGE_COVER);
    for card in &mut cards {
        card.optical_cover = optical_cover_val;
    }

    // Calibrate surviving card area scale via bisection so projected silhouette matches LOD0 <= 2%.
    let mut rast = OrthoSilhouette::new(lod0_rast.min, lod0_rast.max);
    let eval_scale = |gamma: f32, rast_buf: &mut OrthoSilhouette| -> f32 {
        rast_buf.clear();
        for tri in &woody_mesh.triangles {
            rast_buf.rasterize_triangle(
                woody_mesh.positions[tri[0] as usize],
                woody_mesh.positions[tri[1] as usize],
                woody_mesh.positions[tri[2] as usize],
            );
        }
        for card in &cards {
            let [p0, p1, p2, p3] = card_quad_corners(card, gamma, lod0_rast.min, lod0_rast.max);
            rast_buf.rasterize_triangle(p0, p1, p2);
            rast_buf.rasterize_triangle(p0, p2, p3);
        }
        rast_buf.mean_coverage()
    };

    let mut lo_g = 0.02f32;
    let mut hi_g = (inv_sqrt_p * 4.0).clamp(3.0, 12.0);
    let cov_lo = eval_scale(lo_g, &mut rast);
    let cov_hi = eval_scale(hi_g, &mut rast);
    let calibrated_gamma = if source.lod0_cov <= 1e-6 || cards.is_empty() {
        inv_sqrt_p
    } else if cov_hi <= source.lod0_cov {
        hi_g
    } else if cov_lo >= source.lod0_cov {
        lo_g
    } else {
        for _ in 0..14 {
            let mid = 0.5 * (lo_g + hi_g);
            let cov_mid = eval_scale(mid, &mut rast);
            if cov_mid < source.lod0_cov {
                lo_g = mid;
            } else {
                hi_g = mid;
            }
        }
        0.5 * (lo_g + hi_g)
    };

    let tier_cov = eval_scale(calibrated_gamma, &mut rast);
    let cov_err = coverage_relative_error(source.lod0_cov, tier_cov);
    let trans_err = (tier_cov - source.lod0_cov).abs();

    if woody_mesh.positions.is_empty() {
        woody_mesh.min = [f32::INFINITY; 3];
        woody_mesh.max = [f32::NEG_INFINITY; 3];
    }
    append_cards_to_lod_mesh(
        &mut woody_mesh,
        &cards,
        calibrated_gamma,
        optical_cover_val,
        lod0_rast.min,
        lod0_rast.max,
    );
    if woody_mesh.positions.is_empty() {
        woody_mesh.min = [0.0; 3];
        woody_mesh.max = [0.0; 3];
    }
    let uv_ok = verify_uv_quadrants_preserved(&woody_mesh);
    let (mean_cover, max_cover) = cover_stats(&woody_mesh.cover);

    Ok(FoliageAggregateLod {
        lod_index,
        cell_size_m,
        instanced_only: false,
        effective_triangle_count: woody_mesh.triangles.len(),
        effective_vertex_count: woody_mesh.positions.len(),
        card_cluster_count: cards.len(),
        woody_component_count: source.woody_comps,
        foliar_component_count: source.foliar_comps,
        surviving_foliar_count: cards.len(),
        pruned_foliar_count,
        stochastic_keep_probability: keep_probability,
        area_inflation_factor: calibrated_gamma * calibrated_gamma,
        mean_vertex_cover: mean_cover,
        max_vertex_cover: max_cover,
        lod0_silhouette_coverage: source.lod0_cov,
        tier_silhouette_coverage: tier_cov,
        silhouette_coverage_error: cov_err,
        silhouette_transmittance_error: trans_err,
        uv_quadrants_preserved: uv_ok,
        mesh: Some(woody_mesh),
    })
}

fn accumulate_cell(
    map: &mut HashMap<SpatialCellKey, CellAccum>,
    key: SpatialCellKey,
    cell_coord: [i32; 3],
    wc: [f32; 3],
    wn: [f32; 3],
    wtu: [f32; 3],
    wtv: [f32; 3],
    hu: f32,
    hv: f32,
    weight: f64,
    avg_color: [f32; 4],
    seed: u64,
) {
    match map.get_mut(&key) {
        Some(acc) => {
            acc.weight_sum += weight;
            for a in 0..3 {
                acc.pos_sum[a] += f64::from(wc[a]) * weight;
                acc.span_min[a] = acc.span_min[a].min(wc[a]);
                acc.span_max[a] = acc.span_max[a].max(wc[a]);
            }
            let dot_ref = wn[0] * acc.ref_normal[0]
                + wn[1] * acc.ref_normal[1]
                + wn[2] * acc.ref_normal[2];
            let sgn = if dot_ref >= 0.0 { 1.0 } else { -1.0 };
            for a in 0..3 {
                acc.normal_sum[a] += f64::from(wn[a] * sgn) * weight;
                acc.tu_sum[a] += f64::from(wtu[a]) * weight;
                acc.tv_sum[a] += f64::from(wtv[a]) * weight;
            }
            acc.max_half_u = acc.max_half_u.max(hu);
            acc.max_half_v = acc.max_half_v.max(hv);
            for c in 0..4 {
                acc.color_sum[c] += f64::from(avg_color[c]) * weight;
            }
            acc.comp_count = acc.comp_count.saturating_add(1);
        }
        None => {
            let h = splitmix64(
                seed ^ (u64::from(key.ix as u32) << 42)
                    ^ (u64::from(key.iy as u32) << 21)
                    ^ u64::from(key.iz as u32)
                    ^ u64::from(key.material_slot),
            );
            map.insert(
                key,
                CellAccum {
                    cell_coord,
                    material_slot: key.material_slot,
                    weight_sum: weight,
                    pos_sum: [
                        f64::from(wc[0]) * weight,
                        f64::from(wc[1]) * weight,
                        f64::from(wc[2]) * weight,
                    ],
                    normal_sum: [
                        f64::from(wn[0]) * weight,
                        f64::from(wn[1]) * weight,
                        f64::from(wn[2]) * weight,
                    ],
                    tu_sum: [
                        f64::from(wtu[0]) * weight,
                        f64::from(wtu[1]) * weight,
                        f64::from(wtu[2]) * weight,
                    ],
                    tv_sum: [
                        f64::from(wtv[0]) * weight,
                        f64::from(wtv[1]) * weight,
                        f64::from(wtv[2]) * weight,
                    ],
                    ref_normal: wn,
                    span_min: wc,
                    span_max: wc,
                    max_half_u: hu,
                    max_half_v: hv,
                    color_sum: [
                        f64::from(avg_color[0]) * weight,
                        f64::from(avg_color[1]) * weight,
                        f64::from(avg_color[2]) * weight,
                        f64::from(avg_color[3]) * weight,
                    ],
                    comp_count: 1,
                    hash_key: h,
                },
            );
        }
    }
}

fn card_quad_corners(
    card: &FoliageCardCluster,
    gamma: f32,
    clamp_min: [f32; 3],
    clamp_max: [f32; 3],
) -> [[f32; 3]; 4] {
    let hu = (card.half_extent_u * gamma).max(1e-3);
    let hv = (card.half_extent_v * gamma).max(1e-3);
    let c = card.centroid;
    let u = card.tangent_u;
    let v = card.tangent_v;
    let offsets = [
        [-hu, -hv],
        [hu, -hv],
        [hu, hv],
        [-hu, hv],
    ];
    offsets.map(|[ou, ov]| {
        [
            (c[0] + u[0] * ou + v[0] * ov).clamp(clamp_min[0], clamp_max[0]),
            (c[1] + u[1] * ou + v[1] * ov).clamp(clamp_min[1], clamp_max[1]),
            (c[2] + u[2] * ou + v[2] * ov).clamp(clamp_min[2], clamp_max[2]),
        ]
    })
}

fn append_cards_to_lod_mesh(
    out: &mut FoliageLodMesh,
    cards: &[FoliageCardCluster],
    gamma: f32,
    cover_value: f32,
    clamp_min: [f32; 3],
    clamp_max: [f32; 3],
) {
    let quad_uvs = [[0.0f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let clamped_cover = cover_value.clamp(0.0, MAX_FOLIAGE_COVER);
    for card in cards {
        let corners = card_quad_corners(card, gamma, clamp_min, clamp_max);
        let base = out.positions.len() as u32;
        for (corner, &uv) in corners.iter().zip(quad_uvs.iter()) {
            for a in 0..3 {
                out.min[a] = out.min[a].min(corner[a]);
                out.max[a] = out.max[a].max(corner[a]);
            }
            out.positions.push(*corner);
            out.normals.push(card.normal);
            out.uv0.push(uv);
            out.cover.push(clamped_cover);
            out.colors.push(card.average_color);
        }
        out.triangles.push([base, base + 1, base + 2]);
        out.triangles.push([base, base + 2, base + 3]);
        out.triangle_classes.push(OrganComponentClass::FoliarCard);
        out.triangle_classes.push(OrganComponentClass::FoliarCard);
    }
}

fn cluster_woody_stems(
    assembly: &OrganInstanceAssembly,
    extracted: &[ExtractedArchetype],
    base_cell_m: f32,
    stem_budget_tris: usize,
    budget: &mut ProductionBudget<'_>,
) -> Result<FoliageLodMesh, String> {
    let has_woody = extracted.iter().any(|e| e.woody_count > 0);
    if !has_woody || stem_budget_tris < 2 {
        return Ok(FoliageLodMesh {
            positions: Vec::new(),
            normals: Vec::new(),
            uv0: Vec::new(),
            cover: Vec::new(),
            colors: Vec::new(),
            triangles: Vec::new(),
            triangle_classes: Vec::new(),
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
        });
    }

    let mut cell = base_cell_m;
    let mut last_stem: Option<FoliageLodMesh> = None;
    for _pass in 0..6 {
        let mut stem = FoliageLodMesh {
            positions: Vec::new(),
            normals: Vec::new(),
            uv0: Vec::new(),
            cover: Vec::new(),
            colors: Vec::new(),
            triangles: Vec::new(),
            triangle_classes: Vec::new(),
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
        };
        let inv_cell = cell.recip();
        let mut vert_map: HashMap<VertexClusterKey, usize> = HashMap::new();
        let mut vert_counts: Vec<u32> = Vec::new();
        let mut pos_acc: Vec<[f64; 3]> = Vec::new();
        let mut norm_acc: Vec<[f64; 3]> = Vec::new();
        let mut uv_acc: Vec<[f64; 2]> = Vec::new();
        let mut col_acc: Vec<[f64; 4]> = Vec::new();

        for (inst_idx, inst) in assembly.instances.iter().enumerate() {
            if inst_idx & 4095 == 0 {
                budget.checkpoint(1024).map_err(|e| e.to_string())?;
            }
            let arch = &assembly.archetypes[usize::from(inst.archetype_index)];
            let ext = &extracted[usize::from(inst.archetype_index)];
            if ext.woody_count == 0 {
                continue;
            }
            for comp in &ext.components {
                if comp.class != OrganComponentClass::WoodyStem {
                    continue;
                }
                for &ti in &comp.triangles {
                    if stem.triangles.len() >= stem_budget_tris.saturating_mul(4) {
                        break;
                    }
                    let tri = arch.mesh.triangles[ti as usize];
                    let mut remapped = [0u32; 3];
                    for (slot_k, &vi) in tri.iter().enumerate() {
                        let v_idx = vi as usize;
                        let wp = inst.transform_point(arch.mesh.positions[v_idx]);
                        let wn = normalize3(inst.rotate_vector(arch.normals[v_idx]));
                        let uv = arch.uv0[v_idx];
                        let col = arch.colors[v_idx];
                        let key = VertexClusterKey {
                            ix: (wp[0] * inv_cell).floor() as i32,
                            iy: (wp[1] * inv_cell).floor() as i32,
                            iz: (wp[2] * inv_cell).floor() as i32,
                            uv_quad: uv_quadrant(uv),
                            frame_oct: normal_octant(wn),
                            class_tag: 0,
                            material_slot: comp.material_slot,
                        };
                        let cid = *vert_map.entry(key).or_insert_with(|| {
                            let id = pos_acc.len();
                            pos_acc.push([0.0; 3]);
                            norm_acc.push([0.0; 3]);
                            uv_acc.push([0.0; 2]);
                            col_acc.push([0.0; 4]);
                            vert_counts.push(0);
                            id
                        });
                        for a in 0..3 {
                            pos_acc[cid][a] += f64::from(wp[a]);
                            norm_acc[cid][a] += f64::from(wn[a]);
                        }
                        uv_acc[cid][0] += f64::from(uv[0]);
                        uv_acc[cid][1] += f64::from(uv[1]);
                        for c in 0..4 {
                            col_acc[cid][c] += f64::from(col[c]);
                        }
                        vert_counts[cid] += 1;
                        remapped[slot_k] = cid as u32;
                    }
                    if remapped[0] != remapped[1]
                        && remapped[1] != remapped[2]
                        && remapped[2] != remapped[0]
                    {
                        stem.triangles.push(remapped);
                        stem.triangle_classes.push(OrganComponentClass::WoodyStem);
                    }
                }
            }
        }

        let nv = pos_acc.len();
        stem.positions.reserve(nv);
        stem.normals.reserve(nv);
        stem.uv0.reserve(nv);
        stem.cover = vec![1.0; nv];
        stem.colors.reserve(nv);
        for i in 0..nv {
            let inv = f64::from(vert_counts[i].max(1)).recip();
            let p = [
                (pos_acc[i][0] * inv) as f32,
                (pos_acc[i][1] * inv) as f32,
                (pos_acc[i][2] * inv) as f32,
            ];
            for a in 0..3 {
                stem.min[a] = stem.min[a].min(p[a]);
                stem.max[a] = stem.max[a].max(p[a]);
            }
            stem.positions.push(p);
            stem.normals.push(normalize3([
                norm_acc[i][0] as f32,
                norm_acc[i][1] as f32,
                norm_acc[i][2] as f32,
            ]));
            stem.uv0
                .push([(uv_acc[i][0] * inv) as f32, (uv_acc[i][1] * inv) as f32]);
            stem.colors.push([
                (col_acc[i][0] * inv) as f32,
                (col_acc[i][1] * inv) as f32,
                (col_acc[i][2] * inv) as f32,
                (col_acc[i][3] * inv) as f32,
            ]);
        }

        filter_degenerate_and_compact(&mut stem);
        if stem.triangles.len() <= stem_budget_tris {
            return Ok(stem);
        }
        last_stem = Some(stem);
        cell *= 2.0;
    }

    if let Some(mut stem) = last_stem {
        stem.triangles.truncate(stem_budget_tris);
        stem.triangle_classes.truncate(stem_budget_tris);
        filter_degenerate_and_compact(&mut stem);
        return Ok(stem);
    }

    Ok(FoliageLodMesh {
        positions: Vec::new(),
        normals: Vec::new(),
        uv0: Vec::new(),
        cover: Vec::new(),
        colors: Vec::new(),
        triangles: Vec::new(),
        triangle_classes: Vec::new(),
        min: [0.0; 3],
        max: [0.0; 3],
    })
}

fn realize_bounded_mesh(
    assembly: &OrganInstanceAssembly,
    extracted: &[ExtractedArchetype],
    cap: usize,
) -> Result<FoliageLodMesh, String> {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uv0 = Vec::new();
    let mut colors = Vec::new();
    let mut triangles = Vec::new();
    let mut tri_classes = Vec::new();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];

    for inst in &assembly.instances {
        let a_idx = usize::from(inst.archetype_index);
        let arch = &assembly.archetypes[a_idx];
        let ext = &extracted[a_idx];
        if triangles.len() + arch.mesh.triangles.len() > cap {
            return Err("Fine tier realization exceeds bounded triangle cap".into());
        }
        let base = positions.len() as u32;
        for (vi, &lp) in arch.mesh.positions.iter().enumerate() {
            let wp = inst.transform_point(lp);
            for a in 0..3 {
                min[a] = min[a].min(wp[a]);
                max[a] = max[a].max(wp[a]);
            }
            positions.push(wp);
            normals.push(normalize3(inst.rotate_vector(arch.normals[vi])));
            uv0.push(arch.uv0[vi]);
            colors.push(arch.colors[vi]);
        }
        for (ti, &tri) in arch.mesh.triangles.iter().enumerate() {
            triangles.push([base + tri[0], base + tri[1], base + tri[2]]);
            tri_classes.push(ext.tri_classes[ti]);
        }
    }
    let nv = positions.len();
    let mut mesh = FoliageLodMesh {
        positions,
        normals,
        uv0,
        cover: vec![1.0; nv],
        colors,
        triangles,
        triangle_classes: tri_classes,
        min,
        max,
    };
    sort_triangles_by_class(&mut mesh);
    Ok(mesh)
}

fn cluster_lod_mesh_vertices(
    src: &FoliageLodMesh,
    cell_size_m: f32,
) -> Result<FoliageLodMesh, String> {
    let mesh = Mesh {
        positions: src.positions.clone(),
        triangles: src.triangles.clone(),
        min: src.min,
        max: src.max,
    };
    cluster_mesh_vertices_with_uv_quadrants(
        &mesh,
        &src.normals,
        &src.uv0,
        &src.colors,
        &src.triangle_classes,
        cell_size_m,
    )
}

fn cluster_mesh_vertices_with_uv_quadrants(
    mesh: &Mesh,
    normals: &[[f32; 3]],
    uv0: &[[f32; 2]],
    colors: &[[f32; 4]],
    tri_classes: &[OrganComponentClass],
    cell_size_m: f32,
) -> Result<FoliageLodMesh, String> {
    let inv_cell = cell_size_m.recip();
    let mut vert_map: HashMap<VertexClusterKey, usize> = HashMap::new();
    let mut vert_counts: Vec<u32> = Vec::new();
    let mut pos_acc: Vec<[f64; 3]> = Vec::new();
    let mut norm_acc: Vec<[f64; 3]> = Vec::new();
    let mut uv_acc: Vec<[f64; 2]> = Vec::new();
    let mut col_acc: Vec<[f64; 4]> = Vec::new();
    let mut triangles = Vec::with_capacity(mesh.triangles.len());
    let mut classes = Vec::with_capacity(mesh.triangles.len());

    for (ti, tri) in mesh.triangles.iter().enumerate() {
        let class = tri_classes
            .get(ti)
            .copied()
            .unwrap_or(OrganComponentClass::FoliarCard);
        let class_tag = u8::from(class == OrganComponentClass::FoliarCard);
        let mut out_tri = [0u32; 3];
        for (k, &vi) in tri.iter().enumerate() {
            let idx = vi as usize;
            let p = mesh.positions[idx];
            let n = normals[idx];
            let uv = uv0[idx];
            let col = colors[idx];
            let key = VertexClusterKey {
                ix: (p[0] * inv_cell).floor() as i32,
                iy: (p[1] * inv_cell).floor() as i32,
                iz: (p[2] * inv_cell).floor() as i32,
                uv_quad: uv_quadrant(uv),
                frame_oct: normal_octant(n),
                class_tag,
                material_slot: 0,
            };
            let cid = *vert_map.entry(key).or_insert_with(|| {
                let id = pos_acc.len();
                pos_acc.push([0.0; 3]);
                norm_acc.push([0.0; 3]);
                uv_acc.push([0.0; 2]);
                col_acc.push([0.0; 4]);
                vert_counts.push(0);
                id
            });
            for a in 0..3 {
                pos_acc[cid][a] += f64::from(p[a]);
                norm_acc[cid][a] += f64::from(n[a]);
            }
            uv_acc[cid][0] += f64::from(uv[0]);
            uv_acc[cid][1] += f64::from(uv[1]);
            for c in 0..4 {
                col_acc[cid][c] += f64::from(col[c]);
            }
            vert_counts[cid] += 1;
            out_tri[k] = cid as u32;
        }
        if out_tri[0] != out_tri[1] && out_tri[1] != out_tri[2] && out_tri[2] != out_tri[0] {
            triangles.push(out_tri);
            classes.push(class);
        }
    }

    let nv = pos_acc.len();
    let mut out = FoliageLodMesh {
        positions: Vec::with_capacity(nv),
        normals: Vec::with_capacity(nv),
        uv0: Vec::with_capacity(nv),
        cover: vec![1.0; nv],
        colors: Vec::with_capacity(nv),
        triangles,
        triangle_classes: classes,
        min: [f32::INFINITY; 3],
        max: [f32::NEG_INFINITY; 3],
    };
    for i in 0..nv {
        let inv = f64::from(vert_counts[i].max(1)).recip();
        let p = [
            (pos_acc[i][0] * inv) as f32,
            (pos_acc[i][1] * inv) as f32,
            (pos_acc[i][2] * inv) as f32,
        ];
        for a in 0..3 {
            out.min[a] = out.min[a].min(p[a]);
            out.max[a] = out.max[a].max(p[a]);
        }
        out.positions.push(p);
        out.normals.push(normalize3([
            norm_acc[i][0] as f32,
            norm_acc[i][1] as f32,
            norm_acc[i][2] as f32,
        ]));
        out.uv0
            .push([(uv_acc[i][0] * inv) as f32, (uv_acc[i][1] * inv) as f32]);
        out.colors.push([
            (col_acc[i][0] * inv) as f32,
            (col_acc[i][1] * inv) as f32,
            (col_acc[i][2] * inv) as f32,
            (col_acc[i][3] * inv) as f32,
        ]);
    }
    filter_degenerate_and_compact(&mut out);
    sort_triangles_by_class(&mut out);
    Ok(out)
}

fn filter_degenerate_and_compact(mesh: &mut FoliageLodMesh) {
    let mut keep_tris = Vec::with_capacity(mesh.triangles.len());
    let mut keep_classes = Vec::with_capacity(mesh.triangle_classes.len());
    for (ti, &tri) in mesh.triangles.iter().enumerate() {
        let [a, b, c] = tri.map(|i| mesh.positions[i as usize]);
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let area_sq = cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2];
        if area_sq > 1e-16 && area_sq.is_finite() {
            keep_tris.push(tri);
            keep_classes.push(
                mesh.triangle_classes
                    .get(ti)
                    .copied()
                    .unwrap_or(OrganComponentClass::FoliarCard),
            );
        }
    }
    let mut used = vec![u32::MAX; mesh.positions.len()];
    let mut new_pos = Vec::new();
    let mut new_norm = Vec::new();
    let mut new_uv = Vec::new();
    let mut new_cov = Vec::new();
    let mut new_col = Vec::new();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];

    for tri in &mut keep_tris {
        for idx in tri.iter_mut() {
            let old = *idx as usize;
            if used[old] == u32::MAX {
                let ni = new_pos.len() as u32;
                let p = mesh.positions[old];
                for a in 0..3 {
                    min[a] = min[a].min(p[a]);
                    max[a] = max[a].max(p[a]);
                }
                new_pos.push(p);
                new_norm.push(mesh.normals[old]);
                new_uv.push(mesh.uv0[old]);
                new_cov.push(mesh.cover[old]);
                new_col.push(mesh.colors[old]);
                used[old] = ni;
            }
            *idx = used[old];
        }
    }
    if new_pos.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    mesh.positions = new_pos;
    mesh.normals = new_norm;
    mesh.uv0 = new_uv;
    mesh.cover = new_cov;
    mesh.colors = new_col;
    mesh.triangles = keep_tris;
    mesh.triangle_classes = keep_classes;
    mesh.min = min;
    mesh.max = max;
}

fn sort_triangles_by_class(mesh: &mut FoliageLodMesh) {
    let mut stem_tris = Vec::new();
    let mut foliar_tris = Vec::new();
    for (&tri, &cls) in mesh.triangles.iter().zip(mesh.triangle_classes.iter()) {
        match cls {
            OrganComponentClass::WoodyStem => stem_tris.push(tri),
            OrganComponentClass::FoliarCard => foliar_tris.push(tri),
        }
    }
    let stem_len = stem_tris.len();
    let foliar_len = foliar_tris.len();
    mesh.triangles.clear();
    mesh.triangles.extend(stem_tris);
    mesh.triangles.extend(foliar_tris);
    mesh.triangle_classes.clear();
    mesh.triangle_classes
        .resize(stem_len, OrganComponentClass::WoodyStem);
    mesh.triangle_classes
        .resize(stem_len + foliar_len, OrganComponentClass::FoliarCard);
}

pub fn verify_uv_quadrants_preserved(mesh: &FoliageLodMesh) -> bool {
    let mut foliar_tris = 0usize;
    let mut non_degenerate_uv = 0usize;
    let mut quad_mask = 0u8;
    for (&tri, &cls) in mesh.triangles.iter().zip(mesh.triangle_classes.iter()) {
        if cls != OrganComponentClass::FoliarCard {
            continue;
        }
        foliar_tris += 1;
        let u0 = mesh.uv0[tri[0] as usize];
        let u1 = mesh.uv0[tri[1] as usize];
        let u2 = mesh.uv0[tri[2] as usize];
        let uv_cross = (u1[0] - u0[0]) * (u2[1] - u0[1]) - (u1[1] - u0[1]) * (u2[0] - u0[0]);
        if uv_cross.abs() > 1e-5 {
            non_degenerate_uv += 1;
        }
        quad_mask |= 1u8 << uv_quadrant(u0);
        quad_mask |= 1u8 << uv_quadrant(u1);
        quad_mask |= 1u8 << uv_quadrant(u2);
    }
    foliar_tris == 0 || (non_degenerate_uv == foliar_tris && quad_mask.count_ones() >= 2)
}

#[inline]
pub fn uv_quadrant(uv: [f32; 2]) -> u8 {
    let u = if uv[0] < 0.0 || uv[0] > 1.0 {
        let f = uv[0] - uv[0].floor();
        if f == 0.0 && uv[0] > 0.0 {
            1.0
        } else {
            f
        }
    } else {
        uv[0]
    };
    let v = if uv[1] < 0.0 || uv[1] > 1.0 {
        let f = uv[1] - uv[1].floor();
        if f == 0.0 && uv[1] > 0.0 {
            1.0
        } else {
            f
        }
    } else {
        uv[1]
    };
    u8::from(u >= 0.5) | (u8::from(v >= 0.5) << 1)
}

#[inline]
fn normal_octant(n: [f32; 3]) -> u8 {
    u8::from(n[0] >= 0.0) | (u8::from(n[1] >= 0.0) << 1) | (u8::from(n[2] >= 0.0) << 2)
}

#[inline]
fn normalize_rotor(r: [f32; 4]) -> [f32; 4] {
    let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
    if n > 1e-6 && n.is_finite() {
        [r[0] / n, r[1] / n, r[2] / n, r[3] / n]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

#[inline]
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 1e-7 && n.is_finite() {
        [v[0] / n, v[1] / n, v[2] / n]
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[inline]
fn build_tangent_frame(n: [f32; 3], hint: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let n = normalize3(n);
    let dot_hn = hint[0] * n[0] + hint[1] * n[1] + hint[2] * n[2];
    let proj = [
        hint[0] - dot_hn * n[0],
        hint[1] - dot_hn * n[1],
        hint[2] - dot_hn * n[2],
    ];
    let tu = if proj[0] * proj[0] + proj[1] * proj[1] + proj[2] * proj[2] > 1e-6 {
        normalize3(proj)
    } else {
        let fallback = if n[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let d = fallback[0] * n[0] + fallback[1] * n[1] + fallback[2] * n[2];
        normalize3([
            fallback[0] - d * n[0],
            fallback[1] - d * n[1],
            fallback[2] - d * n[2],
        ])
    };
    let tv = [
        n[1] * tu[2] - n[2] * tu[1],
        n[2] * tu[0] - n[0] * tu[2],
        n[0] * tu[1] - n[1] * tu[0],
    ];
    (tu, normalize3(tv))
}

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
fn uf_find(parent: &mut [u32], mut x: u32) -> u32 {
    while parent[x as usize] != x {
        let p = parent[x as usize];
        parent[x as usize] = parent[p as usize];
        x = p;
    }
    x
}

#[inline]
fn uf_union(parent: &mut [u32], a: u32, b: u32) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        parent[rb as usize] = ra;
    }
}

fn resolve_tri_material_slots(
    tri_count: usize,
    materials: &[MaterialRecord],
    submeshes: &[SubmeshRange],
) -> Vec<u16> {
    let mut slots = vec![0u16; tri_count];
    for range in submeshes {
        let start = (range.first_index / 3) as usize;
        let end = start.saturating_add((range.index_count / 3) as usize).min(tri_count);
        let mat_idx = materials
            .iter()
            .position(|m| m.id == range.material_id)
            .unwrap_or(0) as u16;
        if start < end {
            slots[start..end].fill(mat_idx);
        }
    }
    slots
}

fn bbox_corners(min: [f32; 3], max: [f32; 3]) -> [[f32; 3]; 8] {
    [
        [min[0], min[1], min[2]],
        [max[0], min[1], min[2]],
        [max[0], max[1], min[2]],
        [min[0], max[1], min[2]],
        [min[0], min[1], max[2]],
        [max[0], min[1], max[2]],
        [max[0], max[1], max[2]],
        [min[0], max[1], max[2]],
    ]
}

fn crown_sphere(min: [f32; 3], max: [f32; 3]) -> Result<([f32; 3], f32), String> {
    if min.iter().chain(max.iter()).any(|v| !v.is_finite()) {
        return Err("Canopy bounding box is non-finite".into());
    }
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let dx = (max[0] - center[0]).abs();
    let dy = (max[1] - center[1]).abs();
    let dz = (max[2] - center[2]).abs();
    let r = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-3);
    Ok((center, r))
}

fn padded_raster_bounds(min: [f32; 3], max: [f32; 3], max_cell: f32) -> ([f32; 3], [f32; 3]) {
    let mut rmin = [0.0f32; 3];
    let mut rmax = [0.0f32; 3];
    for a in 0..3 {
        let span = (max[a] - min[a]).abs().max(0.1);
        let pad = (0.12 * span).max(2.0 * max_cell);
        rmin[a] = min[a] - pad;
        rmax[a] = max[a] + pad;
    }
    (rmin, rmax)
}

#[inline]
fn coverage_relative_error(reference: f32, candidate: f32) -> f32 {
    if reference <= 1e-6 {
        candidate.abs()
    } else {
        (candidate - reference).abs() / reference
    }
}

fn cover_stats(cover: &[f32]) -> (f32, f32) {
    if cover.is_empty() {
        return (1.0, 1.0);
    }
    let mut sum = 0.0f64;
    let mut max_c = 0.0f32;
    for &c in cover {
        sum += f64::from(c);
        max_c = max_c.max(c);
    }
    ((sum / cover.len() as f64) as f32, max_c)
}

fn compute_vertex_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    let mut acc = vec![[0.0f64; 3]; mesh.positions.len()];
    for tri in &mesh.triangles {
        let [p0, p1, p2] = tri.map(|i| mesh.positions[i as usize]);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let cr = [
            f64::from(e1[1] * e2[2] - e1[2] * e2[1]),
            f64::from(e1[2] * e2[0] - e1[0] * e2[2]),
            f64::from(e1[0] * e2[1] - e1[1] * e2[0]),
        ];
        for &vi in tri {
            for a in 0..3 {
                acc[vi as usize][a] += cr[a];
            }
        }
    }
    acc.into_iter()
        .map(|n| normalize3([n[0] as f32, n[1] as f32, n[2] as f32]))
        .collect()
}

fn synthesize_planar_uv0(mesh: &Mesh) -> Vec<[f32; 2]> {
    let sx = (mesh.max[0] - mesh.min[0]).max(1e-4);
    let sy = (mesh.max[1] - mesh.min[1]).max(1e-4);
    mesh.positions
        .iter()
        .map(|p| {
            [
                ((p[0] - mesh.min[0]) / sx).clamp(0.0, 1.0),
                ((p[1] - mesh.min[1]) / sy).clamp(0.0, 1.0),
            ]
        })
        .collect()
}

pub(super) fn cluster_foliage_aggregate_lods_impl(
    host: &mut AssetHost<'_>,
    args: &Args,
) -> Result<Value, String> {
    fields(
        args,
        &[
            "mesh",
            "source_10d",
            "archetypes",
            "instances",
            "entity_iri",
            "cell_sizes_m",
            "seal_lod",
            "lod5_max_triangles",
            "seed",
            "card_alpha_coverage",
            "emit_lod_meshes",
        ],
    )?;

    let seal_lod = match args.get("seal_lod") {
        Some(v) => {
            let tier = integer(v, "seal_lod")?;
            if tier >= FOLIAGE_LOD_COUNT {
                return Err("seal_lod must be in 0..=5".into());
            }
            tier
        }
        None => 5,
    };
    let lod5_cap = count(args, "lod5_max_triangles", MAX_FOLIAGE_LOD5_TRIANGLES, MAX_FOLIAGE_LOD5_TRIANGLES)?;
    let seed = match args.get("seed") {
        Some(Value::U64(s)) => *s,
        Some(Value::I64(s)) => u64::try_from(*s).map_err(|_| "seed must be non-negative")?,
        Some(_) => return Err("seed must be an integer".into()),
        None => DEFAULT_SEED,
    };
    let card_alpha = number(args, "card_alpha_coverage", 1.0)? as f32;
    let emit_all = boolean(args, "emit_lod_meshes", false)?;

    let mut cell_sizes = DEFAULT_FOLIAGE_LOD_CELL_SIZES_M;
    if let Some(sizes_val) = args.get("cell_sizes_m") {
        let arr = vector::<FOLIAGE_LOD_COUNT>(sizes_val)?;
        for (dst, src) in cell_sizes.iter_mut().zip(arr.iter()) {
            *dst = *src as f32;
        }
    }
    let mut tier_caps = DEFAULT_TIER_TRIANGLE_CAPS;
    tier_caps[5] = lod5_cap;

    let ring_limit = host.limits.resource_bytes.min(MAX_10D_RING_BYTES);
    let scratch_limit = host
        .limits
        .total_resource_bytes
        .min(MAX_FOLIAGE_SCRATCH_BYTES);
    let spec = FoliageLodSpec {
        cell_sizes_m: cell_sizes,
        tier_triangle_caps: tier_caps,
        materialize_instanced_fine_cap: 48_000,
        seed,
        card_alpha_coverage: card_alpha,
        byte_budget: scratch_limit,
    };

    let cancel = Cancellation::new();
    let (result, root_iri, stem_donor, foliar_donor) = if let Some(mesh_handle) = args.get("mesh") {
        if args.contains_key("source_10d") || args.contains_key("archetypes") || args.contains_key("instances") {
            return Err("Supply either mesh, source_10d, or archetypes+instances".into());
        }
        let att = source_mesh(host, mesh_handle)?;
        let tri_count = att.surface.mesh.triangles.len();
        host.charge(tri_count * 40 + 4096, tri_count * 128 + 131_072)?;
        let att = source_mesh(host, mesh_handle)?;
        let (stem_d, foliar_d) = extract_flora_material_donors(&att.surface.materials, None);
        let res = FoliageAggregateLodBuilder::build_from_mesh(
            &att.surface.mesh,
            att.surface.normals.as_deref(),
            att.surface.texture_coordinates_0.as_deref(),
            None,
            &att.surface.materials,
            &att.surface.submeshes,
            &spec,
            &cancel,
        )?;
        let iri = match args.get("entity_iri") {
            Some(v) => text(v)?.to_owned(),
            None => format!("urn:qualia:botany:foliage-aggregate:{seed:016x}"),
        };
        (res, iri, stem_d, foliar_d)
    } else if let Some(source_handle) = args.get("source_10d") {
        if args.contains_key("instances") {
            return Err("instances cannot be combined with source_10d".into());
        }
        let src_bytes = encoded_resource(host, source_handle)?.clone();
        if src_bytes.kind != "10d" || src_bytes.bytes.len() > ring_limit {
            return Err("Foliage aggregate source_10d must be a bounded .10d resource".into());
        }
        let mut scratch = [ten::TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut records = scratch;
        let view = TypedPayloadResolver::new(&src_bytes.bytes, &[], &mut scratch, &mut records)
            .map_err(|e| e.to_string())?;
        let has_inst = view.payloads_of_kind(FIELD_KIND_INSTANCE_BATCH).next().is_some()
            || view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).next().is_some();

        if has_inst {
            let archetypes_val = required(args, "archetypes")?;
            let assembly = decode_assembly_from_10d_and_args(host, &src_bytes.bytes, archetypes_val, ring_limit)?;
            let eff_tris = assembly.instances.len() * 8;
            host.charge(
                assembly.instances.len() * 64 + eff_tris * 6,
                assembly.instances.len() * 48 + 4 * 1024 * 1024,
            )?;
            let iri = match args.get("entity_iri") {
                Some(v) => text(v)?.to_owned(),
                None => assembly.root_entity_iri.clone(),
            };
            let (stem_d, foliar_d) = extract_assembly_material_donors(&assembly);
            let res = FoliageAggregateLodBuilder::build_from_assembly(&assembly, &spec, &cancel)?;
            (res, iri, stem_d, foliar_d)
        } else {
            let mesh_payload = view
                .section_payload(SectionType::QuantizedMesh)
                .ok_or("Static foliage source_10d requires QuantizedMesh")?;
            let (mesh_hdr, _) = ten::parse_mesh_header(mesh_payload).map_err(|e| format!("{e:?}"))?;
            let nt = mesh_hdr.triangle_count as usize;
            let nv = mesh_hdr.vertex_count as usize;
            if nt > MAX_DISCONNECTED_MESH_TRIANGLES {
                return Err("Static canopy .10d exceeds 400k triangle ceiling".into());
            }
            host.charge(nt * 48 + 4096, nt * 128 + nv * 48)?;
            let mesh = ten::decode_mesh_section(mesh_payload).map_err(|e| format!("{e:?}"))?;
            let mut uv0 = vec![[0.0f32; 2]; nv];
            let uv_opt = match ten::read_texture_coordinate_section_into(&src_bytes.bytes, nv, &mut uv0) {
                Ok(_) => Some(uv0),
                Err(_) => None,
            };
            let colors_opt = view
                .section_payload(SectionType::SurfaceReading)
                .and_then(decode_surface_reading);
            let (materials, submeshes) = read_materials(&src_bytes.bytes, nt)?;
            let (stem_d, foliar_d) = extract_flora_material_donors(&materials, None);
            let iri = match args.get("entity_iri") {
                Some(v) => text(v)?.to_owned(),
                None => format!("urn:qualia:botany:foliage-aggregate:{seed:016x}"),
            };
            let res = FoliageAggregateLodBuilder::build_from_mesh(
                &mesh,
                None,
                uv_opt.as_deref(),
                colors_opt.as_deref(),
                &materials,
                &submeshes,
                &spec,
                &cancel,
            )?;
            (res, iri, stem_d, foliar_d)
        }
    } else if let (Some(archetypes_val), Some(instances_val)) =
        (args.get("archetypes"), args.get("instances"))
    {
        let assembly = decode_assembly_from_args(host, archetypes_val, instances_val, ring_limit)?;
        host.charge(
            assembly.instances.len() * 64 + 8192,
            assembly.instances.len() * 48 + 4 * 1024 * 1024,
        )?;
        let iri = match args.get("entity_iri") {
            Some(v) => text(v)?.to_owned(),
            None => assembly.root_entity_iri.clone(),
        };
        let (stem_d, foliar_d) = extract_assembly_material_donors(&assembly);
        let res = FoliageAggregateLodBuilder::build_from_assembly(&assembly, &spec, &cancel)?;
        (res, iri, stem_d, foliar_d)
    } else {
        return Err("Supply mesh, source_10d, or archetypes+instances".into());
    };

    let selected = &result.lods[seal_lod];
    let selected_mesh = selected.mesh.as_ref().ok_or_else(|| {
        format!("Selected seal_lod {seal_lod} remained instanced-only above direct materialization cap; select seal_lod 2..=5")
    })?;
    if selected_mesh.triangles.is_empty() || selected_mesh.positions.len() < 3 {
        return Err("Selected foliage aggregate LOD produced no geometry".into());
    }

    let sealed_10d = seal_foliage_lod_10d_with_donors(
        selected_mesh,
        selected.lod_index,
        selected.cell_size_m,
        &root_iri,
        ring_limit,
        stem_donor.as_ref(),
        foliar_donor.as_ref(),
    )?;
    let asset_sha256 = format!("{:x}", Sha256::digest(&sealed_10d));
    let asset_handle = host.admit_encoded("10d", sealed_10d)?;

    let lod5 = &result.lods[5];
    let lod5_mesh = lod5
        .mesh
        .as_ref()
        .ok_or("LOD5 aggregate mesh missing after tier build")?;
    let (p_bytes, n_bytes, uv_bytes, c_bytes, i_bytes) = encode_mesh_bin_streams(lod5_mesh);
    let lod5_positions_handle = host.admit_encoded("bin", p_bytes)?;
    let lod5_normals_handle = host.admit_encoded("bin", n_bytes)?;
    let lod5_uv0_handle = host.admit_encoded("bin", uv_bytes)?;
    let lod5_cover_handle = host.admit_encoded("bin", c_bytes)?;
    let lod5_indices_handle = host.admit_encoded("bin", i_bytes)?;

    let mut tier_records = Vec::with_capacity(FOLIAGE_LOD_COUNT);
    for tier in &result.lods {
        let mut rec = Args::from([
            ("lod_index".into(), Value::U64(u64::from(tier.lod_index))),
            ("cell_size_m".into(), Value::F64(f64::from(tier.cell_size_m))),
            ("instanced_only".into(), Value::Bool(tier.instanced_only)),
            (
                "effective_triangle_count".into(),
                Value::U64(tier.effective_triangle_count as u64),
            ),
            (
                "effective_vertex_count".into(),
                Value::U64(tier.effective_vertex_count as u64),
            ),
            (
                "card_cluster_count".into(),
                Value::U64(tier.card_cluster_count as u64),
            ),
            (
                "woody_component_count".into(),
                Value::U64(tier.woody_component_count as u64),
            ),
            (
                "foliar_component_count".into(),
                Value::U64(tier.foliar_component_count as u64),
            ),
            (
                "surviving_foliar_count".into(),
                Value::U64(tier.surviving_foliar_count as u64),
            ),
            (
                "pruned_foliar_count".into(),
                Value::U64(tier.pruned_foliar_count as u64),
            ),
            (
                "stochastic_keep_probability".into(),
                Value::F64(f64::from(tier.stochastic_keep_probability)),
            ),
            (
                "area_inflation_factor".into(),
                Value::F64(f64::from(tier.area_inflation_factor)),
            ),
            (
                "mean_vertex_cover".into(),
                Value::F64(f64::from(tier.mean_vertex_cover)),
            ),
            (
                "max_vertex_cover".into(),
                Value::F64(f64::from(tier.max_vertex_cover)),
            ),
            (
                "lod0_silhouette_coverage".into(),
                Value::F64(f64::from(tier.lod0_silhouette_coverage)),
            ),
            (
                "tier_silhouette_coverage".into(),
                Value::F64(f64::from(tier.tier_silhouette_coverage)),
            ),
            (
                "silhouette_coverage_error".into(),
                Value::F64(f64::from(tier.silhouette_coverage_error)),
            ),
            (
                "silhouette_transmittance_error".into(),
                Value::F64(f64::from(tier.silhouette_transmittance_error)),
            ),
            (
                "uv_quadrants_preserved".into(),
                Value::Bool(tier.uv_quadrants_preserved),
            ),
        ]);
        if emit_all {
            if let Some(m) = &tier.mesh {
                let (pb, nb, ub, cb, ib) = encode_mesh_bin_streams(m);
                rec.insert("positions_f32x3_le".into(), host.admit_encoded("bin", pb)?);
                rec.insert("normals_f32x3_le".into(), host.admit_encoded("bin", nb)?);
                rec.insert("uv0_f32x2_le".into(), host.admit_encoded("bin", ub)?);
                rec.insert("cover_f32_le".into(), host.admit_encoded("bin", cb)?);
                rec.insert("triangle_indices_u32_le".into(), host.admit_encoded("bin", ib)?);
            }
        }
        tier_records.push(Value::Record(rec));
    }

    Ok(Value::Record(Args::from([
        ("asset".into(), asset_handle),
        ("asset_sha256".into(), Value::String(asset_sha256)),
        ("holo_0x0306_sealed".into(), Value::Bool(true)),
        ("sealed_lod".into(), Value::U64(seal_lod as u64)),
        ("lod_tiers".into(), Value::List(tier_records)),
        (
            "lod5_triangle_count".into(),
            Value::U64(lod5_mesh.triangles.len() as u64),
        ),
        (
            "lod5_vertex_count".into(),
            Value::U64(lod5_mesh.positions.len() as u64),
        ),
        ("lod5_positions_f32x3_le".into(), lod5_positions_handle),
        ("lod5_normals_f32x3_le".into(), lod5_normals_handle),
        ("lod5_uv0_f32x2_le".into(), lod5_uv0_handle),
        ("lod5_cover_f32_le".into(), lod5_cover_handle),
        ("lod5_triangle_indices_u32_le".into(), lod5_indices_handle),
        (
            "source_instance_count".into(),
            Value::U64(result.source_instance_count as u64),
        ),
        (
            "source_component_count".into(),
            Value::U64(result.source_component_count as u64),
        ),
        (
            "source_effective_triangle_count".into(),
            Value::U64(result.source_effective_triangles as u64),
        ),
        (
            "peak_scratch_bytes".into(),
            Value::U64(result.peak_scratch_bytes as u64),
        ),
    ])))
}

fn material_has_any_texture(m: &MaterialRecord) -> bool {
    m.base_color_texture != [0u8; 32]
        || m.normal_texture != [0u8; 32]
        || m.metallic_roughness_texture != [0u8; 32]
        || m.occlusion_texture != [0u8; 32]
        || m.emissive_texture != [0u8; 32]
}

fn is_foliar_material(m: &MaterialRecord) -> bool {
    m.opacity_mode != OpacityMode::Opaque || m.wind_animated || m.double_sided
}

fn extract_flora_material_donors(
    materials: &[MaterialRecord],
    class_override: Option<OrganComponentClass>,
) -> (Option<MaterialRecord>, Option<MaterialRecord>) {
    if let Some(cls) = class_override {
        let donor = materials
            .iter()
            .find(|m| material_has_any_texture(m))
            .or_else(|| materials.first())
            .copied();
        return match cls {
            OrganComponentClass::WoodyStem => (donor, None),
            OrganComponentClass::FoliarCard => (None, donor),
        };
    }

    let mut stem = None;
    let mut foliar = None;
    for m in materials {
        if !material_has_any_texture(m) {
            continue;
        }
        if is_foliar_material(m) {
            if foliar.is_none() {
                foliar = Some(*m);
            }
        } else if stem.is_none() {
            stem = Some(*m);
        } else if foliar.is_none() {
            // Second textured opaque material in a dual-submesh tree is the leaf atlas
            foliar = Some(*m);
        }
    }
    // Single-material textured flora (e.g. root <species>.10d binding foliage-{albedo,normal,orm})
    // must preserve its leaf texture digests on the foliar submesh rather than zeroing to [0; 32]!
    if foliar.is_none() && materials.len() == 1 && stem.is_some() {
        foliar = stem;
    }
    (stem, foliar)
}

fn extract_assembly_material_donors(
    assembly: &OrganInstanceAssembly,
) -> (Option<MaterialRecord>, Option<MaterialRecord>) {
    let mut stem = None;
    let mut foliar = None;
    for arch in &assembly.archetypes {
        let (s, f) = extract_flora_material_donors(&arch.materials, arch.component_override);
        if stem.is_none() {
            stem = s;
        }
        if foliar.is_none() {
            foliar = f;
        }
    }
    (stem, foliar)
}

fn copy_donor_texture_slots(src: &MaterialRecord, dst: &mut MaterialRecord) {
    if src.base_color_texture != [0u8; 32] {
        dst.base_color_texture = src.base_color_texture;
    }
    if src.normal_texture != [0u8; 32] {
        dst.normal_texture = src.normal_texture;
        dst.normal_scale = src.normal_scale;
    }
    if src.metallic_roughness_texture != [0u8; 32] {
        dst.metallic_roughness_texture = src.metallic_roughness_texture;
    }
    if src.occlusion_texture != [0u8; 32] {
        dst.occlusion_texture = src.occlusion_texture;
        dst.occlusion_strength = src.occlusion_strength;
    }
    if src.emissive_texture != [0u8; 32] {
        dst.emissive_texture = src.emissive_texture;
    }
}

fn synthesize_orthogonal_tangents(normals: &[[f32; 3]]) -> Vec<[f32; 4]> {
    normals
        .iter()
        .map(|&n| {
            let ref_axis = if n[0].abs() < 0.85 {
                [1.0f32, 0.0, 0.0]
            } else {
                [0.0f32, 0.0, 1.0]
            };
            let dot = n[0] * ref_axis[0] + n[1] * ref_axis[1] + n[2] * ref_axis[2];
            let tx = ref_axis[0] - dot * n[0];
            let ty = ref_axis[1] - dot * n[1];
            let tz = ref_axis[2] - dot * n[2];
            let t = normalize3([tx, ty, tz]);
            [t[0], t[1], t[2], 1.0]
        })
        .collect()
}

#[allow(dead_code)]
pub fn seal_foliage_lod_10d(
    lod_mesh: &FoliageLodMesh,
    lod_index: u8,
    cell_size_m: f32,
    entity_iri: &str,
    limit: usize,
) -> Result<Vec<u8>, String> {
    seal_foliage_lod_10d_with_donors(lod_mesh, lod_index, cell_size_m, entity_iri, limit, None, None)
}

pub fn seal_foliage_lod_10d_with_donors(
    lod_mesh: &FoliageLodMesh,
    lod_index: u8,
    cell_size_m: f32,
    entity_iri: &str,
    limit: usize,
    stem_donor: Option<&MaterialRecord>,
    foliar_donor: Option<&MaterialRecord>,
) -> Result<Vec<u8>, String> {
    if lod_mesh.positions.len() < 3 || lod_mesh.triangles.is_empty() {
        return Err("Cannot seal empty foliage LOD mesh".into());
    }
    let sorted_storage: Option<FoliageLodMesh>;
    let needs_sort = lod_mesh
        .triangle_classes
        .windows(2)
        .any(|w| w[0] == OrganComponentClass::FoliarCard && w[1] == OrganComponentClass::WoodyStem);
    let ordered_mesh = if needs_sort {
        let mut copy = lod_mesh.clone();
        sort_triangles_by_class(&mut copy);
        sorted_storage = Some(copy);
        sorted_storage.as_ref().expect("sorted clone")
    } else {
        lod_mesh
    };
    let mesh = Mesh {
        positions: ordered_mesh.positions.clone(),
        triangles: ordered_mesh.triangles.clone(),
        min: ordered_mesh.min,
        max: ordered_mesh.max,
    };
    let normals_unit: Vec<[f32; 3]> = ordered_mesh.normals.iter().map(|&n| normalize3(n)).collect();
    let (materials, ranges) =
        build_foliage_materials_and_ranges_with_donors(ordered_mesh, stem_donor, foliar_donor);
    let needs_tangents = materials.iter().any(|m| m.normal_texture != [0u8; 32]);
    let tangents_opt = needs_tangents.then(|| synthesize_orthogonal_tangents(&normals_unit));

    let base_bytes = compile_mesh_to_10d_with_extras_and_frames(
        &mesh,
        &[],
        None,
        Compile10dExtras::default(),
        Some(&ordered_mesh.colors),
        Some(&normals_unit),
        tangents_opt.as_deref(),
    )
    .map_err(|e| format!("Foliage LOD10d base encode: {e:?}"))?;

    let uv_bytes = ten::attach_texture_coordinate_section(&base_bytes, &ordered_mesh.uv0)
        .map_err(|e| format!("Foliage LOD10d UV01 attach: {e:?}"))?;

    let mat_bytes = ten::attach_material_section(
        &uv_bytes,
        &materials,
        &ranges,
        (ordered_mesh.triangles.len() * 3) as u32,
    )
    .map_err(|e| format!("Foliage LOD10d MAT4 attach: {e:?}"))?;

    let [cx, cy, cz] = mesh.centroid();
    let upgraded = upgrade_legacy_10d_to_holographic_v2(
        &mat_bytes,
        entity_iri,
        1,
        [0.0, 3.0, 2.0, cx, cy, cz, 0.0, 1.0, 1.0, 0.5],
    )
    .map_err(|e| format!("Foliage LOD10d HOLO upgrade: {e:?}"))?;

    append_cdag_and_cover_field(
        &upgraded,
        ordered_mesh,
        &materials,
        &ranges,
        lod_index,
        cell_size_m,
        q_hash(entity_iri),
        limit,
    )
}

fn build_foliage_materials_and_ranges_with_donors(
    mesh: &FoliageLodMesh,
    stem_donor: Option<&MaterialRecord>,
    foliar_donor: Option<&MaterialRecord>,
) -> (Vec<MaterialRecord>, Vec<SubmeshRange>) {
    let mut id_stem = q_hash("urn:qualia:material:botanical:woody-stem");
    if id_stem == 0 {
        id_stem = 1;
    }
    let mut id_foliar = q_hash("urn:qualia:material:botanical:foliar-card");
    if id_foliar == 0 || id_foliar == id_stem {
        id_foliar = id_stem.wrapping_add(1).max(2);
    }

    let mut stem_mat = MaterialRecord {
        id: id_stem,
        opacity_mode: OpacityMode::Opaque,
        double_sided: false,
        wind_animated: false,
        multiply_vertex_color: true,
        base_color: [1.0, 1.0, 1.0, 1.0],
        roughness: 0.85,
        metallic: 0.0,
        ..MaterialRecord::legacy_default()
    };
    if let Some(src) = stem_donor {
        copy_donor_texture_slots(src, &mut stem_mat);
    }

    let mut foliar_mat = MaterialRecord {
        id: id_foliar,
        opacity_mode: OpacityMode::Mask,
        double_sided: true,
        wind_animated: true,
        multiply_vertex_color: true,
        alpha_cutoff: foliar_donor
            .filter(|d| d.opacity_mode == OpacityMode::Mask && d.alpha_cutoff > 0.01)
            .map(|d| d.alpha_cutoff)
            .unwrap_or(0.45),
        base_color: [1.0, 1.0, 1.0, 1.0],
        roughness: 0.58,
        metallic: 0.0,
        ..MaterialRecord::legacy_default()
    };
    if let Some(src) = foliar_donor {
        copy_donor_texture_slots(src, &mut foliar_mat);
    }

    let stem_tris = mesh
        .triangle_classes
        .iter()
        .filter(|&&c| c == OrganComponentClass::WoodyStem)
        .count();
    let foliar_tris = mesh.triangles.len().saturating_sub(stem_tris);

    let mut materials = Vec::with_capacity(2);
    let mut ranges = Vec::with_capacity(2);
    if stem_tris > 0 {
        materials.push(stem_mat);
        ranges.push(SubmeshRange {
            first_index: 0,
            index_count: (stem_tris * 3) as u32,
            material_id: id_stem,
            semantic_id: 0,
        });
    }
    if foliar_tris > 0 {
        materials.push(foliar_mat);
        ranges.push(SubmeshRange {
            first_index: (stem_tris * 3) as u32,
            index_count: (foliar_tris * 3) as u32,
            material_id: id_foliar,
            semantic_id: 0,
        });
    }
    materials.sort_by_key(|m| m.id);
    (materials, ranges)
}

fn append_cdag_and_cover_field(
    upgraded: &[u8],
    lod_mesh: &FoliageLodMesh,
    materials: &[MaterialRecord],
    ranges: &[SubmeshRange],
    lod_index: u8,
    cell_size_m: f32,
    root_q_hash: u64,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let header = Container10dHeader::parse(upgraded).map_err(|e| format!("{e:?}"))?;
    let descs = ten::parse_section_table(upgraded, &header).map_err(|e| format!("{e:?}"))?;
    let mut field_scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut out_fields = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let (identity, field_count) =
        decode_container_manifold_identity(upgraded, &header, &[], &mut field_scratch, &mut out_fields)
            .map_err(|e| format!("{e:?}"))?;
    if field_count >= MANIFOLD_IDENTITY_V2_MAX_FIELDS {
        return Err("MID2 field table full; cannot append cover scalar field".into());
    }

    let mut sidecar_payload = Vec::new();
    let mut other_sections: Vec<(SectionType, ten::AlignmentTier, u32, u32, &[u8])> = Vec::new();
    for d in descs {
        let st = d.typ().ok_or("Invalid section type in upgraded 10d")?;
        let tier = d.tier().ok_or("Invalid alignment tier in upgraded 10d")?;
        let start = d.byte_offset as usize;
        let end = start + d.byte_length as usize;
        let slice = &upgraded[start..end];
        if st == SectionType::FieldSidecar {
            sidecar_payload.extend_from_slice(slice);
        } else if st != SectionType::ManifoldIdentityV2 && st != SectionType::ClusterDag {
            other_sections.push((st, tier, d.stride, d.element_count, slice));
        }
    }

    while sidecar_payload.len() % 4 != 0 {
        sidecar_payload.push(0);
    }
    let cover_offset = sidecar_payload.len();
    for &c in &lod_mesh.cover {
        sidecar_payload.extend_from_slice(&c.clamp(0.0, MAX_FOLIAGE_COVER).to_le_bytes());
    }
    let cover_len = lod_mesh.cover.len() * 4;
    let next_id = out_fields[..field_count]
        .iter()
        .map(|f| f.field_id)
        .max()
        .unwrap_or(0)
        + 1;
    let mut fields = out_fields[..field_count].to_vec();
    fields.push(TypedFieldRecord {
        field_id: next_id,
        kind: FIELD_KIND_SCALAR,
        flags: 0,
        unit_id: 0,
        payload_section_id: SectionType::FieldSidecar as u32,
        payload_offset: cover_offset as u64,
        payload_length: cover_len as u64,
    });
    let mid2_len = manifold_identity_v2_encoded_len(fields.len()).map_err(|e| format!("{e:?}"))?;
    let mut mid2_buf = vec![0u8; mid2_len];
    let mid2_written = encode_manifold_identity_v2(&identity, &fields, &mut mid2_buf)
        .map_err(|e| format!("{e:?}"))?;
    mid2_buf.truncate(mid2_written);

    let (cdag_nodes, total_m_verts, total_m_tris) =
        build_foliage_cdag_nodes(lod_mesh, materials, ranges, lod_index, cell_size_m, root_q_hash)?;
    let cdag_hdr = ClusterDagMiniHeader {
        max_lod_depth: u16::from(lod_index),
        group_count: 1,
        total_meshlet_vertices: total_m_verts,
        total_meshlet_triangles: total_m_tris,
        root_cluster_offset: 0,
        flags: 0,
        ..ClusterDagMiniHeader::default()
    };
    let cdag_len = cluster_dag_encoded_len(cdag_nodes.len()).ok_or("CDAG length overflow")?;
    let mut cdag_buf = vec![0u8; cdag_len];
    encode_cluster_dag_section(&cdag_hdr, &cdag_nodes, &mut cdag_buf).map_err(|e| e.to_string())?;
    let mut reread = vec![MeshletClusterNode::zeroed(); cdag_nodes.len()];
    let (admitted_hdr, n_nodes) =
        decode_cluster_dag_section(&cdag_buf, &mut reread).map_err(|e| e.to_string())?;
    if n_nodes != cdag_nodes.len() || admitted_hdr.total_meshlet_triangles != lod_mesh.triangles.len() as u32 {
        return Err("Foliage CDAG section failed deterministic native readback".into());
    }

    let mut inputs: Vec<ten::SectionInput<'_>> = other_sections
        .iter()
        .map(|&(section_type, alignment_tier, stride, element_count, payload)| ten::SectionInput {
            section_type,
            alignment_tier,
            stride,
            element_count,
            payload,
        })
        .collect();
    inputs.push(ten::SectionInput {
        section_type: SectionType::FieldSidecar,
        alignment_tier: ten::AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &sidecar_payload,
    });
    inputs.push(ten::SectionInput {
        section_type: SectionType::ManifoldIdentityV2,
        alignment_tier: ten::AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &mid2_buf,
    });
    inputs.push(ten::SectionInput {
        section_type: SectionType::ClusterDag,
        alignment_tier: ten::AlignmentTier::Page,
        stride: 0,
        element_count: 0,
        payload: &cdag_buf,
    });

    let needed = match ten::encode_container(&header, &inputs, &mut []) {
        Err(ten::SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
        Ok(size) => size,
        Err(e) => return Err(format!("{e:?}")),
    };
    if needed > limit {
        return Err("Sealed foliage .10d exceeds container byte limit".into());
    }
    let mut out = vec![0u8; needed];
    let written = ten::encode_container(&header, &inputs, &mut out).map_err(|e| format!("{e:?}"))?;
    out.truncate(written);
    ten::seal_whole_file_crc32c(&mut out);

    let (_, spatial) = SemanticModelBuilder::new(limit)
        .merge_10d(&out)
        .map_err(|e| format!("Sealed foliage semantic verification failed: {e}"))?;
    if spatial.is_none_or(|s| s.stratum_mask == 0) {
        return Err("Sealed foliage .10d missing HOLO/MSTR root".into());
    }
    let verified = verify_entity_10d(&out);
    if !verified.valid || !verified.crc32c_valid || !verified.reverse_lod_valid {
        return Err(format!(
            "Sealed foliage .10d failed entity verifier: {:?}",
            verified.violations
        ));
    }
    Ok(out)
}

fn build_foliage_cdag_nodes(
    mesh: &FoliageLodMesh,
    materials: &[MaterialRecord],
    ranges: &[SubmeshRange],
    lod_index: u8,
    cell_size_m: f32,
    root_q_hash: u64,
) -> Result<(Vec<MeshletClusterNode>, u32, u32), String> {
    let mut tri_slots = vec![0u8; mesh.triangles.len()];
    for r in ranges {
        let start = (r.first_index / 3) as usize;
        let end = start + (r.index_count / 3) as usize;
        let slot = materials
            .iter()
            .position(|m| m.id == r.material_id)
            .unwrap_or(0) as u8;
        let tri_slots_len = tri_slots.len();
        tri_slots[start..end.min(tri_slots_len)].fill(slot);
    }

    let v_cap = usize::from(MAX_MESHLET_VERTICES);
    let t_cap = usize::from(MAX_MESHLET_TRIANGLES);
    let mut nodes = Vec::new();
    let mut total_verts = 0u32;
    let mut total_tris = 0u32;

    let mut local_map: BTreeMap<u32, u16> = BTreeMap::new();
    let mut local_pos: Vec<[f32; 3]> = Vec::with_capacity(v_cap);
    let mut local_tris = 0u8;
    let mut active_slot = tri_slots.first().copied().unwrap_or(0);
    let subpart = (root_q_hash as u32).max(1);

    for (ti, &tri) in mesh.triangles.iter().enumerate() {
        let slot = tri_slots[ti];
        let new_verts = tri.iter().filter(|&&v| !local_map.contains_key(&v)).count();
        if local_tris > 0
            && (slot != active_slot || local_pos.len() + new_verts > v_cap || local_tris as usize == t_cap)
        {
            let sphere = enclosing_sphere(&local_pos).unwrap_or([0.0, 0.0, 0.0, 0.05]);
            nodes.push(MeshletClusterNode {
                bounding_sphere: sphere,
                parent_error_sphere: sphere,
                lod_error_self: cell_size_m,
                lod_error_parent: f32::INFINITY,
                lod_level: lod_index,
                vertex_count: local_pos.len() as u8,
                triangle_count: local_tris,
                material_slot: active_slot,
                child_group_first: u16::MAX,
                vertex_data_offset: total_verts,
                triangle_data_offset: total_tris * 3,
                semantic_subpart_id: subpart,
                ..MeshletClusterNode::zeroed()
            });
            total_verts += local_pos.len() as u32;
            total_tris += u32::from(local_tris);
            local_map.clear();
            local_pos.clear();
            local_tris = 0;
        }
        active_slot = slot;
        for &vi in &tri {
            if !local_map.contains_key(&vi) {
                let lid = local_pos.len() as u16;
                local_pos.push(mesh.positions[vi as usize]);
                local_map.insert(vi, lid);
            }
        }
        local_tris += 1;
    }

    if local_tris > 0 {
        let sphere = enclosing_sphere(&local_pos).unwrap_or([0.0, 0.0, 0.0, 0.05]);
        nodes.push(MeshletClusterNode {
            bounding_sphere: sphere,
            parent_error_sphere: sphere,
            lod_error_self: cell_size_m,
            lod_error_parent: f32::INFINITY,
            lod_level: lod_index,
            vertex_count: local_pos.len() as u8,
            triangle_count: local_tris,
            material_slot: active_slot,
            child_group_first: u16::MAX,
            vertex_data_offset: total_verts,
            triangle_data_offset: total_tris * 3,
            semantic_subpart_id: subpart,
            ..MeshletClusterNode::zeroed()
        });
        total_verts += local_pos.len() as u32;
        total_tris += u32::from(local_tris);
    }

    Ok((nodes, total_verts, total_tris))
}

fn encode_mesh_bin_streams(mesh: &FoliageLodMesh) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut pos = Vec::with_capacity(mesh.positions.len() * 12);
    let mut norm = Vec::with_capacity(mesh.normals.len() * 12);
    let mut uv = Vec::with_capacity(mesh.uv0.len() * 8);
    let mut cov = Vec::with_capacity(mesh.cover.len() * 4);
    let mut idx = Vec::with_capacity(mesh.triangles.len() * 12);
    for p in &mesh.positions {
        for v in p {
            pos.extend_from_slice(&v.to_le_bytes());
        }
    }
    for n in &mesh.normals {
        for v in n {
            norm.extend_from_slice(&v.to_le_bytes());
        }
    }
    for u in &mesh.uv0 {
        for v in u {
            uv.extend_from_slice(&v.to_le_bytes());
        }
    }
    for &c in &mesh.cover {
        cov.extend_from_slice(&c.to_le_bytes());
    }
    for tri in &mesh.triangles {
        for i in tri {
            idx.extend_from_slice(&i.to_le_bytes());
        }
    }
    (pos, norm, uv, cov, idx)
}

fn decode_assembly_from_10d_and_args(
    host: &AssetHost<'_>,
    bytes: &[u8],
    archetypes_val: &Value,
    ring_limit: usize,
) -> Result<OrganInstanceAssembly, String> {
    let header = Container10dHeader::parse(bytes).map_err(|e| format!("{e:?}"))?;
    if header.header_crc32c != ten::compute_whole_file_crc32c(bytes) {
        return Err("AREF+INST .10d failed whole-file CRC-32C check".into());
    }
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut records = scratch;
    let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut records)
        .map_err(|e| e.to_string())?;

    let mut arefs = Vec::new();
    for item in view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF) {
        let item = item.map_err(|e| e.to_string())?;
        arefs.push(decode_archetype_ref_record(item.bytes).map_err(|e| format!("AREF: {e:?}"))?);
    }

    let inst_payload = view
        .payloads_of_kind(FIELD_KIND_INSTANCE_BATCH)
        .next()
        .transpose()
        .map_err(|e| e.to_string())?;

    let archetypes = decode_archetype_list(host, archetypes_val, ring_limit)?;
    if archetypes.is_empty() {
        return Err("At least one archetype is required for AREF+INST foliage aggregation".into());
    }
    let root_entity_iri = archetypes[0].archetype_iri.clone();

    let mut instances = Vec::new();
    if let Some(batch) = inst_payload {
        let count = batch
            .bytes
            .len()
            .checked_sub(INSTANCE_BATCH_HEADER_SIZE)
            .filter(|s| s % INSTANCE_BATCH_RECORD_SIZE == 0)
            .map(|s| s / INSTANCE_BATCH_RECORD_SIZE)
            .filter(|&c| c <= MAX_INSTANCE_BATCH_RECORDS.min(MAX_ORGAN_INSTANCES))
            .ok_or("Invalid INST batch extent or exceeds 250,000 instance cap")?;
        let mut batch_recs = vec![InstanceBatchRecord::default(); count];
        let (_, decoded_count) =
            decode_instance_batch_into(batch.bytes, &mut batch_recs).map_err(|e| format!("INST: {e:?}"))?;

        if let Some(node_bytes) = view.section_payload(SectionType::Tensor10DNodes) {
            let (node_hdr, _) = parse_node_header(node_bytes).map_err(|e| e.to_string())?;
            if node_hdr.node_count as usize != decoded_count {
                return Err("INST batch count must match Tensor10DNodes count".into());
            }
            instances.reserve(decoded_count);
            for (i, rec) in batch_recs[..decoded_count].iter().enumerate() {
                let node = read_node(node_bytes, i).map_err(|e| e.to_string())?;
                let arch_idx = (usize::from(rec.material_variant) % archetypes.len()) as u16;
                instances.push(OrganInstanceRecord {
                    archetype_index: arch_idx,
                    material_variant: rec.material_variant,
                    position: [node.x, node.y, node.z],
                    pga_rotor: rec.pga_rotor,
                    uniform_scale: rec.uniform_scale,
                    proc_seed: rec.proc_seed,
                    entity_id_hash: rec.entity_id_hash,
                });
            }
        } else {
            let iovr_count = view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).count();
            if iovr_count != decoded_count {
                return Err("INST batch requires Tensor10DNodes or matching IOVR overrides".into());
            }
            let mut coeffs = [SsmInstanceCoeff::default(); MAX_INSTANCE_SSM_COEFFS];
            instances.reserve(decoded_count);
            for (slot, (rec, iovr)) in batch_recs[..decoded_count]
                .iter()
                .zip(view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES))
                .enumerate()
            {
                let iovr = iovr.map_err(|e| e.to_string())?;
                let (hdr, _, _) =
                    decode_instance_overrides_with_physiology_into(iovr.bytes, &mut coeffs)
                        .map_err(|e| format!("IOVR[{slot}]: {e:?}"))?;
                let arch_idx = if arefs.len() == decoded_count && archetypes.len() == decoded_count {
                    slot as u16
                } else {
                    (usize::from(rec.material_variant) % archetypes.len()) as u16
                };
                instances.push(OrganInstanceRecord::from_local_pga_motor(
                    arch_idx,
                    rec.material_variant,
                    hdr.local_pga_motor,
                    hdr.uniform_scale,
                    rec.proc_seed,
                    rec.entity_id_hash,
                )?);
            }
        }
    } else if !arefs.is_empty() {
        let mut coeffs = [SsmInstanceCoeff::default(); MAX_INSTANCE_SSM_COEFFS];
        for (slot, iovr) in view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).enumerate() {
            let iovr = iovr.map_err(|e| e.to_string())?;
            let (hdr, _, _) =
                decode_instance_overrides_with_physiology_into(iovr.bytes, &mut coeffs)
                    .map_err(|e| format!("IOVR[{slot}]: {e:?}"))?;
            let arch_idx = (slot % archetypes.len()) as u16;
            instances.push(OrganInstanceRecord::from_local_pga_motor(
                arch_idx,
                0,
                hdr.local_pga_motor,
                hdr.uniform_scale,
                slot as u64,
                slot as u64 + 1,
            )?);
        }
    }

    if instances.is_empty() {
        return Err("AREF+INST container yielded zero organ instances".into());
    }

    Ok(OrganInstanceAssembly {
        archetypes,
        instances,
        root_entity_iri,
    })
}

fn decode_assembly_from_args(
    host: &AssetHost<'_>,
    archetypes_val: &Value,
    instances_val: &Value,
    ring_limit: usize,
) -> Result<OrganInstanceAssembly, String> {
    let archetypes = decode_archetype_list(host, archetypes_val, ring_limit)?;
    if archetypes.is_empty() {
        return Err("archetypes list cannot be empty".into());
    }
    let rows = list(instances_val)?;
    if rows.is_empty() || rows.len() > MAX_ORGAN_INSTANCES {
        return Err(format!("instances count must be in 1..={MAX_ORGAN_INSTANCES}"));
    }
    let mut instances = Vec::with_capacity(rows.len());
    for (idx, row) in rows.iter().enumerate() {
        let rec = record(row)?;
        fields(
            rec,
            &[
                "archetype_index",
                "material_variant",
                "local_pga_motor",
                "position",
                "pga_rotor",
                "uniform_scale",
                "proc_seed",
            ],
        )?;
        let arch_idx = rec
            .get("archetype_index")
            .map(|v| integer(v, "archetype_index"))
            .transpose()?
            .unwrap_or(0);
        if arch_idx >= archetypes.len() {
            return Err(format!("Instance {idx} archetype_index out of range"));
        }
        let mat_var = rec
            .get("material_variant")
            .map(|v| integer(v, "material_variant"))
            .transpose()?
            .unwrap_or(0) as u16;
        let uniform_scale = number(rec, "uniform_scale", 1.0)? as f32;
        let proc_seed = rec
            .get("proc_seed")
            .and_then(|v| match v {
                Value::U64(u) => Some(*u),
                Value::I64(i) => u64::try_from(*i).ok(),
                _ => None,
            })
            .unwrap_or(idx as u64);

        if let Some(motor_v) = rec.get("local_pga_motor") {
            let m = vector::<8>(motor_v)?.map(|x| x as f32);
            instances.push(OrganInstanceRecord::from_local_pga_motor(
                arch_idx as u16,
                mat_var,
                m,
                uniform_scale,
                proc_seed,
                idx as u64 + 1,
            )?);
        } else {
            let pos = match rec.get("position") {
                Some(p) => vector::<3>(p)?.map(|x| x as f32),
                None => [0.0, 0.0, 0.0],
            };
            let rotor = match rec.get("pga_rotor") {
                Some(r) => vector::<4>(r)?.map(|x| x as f32),
                None => [1.0, 0.0, 0.0, 0.0],
            };
            instances.push(OrganInstanceRecord {
                archetype_index: arch_idx as u16,
                material_variant: mat_var,
                position: pos,
                pga_rotor: rotor,
                uniform_scale,
                proc_seed,
                entity_id_hash: idx as u64 + 1,
            });
        }
    }
    Ok(OrganInstanceAssembly {
        root_entity_iri: archetypes[0].archetype_iri.clone(),
        archetypes,
        instances,
    })
}

fn decode_archetype_list(
    host: &AssetHost<'_>,
    value: &Value,
    ring_limit: usize,
) -> Result<Vec<OrganArchetype>, String> {
    let entries = list(value)?;
    let mut out = Vec::with_capacity(entries.len());
    for (idx, item) in entries.iter().enumerate() {
        let mut class_override = None;
        let mut iri = format!("urn:qualia:botany:organ-archetype:{idx}");
        let handle = if let Value::Record(rec) = item {
            if rec.contains_key("handle") && rec.contains_key("type") {
                item
            } else {
                fields(rec, &["resource", "mesh", "component_class", "entity_iri"])?;
                if let Some(c) = rec.get("component_class") {
                    class_override = Some(match text(c)? {
                        "foliage" | "foliar_card" => OrganComponentClass::FoliarCard,
                        "stem" | "woody_stem" => OrganComponentClass::WoodyStem,
                        other => return Err(format!("Unknown organ component_class: {other}")),
                    });
                }
                if let Some(eiri) = rec.get("entity_iri") {
                    iri = text(eiri)?.to_owned();
                }
                rec.get("resource")
                    .or_else(|| rec.get("mesh"))
                    .ok_or("Archetype entry requires resource or mesh")?
            }
        } else {
            item
        };

        if let Ok(att) = source_mesh(host, handle) {
            let mesh = &att.surface.mesh;
            if mesh.triangles.len() > MAX_ARCHETYPE_TRIANGLES {
                return Err(format!(
                    "Organ archetype {idx} has {} triangles (max {MAX_ARCHETYPE_TRIANGLES})",
                    mesh.triangles.len()
                ));
            }
            let nv = mesh.positions.len();
            let normals = att
                .surface
                .normals
                .clone()
                .unwrap_or_else(|| compute_vertex_normals(mesh));
            let uv0 = att
                .surface
                .texture_coordinates_0
                .clone()
                .unwrap_or_else(|| synthesize_planar_uv0(mesh));
            let colors = if att.vertex_colors.len() == nv {
                att.vertex_colors.clone()
            } else {
                vec![[0.24, 0.46, 0.18, 1.0]; nv]
            };
            out.push(OrganArchetype {
                mesh: mesh.clone(),
                normals,
                uv0,
                colors,
                materials: att.surface.materials.clone(),
                submeshes: att.surface.submeshes.clone(),
                component_override: class_override,
                archetype_iri: iri,
            });
        } else {
            let res = encoded_resource(host, handle)?;
            if res.kind != "10d" || res.bytes.len() > ring_limit {
                return Err(format!("Archetype {idx} requires a bounded .10d or attributed_mesh"));
            }
            let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
            let mut recs = scratch;
            let view = TypedPayloadResolver::new(&res.bytes, &[], &mut scratch, &mut recs)
                .map_err(|e| e.to_string())?;
            let mesh = ten::decode_mesh_section(
                view.section_payload(SectionType::QuantizedMesh)
                    .ok_or("Archetype .10d missing QuantizedMesh")?,
            )
            .map_err(|e| format!("Archetype {idx} mesh decode: {e:?}"))?;
            if mesh.triangles.len() > MAX_ARCHETYPE_TRIANGLES {
                return Err(format!(
                    "Organ archetype {idx} has {} triangles (max {MAX_ARCHETYPE_TRIANGLES})",
                    mesh.triangles.len()
                ));
            }
            let nv = mesh.positions.len();
            let mut uv0 = vec![[0.0f32; 2]; nv];
            if ten::read_texture_coordinate_section_into(&res.bytes, nv, &mut uv0).is_err() {
                uv0 = synthesize_planar_uv0(&mesh);
            }
            let colors = view
                .section_payload(SectionType::SurfaceReading)
                .and_then(decode_surface_reading)
                .unwrap_or_else(|| vec![[0.24, 0.46, 0.18, 1.0]; nv]);
            let normals = compute_vertex_normals(&mesh);
            let (materials, submeshes) = read_materials(&res.bytes, mesh.triangles.len())?;
            out.push(OrganArchetype {
                mesh,
                normals,
                uv0,
                colors,
                materials,
                submeshes,
                component_override: class_override,
                archetype_iri: iri,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, Resource, ToolLimits};
    use qualia_core_db::{
        container_10d::{
            archetype_ref_section::{
                encode_archetype_ref_record, encode_instance_batch, ArchetypeDigestAlg,
                ArchetypeRefRecord, ArchetypeTargetKind, ARCHETYPE_REF_RECORD_SIZE,
                OVERRIDE_FLAG_BATCH_NODES, OVERRIDE_FLAG_PROC_SEED,
            },
            encode_multiscale_strata_section, encode_symbolic_rdf_cbor_ld,
            multiscale_strata_encoded_len,
            node_section::NodeMiniHeader,
            MultilingualLexicalTerm, NestedStratumNodeRecord, SymbolicRdfCborLdPayload,
            FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE, FIELD_KIND_MULTISCALE_STRATA,
            FIELD_KIND_SYMBOLIC_RDF_CBOR_LD,
        },
        render::portal_load_10d::decode_load_10d_with_emf,
        tensor::Tensor10D,
    };
    use std::sync::atomic::AtomicBool;

    fn make_foliage_leaf_archetype() -> OrganArchetype {
        // 8-triangle ovate botanical leaf blade with UV quadrants spanning [0,1]^2.
        let positions = vec![
            [-0.06, -0.04, 0.0],
            [0.06, -0.04, 0.0],
            [0.08, 0.04, 0.005],
            [-0.08, 0.04, 0.005],
            [0.0, 0.0, 0.003],
            [0.0, -0.05, -0.002],
            [0.0, 0.06, 0.008],
            [-0.09, 0.0, 0.002],
            [0.09, 0.0, 0.002],
        ];
        let uv0 = vec![
            [0.1, 0.1],
            [0.9, 0.1],
            [0.9, 0.9],
            [0.1, 0.9],
            [0.5, 0.5],
            [0.5, 0.0],
            [0.5, 1.0],
            [0.0, 0.5],
            [1.0, 0.5],
        ];
        let triangles = vec![
            [0, 5, 4],
            [5, 1, 4],
            [1, 8, 4],
            [8, 2, 4],
            [2, 6, 4],
            [6, 3, 4],
            [3, 7, 4],
            [7, 0, 4],
        ];
        let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
        let colors = vec![[0.20, 0.52, 0.18, 1.0]; positions.len()];
        let mat = MaterialRecord {
            id: q_hash("urn:qualia:test:leaf-mat").max(1),
            opacity_mode: OpacityMode::Mask,
            double_sided: true,
            wind_animated: true,
            alpha_cutoff: 0.45,
            ..MaterialRecord::legacy_default()
        };
        let sub = SubmeshRange {
            first_index: 0,
            index_count: (triangles.len() * 3) as u32,
            material_id: mat.id,
            semantic_id: 0,
        };
        OrganArchetype {
            mesh: Mesh {
                positions,
                triangles,
                min: [-0.09, -0.05, -0.002],
                max: [0.09, 0.06, 0.008],
            },
            normals,
            uv0,
            colors,
            materials: vec![mat],
            submeshes: vec![sub],
            component_override: Some(OrganComponentClass::FoliarCard),
            archetype_iri: "urn:qualia:test:leaf-archetype".into(),
        }
    }

    fn make_stem_archetype() -> OrganArchetype {
        // Closed 8-sided vertical stem prism (16 side triangles + 12 cap = 28 tris).
        let r = 0.045f32;
        let h = 1.4f32;
        let mut positions = Vec::with_capacity(18);
        let mut normals = Vec::with_capacity(18);
        let mut uv0 = Vec::with_capacity(18);
        for i in 0..8 {
            let a = (i as f32) * std::f32::consts::TAU / 8.0;
            let (sa, ca) = a.sin_cos();
            positions.push([r * ca, r * sa, 0.0]);
            normals.push([ca, sa, 0.0]);
            uv0.push([(i as f32) / 8.0, 0.0]);
        }
        for i in 0..8 {
            let a = (i as f32) * std::f32::consts::TAU / 8.0;
            let (sa, ca) = a.sin_cos();
            positions.push([r * ca * 0.75, r * sa * 0.75, h]);
            normals.push([ca, sa, 0.0]);
            uv0.push([(i as f32) / 8.0, 1.0]);
        }
        positions.push([0.0, 0.0, 0.0]);
        normals.push([0.0, 0.0, -1.0]);
        uv0.push([0.5, 0.0]);
        positions.push([0.0, 0.0, h]);
        normals.push([0.0, 0.0, 1.0]);
        uv0.push([0.5, 1.0]);

        let mut triangles = Vec::new();
        for i in 0..8u32 {
            let next = (i + 1) % 8;
            triangles.push([i, next, 8 + next]);
            triangles.push([i, 8 + next, 8 + i]);
            triangles.push([16, next, i]);
            triangles.push([17, 8 + i, 8 + next]);
        }
        let colors = vec![[0.36, 0.25, 0.16, 1.0]; positions.len()];
        let mat = MaterialRecord {
            id: q_hash("urn:qualia:test:bark-mat").max(2),
            opacity_mode: OpacityMode::Opaque,
            double_sided: false,
            wind_animated: false,
            ..MaterialRecord::legacy_default()
        };
        OrganArchetype {
            mesh: Mesh {
                positions,
                triangles: triangles.clone(),
                min: [-r, -r, 0.0],
                max: [r, r, h],
            },
            normals,
            uv0,
            colors,
            materials: vec![mat],
            submeshes: vec![SubmeshRange {
                first_index: 0,
                index_count: (triangles.len() * 3) as u32,
                material_id: mat.id,
                semantic_id: 0,
            }],
            component_override: None,
            archetype_iri: "urn:qualia:test:wood-stem".into(),
        }
    }

    fn build_instanced_crown(leaf_count: usize) -> OrganInstanceAssembly {
        let leaf = make_foliage_leaf_archetype();
        let stem = make_stem_archetype();
        let mut instances = Vec::with_capacity(leaf_count + 1);
        instances.push(OrganInstanceRecord {
            archetype_index: 1,
            material_variant: 0,
            position: [0.0, 0.0, 0.0],
            pga_rotor: [1.0, 0.0, 0.0, 0.0],
            uniform_scale: 1.0,
            proc_seed: 1,
            entity_id_hash: 1,
        });
        let golden = 2.399_963_2f64;
        for i in 0..leaf_count {
            let t = (i as f64 + 0.5) / (leaf_count as f64);
            let phi = (i as f64) * golden;
            let rad = (0.45 + 0.55 * t.cbrt()) * 2.2;
            let cos_theta = 1.0 - 1.55 * t;
            let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
            let x = (rad * sin_theta * phi.cos()) as f32;
            let y = (rad * sin_theta * phi.sin()) as f32;
            let z = (2.1 + rad * cos_theta * 0.85) as f32;

            let half = 0.5 * (phi * 0.5);
            let (sh, ch) = half.sin_cos();
            let rotor = [ch as f32, (0.3 * sh) as f32, (0.4 * sh) as f32, (0.86 * sh) as f32];
            let scale = 0.85 + 0.45 * (((i % 13) as f32) / 13.0);
            instances.push(OrganInstanceRecord {
                archetype_index: 0,
                material_variant: 0,
                position: [x, y, z],
                pga_rotor: normalize_rotor(rotor),
                uniform_scale: scale,
                proc_seed: i as u64 + 10,
                entity_id_hash: i as u64 + 10,
            });
        }
        OrganInstanceAssembly {
            archetypes: vec![leaf, stem],
            instances,
            root_entity_iri: "urn:qualia:species:eucalyptus-crown".into(),
        }
    }

    #[test]
    fn aref_inst_crown_over_500k_effective_tris_reduces_to_lod5_within_2_percent_silhouette() {
        // 72,000 leaf instances * 8 tris = 576,000+ effective triangles without ever expanding soup!
        let assembly = build_instanced_crown(72_000);
        assert!(assembly.instances.len() * 8 > 500_000);

        let spec = FoliageLodSpec::default();
        let cancel = Cancellation::new();
        let result = FoliageAggregateLodBuilder::build_from_assembly(&assembly, &spec, &cancel)
            .expect("6-tier foliage aggregate LOD build must succeed under 50 MiB");

        assert!(
            result.peak_scratch_bytes <= MAX_FOLIAGE_SCRATCH_BYTES,
            "scratch {} exceeded 50 MiB",
            result.peak_scratch_bytes
        );
        assert!(result.source_effective_triangles > 500_000);
        assert!(result.lods[0].instanced_only && result.lods[0].mesh.is_none());
        assert!(result.lods[1].instanced_only && result.lods[1].mesh.is_none());

        for tier_idx in 2..FOLIAGE_LOD_COUNT {
            let lod = &result.lods[tier_idx];
            assert!(!lod.instanced_only);
            let mesh = lod.mesh.as_ref().expect("coarse LOD mesh must materialize");
            assert!(lod.uv_quadrants_preserved, "LOD{tier_idx} collapsed leaf UVs");
            assert!(
                lod.max_vertex_cover <= MAX_FOLIAGE_COVER && lod.mean_vertex_cover >= 1.0,
                "LOD{tier_idx} cover out of [1,4]: mean={} max={}",
                lod.mean_vertex_cover,
                lod.max_vertex_cover
            );
            assert!(
                lod.silhouette_coverage_error <= 0.02,
                "LOD{tier_idx} coverage error {:.4} > 2% (lod0={}, tier={})",
                lod.silhouette_coverage_error,
                lod.lod0_silhouette_coverage,
                lod.tier_silhouette_coverage
            );
            assert!(
                lod.silhouette_transmittance_error <= 0.02,
                "LOD{tier_idx} transmittance error {:.4} > 2%",
                lod.silhouette_transmittance_error
            );
            assert!(mesh.cover.iter().all(|&c| (0.0..=4.0).contains(&c)));
        }

        let lod5 = &result.lods[5];
        let lod5_tris = lod5.mesh.as_ref().unwrap().triangles.len();
        assert!(
            lod5_tris <= MAX_FOLIAGE_LOD5_TRIANGLES,
            "LOD5 triangle count {lod5_tris} exceeded 3000"
        );
        assert!(lod5.pruned_foliar_count > 0);
    }

    #[test]
    fn disconnected_canopy_mesh_classifies_stems_vs_cards_and_preserves_uv_quadrants() {
        // Combine 1 closed stem + 180 disconnected leaf cards into one canopy mesh.
        let stem = make_stem_archetype();
        let leaf = make_foliage_leaf_archetype();
        let mut positions = stem.mesh.positions.clone();
        let mut uv0 = stem.uv0.clone();
        let mut triangles = stem.mesh.triangles.clone();

        for i in 0..180 {
            let phi = (i as f64) * 2.399_963_2;
            let rad = 0.6 + ((i % 9) as f64) * 0.12;
            let off = [
                (rad * phi.cos()) as f32,
                (rad * phi.sin()) as f32,
                0.8 + ((i as f32) / 180.0) * 1.1,
            ];
            let base = positions.len() as u32;
            for (lp, luv) in leaf.mesh.positions.iter().zip(leaf.uv0.iter()) {
                positions.push([lp[0] + off[0], lp[1] + off[1], lp[2] + off[2]]);
                uv0.push(*luv);
            }
            for tri in &leaf.mesh.triangles {
                triangles.push([base + tri[0], base + tri[1], base + tri[2]]);
            }
        }
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &positions {
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
        let canopy = Mesh {
            positions,
            triangles,
            min,
            max,
        };
        let spec = FoliageLodSpec::default();
        let cancel = Cancellation::new();
        let res = FoliageAggregateLodBuilder::build_from_mesh(
            &canopy,
            None,
            Some(&uv0),
            None,
            &[],
            &[],
            &spec,
            &cancel,
        )
        .expect("disconnected canopy mesh clustering must succeed");

        assert_eq!(res.source_woody_components, 1);
        assert_eq!(res.source_foliar_components, 180);
        for lod in &res.lods {
            assert!(lod.uv_quadrants_preserved);
            assert!(lod.silhouette_coverage_error <= 0.02);
        }
    }

    #[test]
    fn host_op_seals_10d_holo_from_aref_inst_tensor_population() {
        // Build real .10d leaf archetype + .10d AREF+INST+Tensor10DNodes population, invoke AssetHost op.
        let leaf = make_foliage_leaf_archetype();
        let leaf_raw = compile_mesh_to_10d_with_extras_and_frames(
            &leaf.mesh,
            &[],
            None,
            Compile10dExtras::default(),
            Some(&leaf.colors),
            Some(&leaf.normals),
            None,
        )
        .unwrap();
        let leaf_uv = ten::attach_texture_coordinate_section(&leaf_raw, &leaf.uv0).unwrap();
        let leaf_mat = ten::attach_material_section(
            &leaf_uv,
            &leaf.materials,
            &leaf.submeshes,
            (leaf.mesh.triangles.len() * 3) as u32,
        )
        .unwrap();
        let leaf_10d = upgrade_legacy_10d_to_holographic_v2(
            &leaf_mat,
            "urn:qualia:test:leaf-archetype",
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .unwrap();
        let leaf_sha: [u8; 32] = Sha256::digest(&leaf_10d).into();
        let mut leaf_scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut leaf_fields = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let leaf_id = ten::TypedPayloadResolver::new(
            &leaf_10d,
            &[],
            &mut leaf_scratch,
            &mut leaf_fields,
        )
        .unwrap()
        .identity()
        .unwrap()
        .entity_id
        .0;

        // Build compact 4,096-instance AREF+INST+Tensor10DNodes .10d assembly.
        let n_inst = 4_096usize;
        let mut nodes = Vec::with_capacity(n_inst);
        let mut batch_recs = Vec::with_capacity(n_inst);
        for i in 0..n_inst {
            let phi = (i as f64) * 2.399_963_2;
            let rad = 0.4 + 1.4 * ((i as f64) / (n_inst as f64)).cbrt();
            let x = (rad * phi.cos()) as f32;
            let y = (rad * phi.sin()) as f32;
            let z = (1.5 + 1.1 * ((i as f32) / (n_inst as f32) - 0.5)) as f32;
            nodes.push(Tensor10D::new(0.0, 0.0, 0.0, x, y, z, 0.0, 1.0, 1.0, 0.5));
            let mut rec = InstanceBatchRecord {
                entity_id_hash: q_hash("urn:qualia:test:leaf-archetype"),
                proc_seed: i as u64 + 1,
                uniform_scale: 1.1,
                ..InstanceBatchRecord::default()
            };
            rec.seal_crc32c();
            batch_recs.push(rec);
        }

        let mut node_sec = vec![0u8; NodeMiniHeader::payload_bytes(n_inst)];
        let nw = ten::node_section::write_node_section_aos(&nodes, &mut node_sec).unwrap();
        node_sec.truncate(nw);

        let mut inst_sec = vec![0u8; ten::instance_batch_encoded_len(n_inst).unwrap()];
        let iw = encode_instance_batch(&batch_recs, &mut inst_sec).unwrap();
        inst_sec.truncate(iw);

        let aref = ArchetypeRefRecord::new(
            ArchetypeDigestAlg::Sha256,
            ArchetypeTargetKind::Archetype10D,
            OVERRIDE_FLAG_BATCH_NODES | OVERRIDE_FLAG_PROC_SEED,
            leaf_sha,
            leaf_id,
            q_hash("urn:qualia:test:leaf-archetype"),
            0,
        );
        let mut aref_sec = [0u8; ARCHETYPE_REF_RECORD_SIZE];
        encode_archetype_ref_record(&aref, &mut aref_sec).unwrap();

        let pop_mesh = Mesh {
            positions: vec![[-2.0, -2.0, 0.5], [2.0, -2.0, 0.5], [0.0, 2.0, 2.5]],
            triangles: vec![[0, 1, 2]],
            min: [-2.0, -2.0, 0.5],
            max: [2.0, 2.0, 2.5],
        };
        let mut sidecar = Vec::new();
        let holo_len = ten::holographic_phase_encoded_len(1, 0).unwrap();
        let mut holo_buf = vec![0u8; holo_len];
        let (holo_hdr, seg0) = ten::fit_m64_holo_record_from_mesh_zero_heap(
            &pop_mesh,
            None,
            q_hash("urn:qualia:test:leaf-archetype"),
            1,
            2,
        );
        let segs = [seg0];
        let hw = ten::encode_holographic_phase_section(holo_hdr, &segs, &[], &mut holo_buf).unwrap();
        let mut mstr = vec![0u8; multiscale_strata_encoded_len(1).unwrap()];
        let mut root_s = NestedStratumNodeRecord::zeroed();
        root_s.parent_node_index = u16::MAX;
        root_s.host_anchor.entity_hash = q_hash("urn:qualia:test:leaf-archetype");
        root_s.taxon_or_ontology_iri_hash = q_hash("urn:qualia:test:leaf-archetype");
        root_s.embodiment_state = ten::EmbodimentResolutionState::ArchetypeReferenced as u8;
        let mstr_len = encode_multiscale_strata_section(&[root_s], 0, &mut mstr).unwrap();
        mstr.truncate(mstr_len);
        let cbld = encode_symbolic_rdf_cbor_ld(&SymbolicRdfCborLdPayload {
            context_iri: "https://qualiadb.org/contexts/10d-geometry-v1".into(),
            lexicon: vec![MultilingualLexicalTerm {
                term_hash: q_hash("urn:qualia:test:leaf-archetype"),
                iri_utf8: "urn:qualia:test:leaf-archetype".into(),
                lang_bcp47: None,
                label_utf8: String::new(),
            }],
            nquins: Vec::new(),
            n3_logic_rules_utf8: Vec::new(),
            shacl_shape_iris_utf8: Vec::new(),
        })
        .unwrap();

        let off_cbld = sidecar.len() as u64;
        sidecar.extend_from_slice(&cbld);
        let off_mstr = sidecar.len() as u64;
        sidecar.extend_from_slice(&mstr);
        while sidecar.len() % 64 != 0 {
            sidecar.push(0);
        }
        let off_holo = sidecar.len() as u64;
        sidecar.extend_from_slice(&holo_buf[..hw]);
        let off_aref = sidecar.len() as u64;
        sidecar.extend_from_slice(&aref_sec);
        let off_inst = sidecar.len() as u64;
        sidecar.extend_from_slice(&inst_sec);

        let fields_vec = vec![
            TypedFieldRecord {
                field_id: 1,
                kind: FIELD_KIND_SYMBOLIC_RDF_CBOR_LD,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: off_cbld,
                payload_length: cbld.len() as u64,
                ..Default::default()
            },
            TypedFieldRecord {
                field_id: 2,
                kind: FIELD_KIND_MULTISCALE_STRATA,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: off_mstr,
                payload_length: mstr.len() as u64,
                ..Default::default()
            },
            TypedFieldRecord {
                field_id: 3,
                kind: FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: off_holo,
                payload_length: hw as u64,
                ..Default::default()
            },
            TypedFieldRecord {
                field_id: 4,
                kind: FIELD_KIND_ARCHETYPE_REF,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: off_aref,
                payload_length: aref_sec.len() as u64,
                ..Default::default()
            },
            TypedFieldRecord {
                field_id: 5,
                kind: FIELD_KIND_INSTANCE_BATCH,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: off_inst,
                payload_length: inst_sec.len() as u64,
                ..Default::default()
            },
        ];
        let ident = ten::ManifoldIdentityV2 {
            entity_id: ten::StableEntityId([7; 16]),
            profile_id: 1,
            domain_id: 1,
            coordinate_convention_id: 1,
            coordinates: [0.0; 10],
            external_digest: None,
        };
        let mut mid2 = vec![0u8; manifold_identity_v2_encoded_len(fields_vec.len()).unwrap()];
        let mw = encode_manifold_identity_v2(&ident, &fields_vec, &mut mid2).unwrap();
        mid2.truncate(mw);

        let hdr = Container10dHeader::proposed();
        let secs = [
            ten::SectionInput {
                section_type: SectionType::Tensor10DNodes,
                alignment_tier: ten::AlignmentTier::CacheLine,
                stride: 0,
                element_count: 0,
                payload: &node_sec,
            },
            ten::SectionInput {
                section_type: SectionType::FieldSidecar,
                alignment_tier: ten::AlignmentTier::Page,
                stride: 0,
                element_count: 0,
                payload: &sidecar,
            },
            ten::SectionInput {
                section_type: SectionType::ManifoldIdentityV2,
                alignment_tier: ten::AlignmentTier::Page,
                stride: 0,
                element_count: 0,
                payload: &mid2,
            },
        ];
        let pop_needed = match ten::encode_container(&hdr, &secs, &mut []) {
            Err(ten::SectionTableError::OutputBufferTooSmall { needed, .. }) => needed,
            Ok(n) => n,
            Err(e) => panic!("unexpected encode_container size query error: {e:?}"),
        };
        let mut pop_10d = vec![0u8; pop_needed];
        let pw = ten::encode_container(&hdr, &secs, &mut pop_10d).unwrap();
        pop_10d.truncate(pw);
        ten::seal_whole_file_crc32c(&mut pop_10d);

        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let inputs = [
            Resource {
                key: "pop.10d".into(),
                kind: "10d".into(),
                bytes: pop_10d,
            },
            Resource {
                key: "leaf.10d".into(),
                kind: "10d".into(),
                bytes: leaf_10d,
            },
        ];
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &inputs,
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let args = Args::from([
            ("source_10d".into(), Value::String("pop.10d".into())),
            (
                "archetypes".into(),
                Value::List(vec![Value::String("leaf.10d".into())]),
            ),
            (
                "entity_iri".into(),
                Value::String("urn:qualia:test:foliage-pop-lod5".into()),
            ),
        ]);
        let out = host
            .cluster_foliage_aggregate_lods(&args)
            .expect("host cluster_foliage_aggregate_lods must seal .10d");
        let rec = record(&out).unwrap();
        let asset = encoded_resource(&host, rec.get("asset").unwrap()).unwrap();
        let decoded = decode_load_10d_with_emf(&asset.bytes, false, None)
            .expect("sealed foliage .10d must load cleanly through portal_load_10d");
        assert!(decoded.triangle_count <= MAX_FOLIAGE_LOD5_TRIANGLES as u32);
        assert!(decoded.holo_segment_count >= 1);

        let cov_bytes = encoded_resource(&host, rec.get("lod5_cover_f32_le").unwrap()).unwrap();
        assert_eq!(cov_bytes.bytes.len(), decoded.vertex_count as usize * 4);
    }
}
