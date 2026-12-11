//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! Generational 10D sector scene graph (`AREF` / `INST` / `IOVR`), procedural biome PBR +
//! 6-band EMF tile synthesis, Holosonic spatial stem mixer with acoustic niche collision
//! detection, and prioritized chunk hydration state machine (`sector_scene_holosonic.rs`).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::f32::consts::TAU;

// ============================================================================
// 1. BiosphereSectorSceneGraph (AREF / INST / IOVR + Frustum Culling)
// ============================================================================

/// Mode-A external archetype reference record (`AREF`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchetypeRefEntry {
    pub archetype_id: u32,
    pub archetype_slug: String,
    pub taxon_or_class_iri_hash: u64,
    pub archetype_sha256: [u8; 32],
    pub bounding_radius_m: f32,
    /// Distance cutoffs `[lod0_max_m, lod1_max_m, lod2_max_m]`.
    pub lod_distances_m: [f32; 3],
    pub override_flags: u32,
}

/// 6-DoF transform instance record (`INST`) referencing an [`ArchetypeRefEntry`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransformInstance6Dof {
    pub instance_id: u32,
    pub archetype_id: u32,
    pub position_m: [f32; 3],
    /// Unit quaternion `[x, y, z, w]`.
    pub orientation_quat: [f32; 4],
    pub scale_xyz: [f32; 3],
    pub visibility_mask: u32,
    pub tensor_q: u8,
    pub tensor_v: u8,
    pub deontic_lane: u8,
}

impl TransformInstance6Dof {
    /// Builds a 6-DoF transform from translation, unit rotation axis, and angle in radians.
    pub fn from_translation_axis_angle(
        instance_id: u32,
        archetype_id: u32,
        position_m: [f32; 3],
        axis: [f32; 3],
        angle_rad: f32,
        scale_xyz: [f32; 3],
    ) -> Self {
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2])
            .sqrt()
            .max(1e-6);
        let half = angle_rad * 0.5;
        let s = half.sin() / len;
        Self {
            instance_id,
            archetype_id,
            position_m,
            orientation_quat: [axis[0] * s, axis[1] * s, axis[2] * s, half.cos()],
            scale_xyz,
            visibility_mask: 1,
            tensor_q: 0,
            tensor_v: 0,
            deontic_lane: 1,
        }
    }

    /// Maximum scalar scale factor across X/Y/Z axes for conservative sphere bounds.
    #[inline]
    pub fn max_scale(&self) -> f32 {
        self.scale_xyz[0]
            .abs()
            .max(self.scale_xyz[1].abs())
            .max(self.scale_xyz[2].abs())
    }
}

/// Per-instance physiological and spectral override (`IOVR`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhysiologicalOverrideRecord {
    pub instance_id: u32,
    pub growth_progress_01: f32,
    pub hydration_permill: u16,
    pub damage_permill: u16,
    pub thermal_kelvin: f32,
    pub pigment_stress_01: f32,
    pub spectral_shift_nm: f32,
}

/// Normalized 6-plane camera frustum and max draw distance for zero-heap-ready culling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CullFrustum {
    /// Plane equations `(nx, ny, nz, d)` facing inward (`n . p + d >= -r`).
    pub planes: [[f32; 4]; 6],
    pub max_draw_distance_m: f32,
}

impl CullFrustum {
    /// Extracts normalized Gribb–Hartmann frustum planes from a column-major 4x4 `view_proj` matrix
    /// (`m[col][row]`, `[0, 1]` NDC depth range).
    pub fn from_view_proj(m: &[[f32; 4]; 4], max_draw_distance_m: f32) -> Self {
        let raw = [
            // Left: clip_x + clip_w >= 0
            [
                m[0][3] + m[0][0],
                m[1][3] + m[1][0],
                m[2][3] + m[2][0],
                m[3][3] + m[3][0],
            ],
            // Right: clip_w - clip_x >= 0
            [
                m[0][3] - m[0][0],
                m[1][3] - m[1][0],
                m[2][3] - m[2][0],
                m[3][3] - m[3][0],
            ],
            // Bottom: clip_y + clip_w >= 0
            [
                m[0][3] + m[0][1],
                m[1][3] + m[1][1],
                m[2][3] + m[2][1],
                m[3][3] + m[3][1],
            ],
            // Top: clip_w - clip_y >= 0
            [
                m[0][3] - m[0][1],
                m[1][3] - m[1][1],
                m[2][3] - m[2][1],
                m[3][3] - m[3][1],
            ],
            // Near: clip_z >= 0 (WebGPU / Vulkan depth)
            [m[0][2], m[1][2], m[2][2], m[3][2]],
            // Far: clip_w - clip_z >= 0
            [
                m[0][3] - m[0][2],
                m[1][3] - m[1][2],
                m[2][3] - m[2][2],
                m[3][3] - m[3][2],
            ],
        ];
        let mut planes = [[0.0_f32; 4]; 6];
        for (i, p) in raw.iter().enumerate() {
            let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            if len > 1e-6 && len.is_finite() {
                let inv = 1.0 / len;
                planes[i] = [p[0] * inv, p[1] * inv, p[2] * inv, p[3] * inv];
            } else {
                planes[i] = [0.0, 0.0, 0.0, 1.0];
            }
        }
        Self {
            planes,
            max_draw_distance_m: max_draw_distance_m.max(1.0),
        }
    }

    /// Tests whether a world-space bounding sphere intersects or lies inside the frustum.
    #[inline]
    pub fn intersects_sphere(&self, center: [f32; 3], radius: f32) -> bool {
        for p in &self.planes {
            let dist = p[0] * center[0] + p[1] * center[1] + p[2] * center[2] + p[3];
            if dist < -radius {
                return false;
            }
        }
        true
    }
}

/// Culled visible instance draw descriptor emitted by [`BiosphereSectorSceneGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VisibleInstanceDraw {
    pub instance_id: u32,
    pub archetype_id: u32,
    pub distance_m: f32,
    pub lod_tier: u8,
    pub has_iovr_override: bool,
}

/// Two-tier `AREF` + `INST` + `IOVR` 10D sector scene graph with frustum culling and SHA-256 digest.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BiosphereSectorSceneGraph {
    pub sector_slug: String,
    pub archetypes: Vec<ArchetypeRefEntry>,
    pub instances: Vec<TransformInstance6Dof>,
    pub overrides: Vec<PhysiologicalOverrideRecord>,
}

impl BiosphereSectorSceneGraph {
    /// Creates an empty sector scene graph for `sector_slug`.
    pub fn new(sector_slug: impl Into<String>) -> Self {
        Self {
            sector_slug: sector_slug.into(),
            archetypes: Vec::new(),
            instances: Vec::new(),
            overrides: Vec::new(),
        }
    }

    /// Registers a Mode-A archetype (`AREF`), rejecting duplicate `archetype_id` or invalid bounds.
    pub fn register_archetype(&mut self, entry: ArchetypeRefEntry) -> Result<u32, &'static str> {
        if entry.archetype_slug.trim().is_empty()
            || !entry.bounding_radius_m.is_finite()
            || entry.bounding_radius_m <= 0.0
        {
            return Err("Invalid archetype slug or bounding radius");
        }
        if self
            .archetypes
            .iter()
            .any(|a| a.archetype_id == entry.archetype_id)
        {
            return Err("Duplicate archetype_id in AREF table");
        }
        let id = entry.archetype_id;
        self.archetypes.push(entry);
        Ok(id)
    }

    /// Spawns a 6-DoF transform instance (`INST`) bound to a registered `AREF` archetype.
    pub fn spawn_instance(&mut self, instance: TransformInstance6Dof) -> Result<u32, &'static str> {
        if !self
            .archetypes
            .iter()
            .any(|a| a.archetype_id == instance.archetype_id)
        {
            return Err("Instance references unregistered archetype_id");
        }
        if self
            .instances
            .iter()
            .any(|i| i.instance_id == instance.instance_id)
        {
            return Err("Duplicate instance_id in INST table");
        }
        if !instance.position_m.iter().all(|v| v.is_finite())
            || !instance.orientation_quat.iter().all(|v| v.is_finite())
            || !instance.scale_xyz.iter().all(|v| v.is_finite())
        {
            return Err("Non-finite transform values in INST record");
        }
        let id = instance.instance_id;
        self.instances.push(instance);
        Ok(id)
    }

    /// Attaches or replaces a physiological override (`IOVR`) for an existing instance.
    pub fn set_physiological_override(
        &mut self,
        iovr: PhysiologicalOverrideRecord,
    ) -> Result<(), &'static str> {
        if !self
            .instances
            .iter()
            .any(|i| i.instance_id == iovr.instance_id)
        {
            return Err("IOVR references unknown instance_id");
        }
        if let Some(existing) = self
            .overrides
            .iter_mut()
            .find(|o| o.instance_id == iovr.instance_id)
        {
            *existing = iovr;
        } else {
            self.overrides.push(iovr);
        }
        Ok(())
    }

    /// Performs frustum and distance culling with LOD selection across all `INST` records.
    pub fn cull_frustum_and_distance(
        &self,
        observer_pos_m: [f32; 3],
        frustum: &CullFrustum,
    ) -> Vec<VisibleInstanceDraw> {
        let mut out = Vec::new();
        for inst in &self.instances {
            if inst.visibility_mask == 0 {
                continue;
            }
            let Some(arch) = self
                .archetypes
                .iter()
                .find(|a| a.archetype_id == inst.archetype_id)
            else {
                continue;
            };
            let dx = inst.position_m[0] - observer_pos_m[0];
            let dy = inst.position_m[1] - observer_pos_m[1];
            let dz = inst.position_m[2] - observer_pos_m[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            let radius = arch.bounding_radius_m * inst.max_scale();
            if dist - radius > frustum.max_draw_distance_m {
                continue;
            }
            if !frustum.intersects_sphere(inst.position_m, radius) {
                continue;
            }
            let lod_tier = if dist <= arch.lod_distances_m[0] {
                0
            } else if dist <= arch.lod_distances_m[1] {
                1
            } else if dist <= arch.lod_distances_m[2] {
                2
            } else {
                3
            };
            let has_iovr_override = self
                .overrides
                .iter()
                .any(|o| o.instance_id == inst.instance_id);
            out.push(VisibleInstanceDraw {
                instance_id: inst.instance_id,
                archetype_id: inst.archetype_id,
                distance_m: dist,
                lod_tier,
                has_iovr_override,
            });
        }
        out.sort_by(|a, b| {
            a.lod_tier
                .cmp(&b.lod_tier)
                .then_with(|| a.distance_m.total_cmp(&b.distance_m))
                .then_with(|| a.instance_id.cmp(&b.instance_id))
        });
        out
    }

    /// Computes a deterministic SHA-256 manifest digest across `AREF`, `INST`, and `IOVR` tables.
    pub fn manifest_sha256_digest(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(b"BIOSPHERE_SECTOR_10D_V1");
        hasher.update((self.sector_slug.len() as u64).to_le_bytes());
        hasher.update(self.sector_slug.as_bytes());

        let mut arch_sorted: Vec<&ArchetypeRefEntry> = self.archetypes.iter().collect();
        arch_sorted.sort_by_key(|a| a.archetype_id);
        hasher.update((arch_sorted.len() as u64).to_le_bytes());
        for a in arch_sorted {
            hasher.update(a.archetype_id.to_le_bytes());
            hasher.update((a.archetype_slug.len() as u64).to_le_bytes());
            hasher.update(a.archetype_slug.as_bytes());
            hasher.update(a.taxon_or_class_iri_hash.to_le_bytes());
            hasher.update(a.archetype_sha256);
            hasher.update(a.bounding_radius_m.to_le_bytes());
            for d in a.lod_distances_m {
                hasher.update(d.to_le_bytes());
            }
            hasher.update(a.override_flags.to_le_bytes());
        }

        let mut inst_sorted: Vec<&TransformInstance6Dof> = self.instances.iter().collect();
        inst_sorted.sort_by_key(|i| i.instance_id);
        hasher.update((inst_sorted.len() as u64).to_le_bytes());
        for i in inst_sorted {
            hasher.update(i.instance_id.to_le_bytes());
            hasher.update(i.archetype_id.to_le_bytes());
            for v in i.position_m {
                hasher.update(v.to_le_bytes());
            }
            for q in i.orientation_quat {
                hasher.update(q.to_le_bytes());
            }
            for s in i.scale_xyz {
                hasher.update(s.to_le_bytes());
            }
            hasher.update(i.visibility_mask.to_le_bytes());
            hasher.update([i.tensor_q, i.tensor_v, i.deontic_lane]);
        }

        let mut iovr_sorted: Vec<&PhysiologicalOverrideRecord> = self.overrides.iter().collect();
        iovr_sorted.sort_by_key(|o| o.instance_id);
        hasher.update((iovr_sorted.len() as u64).to_le_bytes());
        for o in iovr_sorted {
            hasher.update(o.instance_id.to_le_bytes());
            hasher.update(o.growth_progress_01.to_le_bytes());
            hasher.update(o.hydration_permill.to_le_bytes());
            hasher.update(o.damage_permill.to_le_bytes());
            hasher.update(o.thermal_kelvin.to_le_bytes());
            hasher.update(o.pigment_stress_01.to_le_bytes());
            hasher.update(o.spectral_shift_nm.to_le_bytes());
        }

        hasher.finalize().into()
    }

    /// Returns the hex-encoded SHA-256 manifest digest.
    pub fn manifest_sha256_hex(&self) -> String {
        bytes_to_hex(&self.manifest_sha256_digest())
    }
}

// ============================================================================
// 2. Procedural Biome PBR + 6-Band EMF Tile Synthesis
// ============================================================================

/// Biome surface material archetypes supported by [`synthesize_biome_pbr_maps`].
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BiomeSurfaceMaterialKind {
    SclerophyllBark = 0,
    GraniteLichen = 1,
    HawkesburySandstone = 2,
    KarstLimestone = 3,
    Basalt = 4,
    ForestLitter = 5,
}

/// Synthesized deterministic normal, roughness, albedo, and 6-band EMF reflectance tile maps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralPbrMaterialSet {
    pub material: BiomeSurfaceMaterialKind,
    pub resolution: u32,
    pub albedo_rgba8: Vec<u8>,
    pub normal_rgba8: Vec<u8>,
    pub roughness_u8: Vec<u8>,
    /// 6-band `[UV 360nm, Blue 450nm, Green 550nm, Red 660nm, NIR 850nm, SWIR 1600nm]` reflectance.
    pub emf_reflectance_6band: Vec<[f32; 6]>,
    pub content_sha256: [u8; 32],
}

#[inline]
fn hash21(x: f32, y: f32, seed: f32) -> f32 {
    let q = (x * 127.1 + y * 311.7 + seed * 74.7).sin() * 43758.5453;
    q - q.floor()
}

#[inline]
fn smooth_noise(x: f32, y: f32, seed: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = x - ix;
    let fy = y - iy;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash21(ix, iy, seed);
    let b = hash21(ix + 1.0, iy, seed);
    let c = hash21(ix, iy + 1.0, seed);
    let d = hash21(ix + 1.0, iy + 1.0, seed);
    a * (1.0 - ux) * (1.0 - uy) + b * ux * (1.0 - uy) + c * (1.0 - ux) * uy + d * ux * uy
}

#[inline]
fn toroidal_fbm(u: f32, v: f32, radius: f32, seed: f32) -> f32 {
    let au = u * TAU;
    let av = v * TAU;
    let mut x = au.cos() * radius + av.sin() * (radius * 0.45);
    let mut y = av.cos() * radius - au.sin() * (radius * 0.45);
    let mut sum = 0.0_f32;
    let mut amp = 0.5_f32;
    for octave in 0..4 {
        sum += amp * smooth_noise(x, y, seed + octave as f32 * 13.7);
        let nx = x * 1.97 + y * 0.48 + 11.3;
        let ny = y * 1.97 - x * 0.48 + 23.1;
        x = nx;
        y = ny;
        amp *= 0.5;
    }
    sum
}

/// Synthesizes deterministic normal, roughness, albedo, and 6-band EMF reflectance tile buffers
/// for any of the 6 biome substrate material classes.
pub fn synthesize_biome_pbr_maps(
    material: BiomeSurfaceMaterialKind,
    resolution: u32,
    seed: u64,
) -> Result<ProceduralPbrMaterialSet, &'static str> {
    if !(4..=1024).contains(&resolution) {
        return Err("Tile resolution must be in 4..=1024");
    }
    let dim = resolution as usize;
    let texel_count = dim * dim;
    let inv_dim = 1.0 / (dim as f32);
    let seed_f = ((seed % 10_000) as f32) * 0.13 + 1.0;

    let mut heights = vec![0.0_f32; texel_count];
    let mut albedo_rgba8 = vec![0u8; texel_count * 4];
    let mut normal_rgba8 = vec![0u8; texel_count * 4];
    let mut roughness_u8 = vec![0u8; texel_count];
    let mut emf_reflectance_6band = vec![[0.0_f32; 6]; texel_count];

    for y in 0..dim {
        let v = y as f32 * inv_dim;
        for x in 0..dim {
            let u = x as f32 * inv_dim;
            let idx = y * dim + x;

            let fbm_low = toroidal_fbm(u, v, 3.2, seed_f);
            let fbm_hi = toroidal_fbm(u, v, 9.5, seed_f + 31.0);

            let (h, rgb, rough, emf) = match material {
                BiomeSurfaceMaterialKind::SclerophyllBark => {
                    let ribbon = ((u * TAU * 22.0 + fbm_low * 3.0).sin() * 0.5 + 0.5) * 0.65;
                    let h = 0.45 * ribbon + 0.35 * fbm_low + 0.20 * fbm_hi;
                    let rgb = [
                        (0.46 + 0.24 * h).clamp(0.0, 1.0),
                        (0.41 + 0.22 * h).clamp(0.0, 1.0),
                        (0.35 + 0.19 * h).clamp(0.0, 1.0),
                    ];
                    let rough = (0.76 + 0.18 * (1.0 - ribbon)).clamp(0.4, 0.98);
                    let emf = [0.08, 0.16, 0.24, 0.28, 0.48, 0.34];
                    (h, rgb, rough, emf)
                }
                BiomeSurfaceMaterialKind::GraniteLichen => {
                    let speckle = hash21(x as f32 * 0.7, y as f32 * 0.7, seed_f);
                    let lichen_mask = ((fbm_low - 0.52) * 3.0).clamp(0.0, 1.0);
                    let h = 0.55 * fbm_low + 0.25 * fbm_hi + 0.20 * speckle;
                    let rgb = [
                        (0.54 + 0.20 * speckle - 0.12 * lichen_mask).clamp(0.0, 1.0),
                        (0.53 + 0.18 * speckle + 0.10 * lichen_mask).clamp(0.0, 1.0),
                        (0.50 + 0.16 * speckle - 0.18 * lichen_mask).clamp(0.0, 1.0),
                    ];
                    let rough = (0.62 + 0.24 * fbm_hi + 0.08 * lichen_mask).clamp(0.35, 0.96);
                    let emf = [
                        0.12,
                        0.26,
                        0.32 + 0.14 * lichen_mask,
                        0.30,
                        0.42 + 0.18 * lichen_mask,
                        0.28,
                    ];
                    (h, rgb, rough, emf)
                }
                BiomeSurfaceMaterialKind::HawkesburySandstone => {
                    let strata = ((v * TAU * 8.0 + fbm_low * 1.8).sin() * 0.5 + 0.5).powf(0.8);
                    let h = 0.50 * strata + 0.30 * fbm_low + 0.20 * fbm_hi;
                    let rgb = [
                        (0.68 + 0.18 * strata).clamp(0.0, 1.0),
                        (0.54 + 0.16 * strata).clamp(0.0, 1.0),
                        (0.38 + 0.10 * fbm_hi).clamp(0.0, 1.0),
                    ];
                    let rough = (0.72 + 0.18 * fbm_hi).clamp(0.45, 0.95);
                    let emf = [0.10, 0.22, 0.34, 0.44, 0.52, 0.40];
                    (h, rgb, rough, emf)
                }
                BiomeSurfaceMaterialKind::KarstLimestone => {
                    let vein = (1.0
                        - ((u * 6.0 + fbm_low * 2.4).sin().abs() * 3.0).clamp(0.0, 1.0))
                    .powi(2);
                    let h = 0.55 * fbm_low + 0.30 * fbm_hi - 0.15 * vein;
                    let rgb = [
                        (0.66 + 0.16 * fbm_low + 0.12 * vein).clamp(0.0, 1.0),
                        (0.68 + 0.15 * fbm_low + 0.11 * vein).clamp(0.0, 1.0),
                        (0.65 + 0.14 * fbm_low + 0.10 * vein).clamp(0.0, 1.0),
                    ];
                    let rough = (0.58 + 0.22 * fbm_hi - 0.15 * vein).clamp(0.25, 0.92);
                    let emf = [0.18, 0.42, 0.48, 0.46, 0.54, 0.38];
                    (h, rgb, rough, emf)
                }
                BiomeSurfaceMaterialKind::Basalt => {
                    let vesicle = if fbm_hi > 0.72 { -0.22 } else { 0.0 };
                    let h = (0.50 * fbm_low + 0.50 * fbm_hi + vesicle).clamp(0.0, 1.0);
                    let rgb = [
                        (0.18 + 0.12 * h).clamp(0.0, 1.0),
                        (0.19 + 0.12 * h).clamp(0.0, 1.0),
                        (0.21 + 0.13 * h).clamp(0.0, 1.0),
                    ];
                    let rough = (0.52 + 0.30 * fbm_hi).clamp(0.30, 0.94);
                    let emf = [0.06, 0.11, 0.13, 0.14, 0.17, 0.19];
                    (h, rgb, rough, emf)
                }
                BiomeSurfaceMaterialKind::ForestLitter => {
                    let leaf_patch =
                        ((u * 14.0 + fbm_low * 3.5).cos() * (v * 14.0 - fbm_hi * 2.5).sin()).abs();
                    let h = 0.45 * leaf_patch + 0.35 * fbm_low + 0.20 * fbm_hi;
                    let rgb = [
                        (0.42 + 0.22 * leaf_patch).clamp(0.0, 1.0),
                        (0.36 + 0.18 * fbm_low).clamp(0.0, 1.0),
                        (0.24 + 0.10 * fbm_hi).clamp(0.0, 1.0),
                    ];
                    let rough = (0.78 + 0.16 * (1.0 - leaf_patch)).clamp(0.55, 0.98);
                    let emf = [0.05, 0.12, 0.22, 0.26, 0.44, 0.28];
                    (h, rgb, rough, emf)
                }
            };

            heights[idx] = h;
            let base4 = idx * 4;
            albedo_rgba8[base4] = (rgb[0] * 255.0).round() as u8;
            albedo_rgba8[base4 + 1] = (rgb[1] * 255.0).round() as u8;
            albedo_rgba8[base4 + 2] = (rgb[2] * 255.0).round() as u8;
            albedo_rgba8[base4 + 3] = 255;
            roughness_u8[idx] = (rough * 255.0).round() as u8;
            emf_reflectance_6band[idx] = emf;
        }
    }

    // Derive continuous toroidal tangent-space normals via central height differences.
    let strength = 2.5_f32;
    for y in 0..dim {
        let ym = (y + dim - 1) % dim;
        let yp = (y + 1) % dim;
        for x in 0..dim {
            let xm = (x + dim - 1) % dim;
            let xp = (x + 1) % dim;
            let dh_dx = (heights[y * dim + xp] - heights[y * dim + xm]) * strength;
            let dh_dy = (heights[yp * dim + x] - heights[ym * dim + x]) * strength;
            let nx = -dh_dx;
            let ny = -dh_dy;
            let nz = 1.0_f32;
            let inv_len = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
            let base4 = (y * dim + x) * 4;
            normal_rgba8[base4] = ((nx * inv_len * 0.5 + 0.5) * 255.0).round() as u8;
            normal_rgba8[base4 + 1] = ((ny * inv_len * 0.5 + 0.5) * 255.0).round() as u8;
            normal_rgba8[base4 + 2] = ((nz * inv_len * 0.5 + 0.5) * 255.0).round() as u8;
            normal_rgba8[base4 + 3] = 255;
        }
    }

    let mut hasher = Sha256::new();
    hasher.update([material as u8]);
    hasher.update(resolution.to_le_bytes());
    hasher.update(seed.to_le_bytes());
    hasher.update(&albedo_rgba8);
    hasher.update(&normal_rgba8);
    hasher.update(&roughness_u8);
    for band in &emf_reflectance_6band {
        for v in band {
            hasher.update(v.to_le_bytes());
        }
    }
    let content_sha256: [u8; 32] = hasher.finalize().into();

    Ok(ProceduralPbrMaterialSet {
        material,
        resolution,
        albedo_rgba8,
        normal_rgba8,
        roughness_u8,
        emf_reflectance_6band,
        content_sha256,
    })
}

// ============================================================================
// 3. BiosphereHolosonicSoundscape & Acoustic Niche Partitioning
// ============================================================================

/// Magic prefix byte in packed 64-bit sonic tokens (`0x53` = `'S'`).
pub const SONIC_TOKEN_MAGIC: u8 = 0x53;

/// Ecological/environmental guild band for acoustic niche masking checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AcousticGuildBand {
    AbioticWind,
    AbioticWaterRain,
    CicadaTymbal,
    AnuranChorus,
    AvianVocal,
    InfrasoundFauna,
    ChiropteraEcholocation,
}

/// Spatial acoustic stem emitter in a sector soundscape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticStemEmitter {
    pub emitter_id: u32,
    pub label: String,
    pub guild: AcousticGuildBand,
    pub position_m: [f32; 3],
    pub center_freq_hz: f32,
    pub bandwidth_hz: f32,
    pub base_gain_01: f32,
    pub coherence_radius_m: f32,
    pub origin_quin_hash: u64,
}

/// Environmental parameters modulating diurnal/wind/rain/canopy spatial stem gain.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SoundscapeEnvironmentState {
    pub hour_of_day: f32,
    pub wind_speed_mps: f32,
    pub rain_rate_mm_hr: f32,
    pub canopy_cover_01: f32,
    pub ambient_temp_c: f32,
}

impl Default for SoundscapeEnvironmentState {
    fn default() -> Self {
        Self {
            hour_of_day: 7.0,
            wind_speed_mps: 3.0,
            rain_rate_mm_hr: 0.0,
            canopy_cover_01: 0.6,
            ambient_temp_c: 20.0,
        }
    }
}

/// Packed 64-bit sonic telemetry token and binaural gain payload emitted by [`emit_sonic_token`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SonicTokenPacket {
    pub token_u64: u64,
    pub emitter_id: u32,
    pub origin_quin_hash: u64,
    pub freq_hz: f32,
    pub stereo_pan_lr: [f32; 2],
    pub gain_01: f32,
    pub time_s: f32,
}

/// Emits a packed 64-bit sonic telemetry token compatible with `.q42` acoustic rings.
#[inline]
pub fn emit_sonic_token(
    emitter_id: u32,
    origin_quin_hash: u64,
    freq_hz: f32,
    stereo_pan_lr: [f32; 2],
    gain_01: f32,
    time_s: f32,
) -> SonicTokenPacket {
    let f = freq_hz.max(16.0);
    let midi_float = 69.0 + 12.0 * (f / 440.0).log2();
    let note = midi_float.clamp(0.0, 127.0).round() as u8;
    let vel = (gain_01.clamp(0.0, 1.0) * 127.0).round() as u8;
    let channel = (emitter_id & 0x0F) as u64;
    let delta_time = ((time_s.max(0.0) * 64.0) as u64) & 0xFF;
    let event_type = 3u64; // Parametric
    let token_u64 = delta_time
        | ((event_type & 0x0F) << 8)
        | (channel << 12)
        | (u64::from(note) << 16)
        | (u64::from(vel) << 24)
        | ((u64::from(emitter_id) & 0xFFFF) << 32)
        | (u64::from(SONIC_TOKEN_MAGIC) << 48);

    SonicTokenPacket {
        token_u64,
        emitter_id,
        origin_quin_hash,
        freq_hz,
        stereo_pan_lr,
        gain_01: gain_01.clamp(0.0, 1.0),
        time_s,
    }
}

/// Detected spectral masking collision between two spatially overlapping acoustic emitters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BandOccupancyCollision {
    pub emitter_a: u32,
    pub emitter_b: u32,
    pub guild_a: AcousticGuildBand,
    pub guild_b: AcousticGuildBand,
    pub overlap_hz: f32,
    pub suggested_shift_hz: f32,
}

/// Summary returned by [`BiosphereHolosonicSoundscape::mix_spatial_stems`].
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SoundscapeMixSummary {
    pub active_stem_count: usize,
    pub peak_amplitude: f32,
    pub collision_count: usize,
}

/// Spatial audio stem mixer and acoustic niche partitioning analyzer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiosphereHolosonicSoundscape {
    pub sector_slug: String,
    pub emitters: Vec<AcousticStemEmitter>,
    pub listener_pos_m: [f32; 3],
    pub listener_forward: [f32; 3],
    pub env: SoundscapeEnvironmentState,
}

impl BiosphereHolosonicSoundscape {
    /// Creates an empty soundscape for `sector_slug`.
    pub fn new(sector_slug: impl Into<String>) -> Self {
        Self {
            sector_slug: sector_slug.into(),
            emitters: Vec::new(),
            listener_pos_m: [0.0, 1.6, 0.0],
            listener_forward: [0.0, 0.0, -1.0],
            env: SoundscapeEnvironmentState::default(),
        }
    }

    /// Registers an acoustic stem emitter.
    pub fn add_emitter(&mut self, emitter: AcousticStemEmitter) -> Result<(), &'static str> {
        if !emitter.center_freq_hz.is_finite()
            || emitter.center_freq_hz <= 0.0
            || !emitter.bandwidth_hz.is_finite()
            || emitter.bandwidth_hz <= 0.0
        {
            return Err("Emitter requires positive finite center_freq_hz and bandwidth_hz");
        }
        if self
            .emitters
            .iter()
            .any(|e| e.emitter_id == emitter.emitter_id)
        {
            return Err("Duplicate emitter_id in soundscape");
        }
        self.emitters.push(emitter);
        Ok(())
    }

    /// Computes diurnal/wind/rain/canopy-cover modulation factor for a given guild.
    pub fn guild_activity_weight(&self, guild: AcousticGuildBand) -> f32 {
        let hour = self.env.hour_of_day.rem_euclid(24.0);
        let canopy = self.env.canopy_cover_01.clamp(0.0, 1.0);
        let wind = (self.env.wind_speed_mps.max(0.0) / 14.0).clamp(0.05, 1.0);
        let rain = (self.env.rain_rate_mm_hr.max(0.0) / 20.0).clamp(0.0, 1.0);

        match guild {
            AcousticGuildBand::AbioticWind => (wind * (0.45 + 0.55 * canopy)).clamp(0.0, 1.0),
            AcousticGuildBand::AbioticWaterRain => {
                ((0.35 + 0.65 * rain) * (1.0 - 0.25 * canopy)).clamp(0.0, 1.0)
            }
            AcousticGuildBand::CicadaTymbal => {
                // Warm midday thermal window (~10:00..17:00), gated by ambient temperature > 18 C.
                let temp_gate = ((self.env.ambient_temp_c - 16.0) / 8.0).clamp(0.0, 1.0);
                let day_bell = (-(hour - 13.5).powi(2) / 14.0).exp();
                (temp_gate * day_bell * (1.0 - 0.6 * rain)).clamp(0.0, 1.0)
            }
            AcousticGuildBand::AnuranChorus => {
                // Dusk/nocturnal chorus boosted by moisture/rain.
                let night = if !(7.0..=17.5).contains(&hour) {
                    1.0
                } else {
                    0.15
                };
                (night * (0.45 + 0.55 * rain)).clamp(0.0, 1.0)
            }
            AcousticGuildBand::AvianVocal => {
                // Dawn and dusk choruses.
                let dawn = (-(hour - 6.5).powi(2) / 5.0).exp();
                let dusk = (-(hour - 17.5).powi(2) / 4.5).exp();
                ((0.25 + 0.75 * dawn.max(dusk)) * (1.0 - 0.5 * rain)).clamp(0.0, 1.0)
            }
            AcousticGuildBand::InfrasoundFauna => 0.85,
            AcousticGuildBand::ChiropteraEcholocation => {
                if !(6.0..=18.5).contains(&hour) {
                    (0.9 * (1.0 - 0.5 * rain)).clamp(0.0, 1.0)
                } else {
                    0.05
                }
            }
        }
    }

    /// Detects frequency-band masking collisions among spatially overlapping bioacoustic emitters
    /// (preventing cicada/anuran/avian vocal overlaps).
    pub fn check_band_occupancy_collisions(&self) -> Vec<BandOccupancyCollision> {
        let mut collisions = Vec::new();
        for i in 0..self.emitters.len() {
            for j in (i + 1)..self.emitters.len() {
                let a = &self.emitters[i];
                let b = &self.emitters[j];
                if !is_bioacoustic_guild(a.guild) || !is_bioacoustic_guild(b.guild) {
                    continue;
                }
                let dx = a.position_m[0] - b.position_m[0];
                let dy = a.position_m[1] - b.position_m[1];
                let dz = a.position_m[2] - b.position_m[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist > a.coherence_radius_m + b.coherence_radius_m {
                    continue;
                }

                let a_lo = a.center_freq_hz - a.bandwidth_hz * 0.5;
                let a_hi = a.center_freq_hz + a.bandwidth_hz * 0.5;
                let b_lo = b.center_freq_hz - b.bandwidth_hz * 0.5;
                let b_hi = b.center_freq_hz + b.bandwidth_hz * 0.5;
                let overlap = a_hi.min(b_hi) - a_lo.max(b_lo);
                if overlap > 0.0 {
                    let shift = a_hi + b.bandwidth_hz * 0.5 + 80.0 - b.center_freq_hz;
                    collisions.push(BandOccupancyCollision {
                        emitter_a: a.emitter_id,
                        emitter_b: b.emitter_id,
                        guild_a: a.guild,
                        guild_b: b.guild,
                        overlap_hz: overlap,
                        suggested_shift_hz: shift,
                    });
                }
            }
        }
        collisions
    }

    /// Suggests the nearest uncolliding center frequency near `desired_hz` for `bandwidth_hz`.
    pub fn suggest_non_colliding_freq_hz(
        &self,
        desired_hz: f32,
        bandwidth_hz: f32,
        _guild: AcousticGuildBand,
    ) -> f32 {
        let bw = bandwidth_hz.max(20.0);
        let step = (bw * 0.5).max(50.0);
        for k in 0..64 {
            let candidates = if k == 0 {
                [desired_hz, desired_hz]
            } else {
                [
                    desired_hz + k as f32 * step,
                    (desired_hz - k as f32 * step).max(20.0),
                ]
            };
            for &cand in &candidates {
                let lo = cand - bw * 0.5;
                let hi = cand + bw * 0.5;
                let clear = self.emitters.iter().all(|e| {
                    if !is_bioacoustic_guild(e.guild) {
                        return true;
                    }
                    let e_lo = e.center_freq_hz - e.bandwidth_hz * 0.5;
                    let e_hi = e.center_freq_hz + e.bandwidth_hz * 0.5;
                    hi <= e_lo || lo >= e_hi
                });
                if clear {
                    return cand;
                }
            }
        }
        desired_hz
    }

    /// Computes listener right axis from `listener_forward` and world up `[0, 1, 0]`.
    fn listener_right(&self) -> [f32; 3] {
        let f = self.listener_forward;
        let rx = -f[2];
        let rz = f[0];
        let len = (rx * rx + rz * rz).sqrt();
        if len > 1e-6 {
            [rx / len, 0.0, rz / len]
        } else {
            [1.0, 0.0, 0.0]
        }
    }

    /// Synthesizes and mixes spatialized stereo stems into `out_l` and `out_r`.
    pub fn mix_spatial_stems(
        &self,
        time_s: f32,
        sample_rate_hz: f32,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) -> SoundscapeMixSummary {
        let len = out_l.len().min(out_r.len());
        out_l[..len].fill(0.0);
        out_r[..len].fill(0.0);
        if len == 0 || sample_rate_hz <= 0.0 {
            return SoundscapeMixSummary::default();
        }

        let right = self.listener_right();
        let canopy_atten = 1.0 - 0.35 * self.env.canopy_cover_01.clamp(0.0, 1.0);
        let mut active_stem_count = 0usize;

        for em in &self.emitters {
            let dx = em.position_m[0] - self.listener_pos_m[0];
            let dy = em.position_m[1] - self.listener_pos_m[1];
            let dz = em.position_m[2] - self.listener_pos_m[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist > em.coherence_radius_m.max(1.0) {
                continue;
            }
            let dist_gain = 1.0 / (1.0 + 0.08 * dist);
            let activity = self.guild_activity_weight(em.guild);
            let gain = (em.base_gain_01 * activity * dist_gain * canopy_atten).clamp(0.0, 1.0);
            if gain <= 1e-4 {
                continue;
            }
            active_stem_count += 1;

            let inv_d = if dist > 1e-4 { 1.0 / dist } else { 0.0 };
            let pan = (dx * inv_d * right[0] + dz * inv_d * right[2]).clamp(-1.0, 1.0);
            let pan_l = ((1.0 - pan) * 0.5).sqrt();
            let pan_r = ((1.0 + pan) * 0.5).sqrt();

            for i in 0..len {
                let t = time_s + (i as f32) / sample_rate_hz;
                let s = (TAU * em.center_freq_hz * t).sin() * gain;
                out_l[i] += s * pan_l;
                out_r[i] += s * pan_r;
            }
        }

        let mut peak = 0.0_f32;
        for i in 0..len {
            out_l[i] = out_l[i].clamp(-1.0, 1.0);
            out_r[i] = out_r[i].clamp(-1.0, 1.0);
            peak = peak.max(out_l[i].abs()).max(out_r[i].abs());
        }

        SoundscapeMixSummary {
            active_stem_count,
            peak_amplitude: peak,
            collision_count: self.check_band_occupancy_collisions().len(),
        }
    }

    /// Emits [`SonicTokenPacket`] events for all currently audible spatial stems.
    pub fn emit_tokens_for_active_stems(&self, time_s: f32) -> Vec<SonicTokenPacket> {
        let right = self.listener_right();
        let canopy_atten = 1.0 - 0.35 * self.env.canopy_cover_01.clamp(0.0, 1.0);
        let mut packets = Vec::new();
        for em in &self.emitters {
            let dx = em.position_m[0] - self.listener_pos_m[0];
            let dy = em.position_m[1] - self.listener_pos_m[1];
            let dz = em.position_m[2] - self.listener_pos_m[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist > em.coherence_radius_m.max(1.0) {
                continue;
            }
            let gain = (em.base_gain_01 * self.guild_activity_weight(em.guild) * canopy_atten
                / (1.0 + 0.08 * dist))
                .clamp(0.0, 1.0);
            if gain <= 1e-4 {
                continue;
            }
            let inv_d = if dist > 1e-4 { 1.0 / dist } else { 0.0 };
            let pan = (dx * inv_d * right[0] + dz * inv_d * right[2]).clamp(-1.0, 1.0);
            let pan_lr = [((1.0 - pan) * 0.5).sqrt(), ((1.0 + pan) * 0.5).sqrt()];
            packets.push(emit_sonic_token(
                em.emitter_id,
                em.origin_quin_hash,
                em.center_freq_hz,
                pan_lr,
                gain,
                time_s,
            ));
        }
        packets
    }
}

#[inline]
const fn is_bioacoustic_guild(guild: AcousticGuildBand) -> bool {
    matches!(
        guild,
        AcousticGuildBand::CicadaTymbal
            | AcousticGuildBand::AnuranChorus
            | AcousticGuildBand::AvianVocal
            | AcousticGuildBand::InfrasoundFauna
            | AcousticGuildBand::ChiropteraEcholocation
    )
}

// ============================================================================
// 4. BiospherePackStreamer Chunk Hydration State Machine
// ============================================================================

/// Progressive delivery tier ordering semantic/procedural data before LOD meshes and mip0 textures.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StreamPriorityTier {
    Tier0SemanticAndProcedural = 0,
    Tier1MidLodMeshes = 1,
    Tier2HighPolyAndMip0 = 2,
}

/// Lifecycle state of a scheduled chunk/entry inside [`BiospherePackStreamer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HydrationChunkState {
    Queued,
    InFlight,
    VerifiedResident,
    FailedIntegrity,
}

/// One planned chunk hydration entry scheduled by tier and byte offset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkHydrationEntry {
    pub key: String,
    pub kind: String,
    pub tier: StreamPriorityTier,
    pub offset: u64,
    pub length: u64,
    pub expected_sha256: [u8; 32],
    pub state: HydrationChunkState,
}

/// Completion receipt returned when [`BiospherePackStreamer::step_hydration_frame`] advances entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydrationReceipt {
    pub key: String,
    pub tier: StreamPriorityTier,
    pub bytes_processed: u64,
    pub state: HydrationChunkState,
}

/// Budget-governed progressive chunk hydration state machine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiospherePackStreamer {
    pub holder_did_hash: u64,
    pub fuel_remaining: u64,
    pub byte_budget_remaining: u64,
    pub entries: Vec<ChunkHydrationEntry>,
    pub tier0_completed: usize,
    pub tier1_completed: usize,
    pub tier2_completed: usize,
    pub total_bytes_admitted: u64,
}

impl BiospherePackStreamer {
    /// Creates a governed chunk streamer with explicit fuel and byte budgets.
    pub fn new(holder_did_hash: u64, fuel_budget: u64, byte_budget: u64) -> Self {
        Self {
            holder_did_hash,
            fuel_remaining: fuel_budget,
            byte_budget_remaining: byte_budget,
            entries: Vec::new(),
            tier0_completed: 0,
            tier1_completed: 0,
            tier2_completed: 0,
            total_bytes_admitted: 0,
        }
    }

    /// Classifies an entry key/kind into its progressive hydration priority tier.
    pub fn classify_tier(key: &str, kind: &str) -> StreamPriorityTier {
        let lk = key.to_ascii_lowercase();
        let lkind = kind.to_ascii_lowercase();
        if lkind == "q42"
            || lkind == "manifest"
            || lkind.contains("cbor")
            || lk.ends_with(".q42")
            || lk.contains("manifest")
        {
            StreamPriorityTier::Tier0SemanticAndProcedural
        } else if lk.contains("lod1") || lk.contains("lod2") {
            StreamPriorityTier::Tier1MidLodMeshes
        } else if lkind == "ktx2" || lkind == "p64" || lk.contains("lod0") {
            StreamPriorityTier::Tier2HighPolyAndMip0
        } else {
            StreamPriorityTier::Tier1MidLodMeshes
        }
    }

    /// Enqueues a chunk/entry and sorts the schedule strictly by `(tier, offset)`.
    pub fn enqueue_chunk(
        &mut self,
        key: impl Into<String>,
        kind: impl Into<String>,
        offset: u64,
        length: u64,
        expected_sha256: [u8; 32],
    ) -> Result<(), &'static str> {
        let key = key.into();
        let kind = kind.into();
        if key.is_empty() || length == 0 {
            return Err("Hydration entry requires non-empty key and positive length");
        }
        if self.entries.iter().any(|e| e.key == key) {
            return Err("Duplicate hydration entry key");
        }
        let tier = Self::classify_tier(&key, &kind);
        self.entries.push(ChunkHydrationEntry {
            key,
            kind,
            tier,
            offset,
            length,
            expected_sha256,
            state: HydrationChunkState::Queued,
        });
        self.entries
            .sort_by_key(|e| (e.tier, e.offset, e.key.clone()));
        Ok(())
    }

    /// Transitions the next up to `max_tasks` queued entries into `InFlight` within fuel/byte budgets.
    pub fn dispatch_in_flight(&mut self, max_tasks: usize) -> Vec<String> {
        let mut dispatched = Vec::new();
        for entry in &mut self.entries {
            if dispatched.len() >= max_tasks {
                break;
            }
            if entry.state != HydrationChunkState::Queued {
                continue;
            }
            if self.fuel_remaining == 0 || self.byte_budget_remaining < entry.length {
                continue;
            }
            self.fuel_remaining -= 1;
            self.byte_budget_remaining -= entry.length;
            entry.state = HydrationChunkState::InFlight;
            dispatched.push(entry.key.clone());
        }
        dispatched
    }

    /// Verifies arrived payload bytes for `key` against length and SHA-256, updating resident state.
    pub fn admit_chunk_bytes(
        &mut self,
        key: &str,
        arrived_bytes: &[u8],
    ) -> Result<HydrationReceipt, &'static str> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.key == key)
            .ok_or("Unknown hydration entry key")?;
        if arrived_bytes.len() as u64 != entry.length {
            entry.state = HydrationChunkState::FailedIntegrity;
            return Err("Arrived chunk length mismatch");
        }
        let digest: [u8; 32] = Sha256::digest(arrived_bytes).into();
        if digest != entry.expected_sha256 {
            entry.state = HydrationChunkState::FailedIntegrity;
            return Err("Arrived chunk SHA-256 verification failed");
        }
        entry.state = HydrationChunkState::VerifiedResident;
        self.total_bytes_admitted += entry.length;
        match entry.tier {
            StreamPriorityTier::Tier0SemanticAndProcedural => self.tier0_completed += 1,
            StreamPriorityTier::Tier1MidLodMeshes => self.tier1_completed += 1,
            StreamPriorityTier::Tier2HighPolyAndMip0 => self.tier2_completed += 1,
        }
        Ok(HydrationReceipt {
            key: entry.key.clone(),
            tier: entry.tier,
            bytes_processed: entry.length,
            state: HydrationChunkState::VerifiedResident,
        })
    }

    /// Convenience frame step: dispatches up to `max_tasks` queued entries and admits matching payloads.
    pub fn step_hydration_frame<F>(
        &mut self,
        max_tasks: usize,
        mut fetch_bytes: F,
    ) -> Vec<HydrationReceipt>
    where
        F: FnMut(&str) -> Option<Vec<u8>>,
    {
        let keys = self.dispatch_in_flight(max_tasks);
        let mut receipts = Vec::with_capacity(keys.len());
        for key in keys {
            let Some(bytes) = fetch_bytes(&key) else {
                continue;
            };
            if let Ok(receipt) = self.admit_chunk_bytes(&key, &bytes) {
                receipts.push(receipt);
            } else if let Some(entry) = self.entries.iter().find(|e| e.key == key) {
                receipts.push(HydrationReceipt {
                    key: entry.key.clone(),
                    tier: entry.tier,
                    bytes_processed: 0,
                    state: entry.state,
                });
            }
        }
        receipts
    }

    /// Returns counts of `(queued, in_flight, verified_resident, failed_integrity)`.
    pub fn state_counts(&self) -> (usize, usize, usize, usize) {
        let mut q = 0;
        let mut f = 0;
        let mut v = 0;
        let mut err = 0;
        for e in &self.entries {
            match e.state {
                HydrationChunkState::Queued => q += 1,
                HydrationChunkState::InFlight => f += 1,
                HydrationChunkState::VerifiedResident => v += 1,
                HydrationChunkState::FailedIntegrity => err += 1,
            }
        }
        (q, f, v, err)
    }
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn test_perspective_matrix() -> [[f32; 4]; 4] {
        [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -1.010_101, -1.0],
            [0.0, 0.0, -1.010_101, 0.0],
        ]
    }

    #[test]
    fn sector_scene_graph_culls_and_computes_deterministic_sha256() {
        let mut g1 = BiosphereSectorSceneGraph::new("alpha-sector");
        let arch = ArchetypeRefEntry {
            archetype_id: 1,
            archetype_slug: "canopy-tree".into(),
            taxon_or_class_iri_hash: 0xABCD,
            archetype_sha256: [0x42; 32],
            bounding_radius_m: 4.0,
            lod_distances_m: [30.0, 90.0, 220.0],
            override_flags: 0x03,
        };
        g1.register_archetype(arch.clone()).unwrap();

        let front = TransformInstance6Dof::from_translation_axis_angle(
            10,
            1,
            [0.0, 0.0, -25.0],
            [0.0, 1.0, 0.0],
            0.5,
            [1.0, 1.0, 1.0],
        );
        let behind = TransformInstance6Dof::from_translation_axis_angle(
            11,
            1,
            [0.0, 0.0, 25.0],
            [0.0, 1.0, 0.0],
            0.0,
            [1.0, 1.0, 1.0],
        );
        g1.spawn_instance(front.clone()).unwrap();
        g1.spawn_instance(behind.clone()).unwrap();
        g1.set_physiological_override(PhysiologicalOverrideRecord {
            instance_id: 10,
            growth_progress_01: 0.85,
            hydration_permill: 780,
            damage_permill: 10,
            thermal_kelvin: 295.0,
            pigment_stress_01: 0.05,
            spectral_shift_nm: 0.0,
        })
        .unwrap();

        let frustum = CullFrustum::from_view_proj(&test_perspective_matrix(), 500.0);
        let visible = g1.cull_frustum_and_distance([0.0, 0.0, 0.0], &frustum);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].instance_id, 10);
        assert_eq!(visible[0].lod_tier, 0);
        assert!(visible[0].has_iovr_override);

        // Order-independent deterministic SHA-256 check.
        let mut g2 = BiosphereSectorSceneGraph::new("alpha-sector");
        g2.register_archetype(arch).unwrap();
        g2.spawn_instance(behind).unwrap();
        g2.spawn_instance(front).unwrap();
        g2.set_physiological_override(PhysiologicalOverrideRecord {
            instance_id: 10,
            growth_progress_01: 0.85,
            hydration_permill: 780,
            damage_permill: 10,
            thermal_kelvin: 295.0,
            pigment_stress_01: 0.05,
            spectral_shift_nm: 0.0,
        })
        .unwrap();
        assert_eq!(g1.manifest_sha256_digest(), g2.manifest_sha256_digest());
    }

    #[test]
    fn procedural_pbr_maps_synthesize_all_six_biome_substrates() {
        let kinds = [
            BiomeSurfaceMaterialKind::SclerophyllBark,
            BiomeSurfaceMaterialKind::GraniteLichen,
            BiomeSurfaceMaterialKind::HawkesburySandstone,
            BiomeSurfaceMaterialKind::KarstLimestone,
            BiomeSurfaceMaterialKind::Basalt,
            BiomeSurfaceMaterialKind::ForestLitter,
        ];
        let mut digests = BTreeSet::new();
        for kind in kinds {
            let maps = synthesize_biome_pbr_maps(kind, 16, 42).unwrap();
            assert_eq!(maps.albedo_rgba8.len(), 16 * 16 * 4);
            assert_eq!(maps.normal_rgba8.len(), 16 * 16 * 4);
            assert_eq!(maps.roughness_u8.len(), 16 * 16);
            assert_eq!(maps.emf_reflectance_6band.len(), 16 * 16);
            assert!(maps.normal_rgba8.chunks_exact(4).all(|n| n[2] > 128));
            assert!(digests.insert(maps.content_sha256));
        }
        assert_eq!(digests.len(), 6);
    }

    #[test]
    fn holosonic_soundscape_detects_masking_collisions_and_mixes_stems() {
        let mut scape = BiosphereHolosonicSoundscape::new("riparian-gorge");
        scape
            .add_emitter(AcousticStemEmitter {
                emitter_id: 1,
                label: "Cicada Chorus".into(),
                guild: AcousticGuildBand::CicadaTymbal,
                position_m: [4.0, 2.0, 0.0],
                center_freq_hz: 4300.0,
                bandwidth_hz: 600.0,
                base_gain_01: 0.9,
                coherence_radius_m: 60.0,
                origin_quin_hash: 0x1111,
            })
            .unwrap();
        scape
            .add_emitter(AcousticStemEmitter {
                emitter_id: 2,
                label: "Avian Whistle".into(),
                guild: AcousticGuildBand::AvianVocal,
                position_m: [-3.0, 3.0, -2.0],
                center_freq_hz: 4200.0,
                bandwidth_hz: 400.0,
                base_gain_01: 0.8,
                coherence_radius_m: 60.0,
                origin_quin_hash: 0x2222,
            })
            .unwrap();

        let collisions = scape.check_band_occupancy_collisions();
        assert_eq!(collisions.len(), 1);
        assert!(collisions[0].overlap_hz > 0.0);

        let clear_hz =
            scape.suggest_non_colliding_freq_hz(4200.0, 400.0, AcousticGuildBand::AnuranChorus);
        assert!((clear_hz - 4200.0).abs() >= 300.0);

        scape.env.hour_of_day = 13.5;
        scape.env.ambient_temp_c = 26.0;
        let mut l = [0.0_f32; 128];
        let mut r = [0.0_f32; 128];
        let summary = scape.mix_spatial_stems(0.0, 48_000.0, &mut l, &mut r);
        assert!(summary.active_stem_count >= 1);
        assert!(summary.peak_amplitude > 0.01);

        let tokens = scape.emit_tokens_for_active_stems(0.25);
        assert!(!tokens.is_empty());
        assert_eq!((tokens[0].token_u64 >> 48) as u8, SONIC_TOKEN_MAGIC);
    }

    #[test]
    fn pack_streamer_orders_tiers_and_verifies_sha256() {
        let p_q42 = b"semantic-graph-slice".to_vec();
        let p_lod2 = vec![0x22u8; 64];
        let p_lod0 = vec![0x99u8; 128];
        let h_q42: [u8; 32] = Sha256::digest(&p_q42).into();
        let h_lod2: [u8; 32] = Sha256::digest(&p_lod2).into();
        let h_lod0: [u8; 32] = Sha256::digest(&p_lod0).into();

        let mut payloads = BTreeMap::new();
        payloads.insert("sector.q42".to_string(), p_q42);
        payloads.insert("mesh_lod2.10d".to_string(), p_lod2);
        payloads.insert("mesh_lod0.10d".to_string(), p_lod0);

        let mut streamer = BiospherePackStreamer::new(0xCAFE, 10, 4096);
        streamer
            .enqueue_chunk("mesh_lod0.10d", "10d", 512, 128, h_lod0)
            .unwrap();
        streamer
            .enqueue_chunk("mesh_lod2.10d", "10d", 256, 64, h_lod2)
            .unwrap();
        streamer
            .enqueue_chunk("sector.q42", "q42", 64, 20, h_q42)
            .unwrap();

        assert_eq!(streamer.entries[0].key, "sector.q42");
        assert_eq!(streamer.entries[1].key, "mesh_lod2.10d");
        assert_eq!(streamer.entries[2].key, "mesh_lod0.10d");

        let receipts = streamer.step_hydration_frame(2, |k| payloads.get(k).cloned());
        assert_eq!(receipts.len(), 2);
        assert_eq!(
            receipts[0].tier,
            StreamPriorityTier::Tier0SemanticAndProcedural
        );
        assert_eq!(receipts[1].tier, StreamPriorityTier::Tier1MidLodMeshes);

        let (_, _, verified, failed) = streamer.state_counts();
        assert_eq!(verified, 2);
        assert_eq!(failed, 0);

        // Corrupt Tier 2 bytes must fail integrity cleanly.
        streamer.dispatch_in_flight(1);
        assert!(
            streamer
                .admit_chunk_bytes("mesh_lod0.10d", &[0x00u8; 128])
                .is_err()
        );
        assert_eq!(streamer.state_counts(), (0, 0, 2, 1));
    }
}
