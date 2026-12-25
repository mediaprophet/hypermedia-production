//! Two-Level BLAS/TLAS Orthographic Multi-Band EMF Impostor Baker.
//!
//! Bakes `12 x 12` (144 views, configurable) hemi-octahedral orthographic atlases
//! over massive multi-instance botanical crowns and complex assemblies (`250,000+`
//! instances / `2M+` effective triangles in `< 50 MiB` host RAM) into 64-byte-aligned
//! `IMPO` v2 sections (`G0`, `G1`, `G2`, `E0`, `E1`, `E2`) paired with companion
//! `Q42EMF64` v4 spectral/epistemic envelopes, while preserving legacy `IMPO` v1
//! compatibility for static and non-static `cluster.rs` callers.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use qualia_core_db::bundle::semantic_model::hmc_entry_key_iri;
#[cfg(test)]
use qualia_core_db::container_10d::ShadingModel;
use qualia_core_db::container_10d::{
    decode_archetype_ref_record, decode_impostor_section, decode_impostor_section_v2,
    decode_instance_batch_into, decode_instance_overrides_with_physiology_into,
    encode_impostor_section, encode_impostor_section_v2, encode_oct16_normal,
    hemi_octahedral_decode, impostor_v2_encoded_len, sample_impostor_blend_weights,
    unsplit_block_planes_8b_16b, ImpostorAtlasMiniHeader, ImpostorBlockCodec,
    ImpostorPlaneDescriptorV2, ImpostorPlaneInputV2, ImpostorPlaneKind, ImpostorSectionV2Header,
    InstanceBatchRecord, MaterialRecord, OpacityMode, PhysiologicalEmfOverride8,
    TypedFieldRecord, TypedPayloadResolver, FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_INSTANCE_BATCH,
    FIELD_KIND_INSTANCE_OVERRIDES, FLAG_DEPTH_IN_ALPHA, FLAG_HEMI_OCTAHEDRAL,
    FLAG_PBR_METALLIC_ROUGHNESS, IMPOSTOR_MINI_HEADER_SIZE, IMPOSTOR_PLANE_FLAG_NONE,
    IMPOSTOR_PLANE_FLAG_SPLIT_16B, IMPOSTOR_PLANE_FLAG_ZSTD, IMPOSTOR_SECTION_VERSION, MAGIC_IMPO,
    MANIFOLD_IDENTITY_V2_MAX_FIELDS, MAX_IMPOSTOR_PLANES_V2, MAX_INSTANCE_SSM_COEFFS,
    QAP_IMPOSTOR_PLANE_ALIGN,
};
#[cfg(not(target_arch = "wasm32"))]
use qualia_core_db::container_10d::{compress_split_blocks_zstd, decompress_split_blocks_zstd};
use qualia_core_db::etalon_render::spectral::lut::invert_srgb_to_coeffs;
use qualia_core_db::etalon_render::spectral::{EmfBandValidityMask, EmfEpistemicSourceClass};
use qualia_core_db::etalon_render::texture_codec::block_encode_simd::{
    compressed_16b_byte_len, encode_bc3_image_into, encode_bc5_image_into,
    encode_eac_rg11_image_into, encode_etc2_rgba8_image_into, psnr_u11_pairs, psnr_u8_channels,
};
use qualia_core_db::etalon_render::texture_codec::transcode::{
    decode_bc5_image_into, decode_compressed_image_to_rgba8, decode_eac_rg11_image_into,
    CompressedBlockFormat,
};
use qualia_core_db::etalon_render::vegetation::{
    pack_lwir_emissivity_dt, pack_physiological_override_8b, LeafEconomicsProfile,
    LeafEmfSurfaceSpectrum, LeafOpticalBiophysicsParams,
};
use qualia_core_db::q42::emf_profiles::{
    write_extended_envelope, ExtendedModeSpec, FieldClock, FieldFrame, FieldProvenance,
    FieldWriteLimits, SpectralAxisSpec,
};
use qualia_core_db::q42::field_semantics::{NodeState, Scratch as EmfSemanticsScratch};
use qualia_core_db::render::compile_10d::inject_or_replace_impostor_section_10d;
use qualia_core_db::render::portal_load_10d::{
    decode_load_10d, decode_load_10d_with_emf, LoadedImpostorSection,
};
use qualia_core_db::render::skeletal::{valid_motor, Motor};
use sha2::{Digest, Sha256};

use super::*;
use crate::artifact::FieldLattice;
use crate::hmc_pack_and_diff::encoded_resource;
use crate::{boolean, count, number, required, text, vector, TypedArtifact};

const BVH_LEAF_CAPACITY: usize = 4;
const AABB_EXPAND_EPS: f32 = 1.0e-4;
const DEFAULT_BAKE_GRID: usize = 12;
const DEFAULT_BAKE_RESOLUTION: usize = 64;
const DEFAULT_AA_SAMPLES: usize = 4;
const MAX_HOLD_VIEWS: usize = 24;

/// Vulkan `EXPERIMENTAL_RAY_QUERY` WGSL compute shader for GPU-accelerated
/// two-level BLAS/TLAS orthographic multi-band EMF impostor baking.
///
/// Uses Etalon's `enable etalon_ray_query;` extension and four hemispherical
/// visibility ray-queries per covered sample alongside candidate alpha-cutout tests.
pub const IMPOSTOR_ORTHO_RAYQUERY_WGSL: &str = r#"enable etalon_ray_query;

struct BakeOrthoUniform {
    sphere_center_radius: vec4<f32>,
    grid_params: vec4<u32>,
    crop_uv_bounds: vec4<f32>,
}

struct OrganEmfDescriptor {
    e0_visible: vec4<f32>,
    e1_bio_optical: vec4<f32>,
    e2_polarimetric_rf: vec4<f32>,
    sggx_and_flags: vec4<f32>,
}

struct ImpostorBakeTexel {
    g0_depth_cov_g1_norm: vec4<f32>,
    g2_vis_ao: vec4<f32>,
    e0_basis: vec4<f32>,
    e1_bio: vec4<f32>,
    e2_pol: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u_bake: BakeOrthoUniform;
@group(0) @binding(1) var crown_tlas: acceleration_structure;
@group(0) @binding(2) var<storage, read> organ_descriptors: array<OrganEmfDescriptor>;
@group(0) @binding(3) var<storage, read_write> out_texels: array<ImpostorBakeTexel>;

fn hemi_octahedral_decode(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.0 - vec2<f32>(1.0, 1.0);
    let x = (p.x + p.y) * 0.5;
    let y = (p.y - p.x) * 0.5;
    let z = 1.0 - abs(x) - abs(y);
    let raw = vec3<f32>(x, y, max(z, 0.0));
    let len = length(raw);
    return select(vec3<f32>(0.0, 0.0, 1.0), raw / len, len > 1e-6);
}

fn oct_encode_unorm(n_in: vec3<f32>) -> vec2<f32> {
    let n = normalize(n_in);
    let l1 = abs(n.x) + abs(n.y) + abs(n.z);
    var uv = n.xy / max(l1, 1e-6);
    if (n.z < 0.0) {
        let sx = select(-1.0, 1.0, uv.x >= 0.0);
        let sy = select(-1.0, 1.0, uv.y >= 0.0);
        uv = vec2<f32>((1.0 - abs(uv.y)) * sx, (1.0 - abs(uv.x)) * sy);
    }
    return clamp(uv * 0.5 + vec2<f32>(0.5, 0.5), vec2<f32>(0.0), vec2<f32>(1.0));
}

fn hemisphere_cone_dir(idx: u32) -> vec3<f32> {
    switch idx {
        case 0u: { return normalize(vec3<f32>(0.0, 0.25, 0.9682)); }
        case 1u: { return normalize(vec3<f32>(0.62, 0.22, 0.7534)); }
        case 2u: { return normalize(vec3<f32>(-0.62, 0.22, 0.7534)); }
        default: { return normalize(vec3<f32>(0.0, -0.58, 0.8146)); }
    }
}

fn trace_visibility_cone(origin: vec3<f32>, dir: vec3<f32>, t_max: f32) -> f32 {
    var rq: ray_query;
    rayQueryInitialize(
        &rq,
        crown_tlas,
        RayDesc(
            RAY_FLAG_TERMINATE_ON_FIRST_HIT | RAY_FLAG_FORCE_OPAQUE,
            0xFFu,
            0.002,
            t_max,
            origin,
            dir
        )
    );
    while (rayQueryProceed(&rq)) {}
    let hit = rayQueryGetCommittedIntersection(&rq);
    return select(0.0, 1.0, hit.kind == RAY_QUERY_INTERSECTION_NONE);
}

@compute @workgroup_size(8, 8, 1)
fn bake_ortho_emf_tile(@builtin(global_invocation_id) gid: vec3<u32>) {
    let grid_dim = max(u_bake.grid_params.x, 2u);
    let crop_w = max(u_bake.grid_params.z, 1u);
    let crop_h = max(u_bake.grid_params.w, 1u);
    let atlas_w = grid_dim * crop_w;
    let atlas_h = grid_dim * crop_h;
    if (gid.x >= atlas_w || gid.y >= atlas_h) {
        return;
    }

    let vx = gid.x / crop_w;
    let vy = gid.y / crop_h;
    let tx = gid.x % crop_w;
    let ty = gid.y % crop_h;

    let grid_uv = vec2<f32>(f32(vx), f32(vy)) / f32(grid_dim - 1u);
    let dir = hemi_octahedral_decode(grid_uv);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), dir.z < 0.99999);
    let right = normalize(cross(up_ref, dir));
    let up = cross(dir, right);

    let radius = max(u_bake.sphere_center_radius.w, 1e-4);
    let center = u_bake.sphere_center_radius.xyz;
    let norm_u = (f32(tx) + 0.5) / f32(crop_w) - 0.5;
    let norm_v = 0.5 - (f32(ty) + 0.5) / f32(crop_h);
    let world_origin = center
        + right * (norm_u * 2.0 * radius * u_bake.crop_uv_bounds.z)
        + up * (norm_v * 2.0 * radius * u_bake.crop_uv_bounds.w)
        + dir * radius;

    var rq: ray_query;
    rayQueryInitialize(
        &rq,
        crown_tlas,
        RayDesc(0x00u, 0xFFu, 0.0, 2.0 * radius, world_origin, -dir)
    );
    while (rayQueryProceed(&rq)) {
        let cand = rayQueryGetCandidateIntersection(&rq);
        if (cand.kind == RAY_QUERY_INTERSECTION_TRIANGLE) {
            let desc = organ_descriptors[cand.instance_index];
            let keep = desc.sggx_and_flags.w < 0.5 || (cand.barycentrics.x + cand.barycentrics.y) > desc.sggx_and_flags.z;
            if (keep) {
                rayQueryConfirmIntersection(&rq);
            }
        }
    }

    let hit = rayQueryGetCommittedIntersection(&rq);
    let out_idx = gid.y * atlas_w + gid.x;
    if (hit.kind == RAY_QUERY_INTERSECTION_NONE) {
        out_texels[out_idx] = ImpostorBakeTexel(
            vec4<f32>(1.0, 0.0, 0.5, 0.5),
            vec4<f32>(1.0),
            vec4<f32>(0.0),
            vec4<f32>(0.0),
            vec4<f32>(0.5, 0.5, 0.0, 0.0)
        );
        return;
    }

    let desc = organ_descriptors[hit.instance_index];
    let hit_pos = world_origin - dir * hit.t;
    let world_n = normalize(hit.object_to_world * vec4<f32>(0.0, 0.0, 1.0, 0.0));
    let n_vis = select(-world_n, world_n, dot(world_n, dir) >= 0.0);
    let oct_n = oct_encode_unorm(n_vis);
    let cone_origin = hit_pos + n_vis * (0.004 * radius);
    let vis0 = trace_visibility_cone(cone_origin, hemisphere_cone_dir(0u), 2.0 * radius);
    let vis1 = trace_visibility_cone(cone_origin, hemisphere_cone_dir(1u), 2.0 * radius);
    let vis2 = trace_visibility_cone(cone_origin, hemisphere_cone_dir(2u), 2.0 * radius);
    let vis3 = trace_visibility_cone(cone_origin, hemisphere_cone_dir(3u), 2.0 * radius);
    let depth_norm = clamp(hit.t / (2.0 * radius), 0.0, 1.0);

    out_texels[out_idx] = ImpostorBakeTexel(
        vec4<f32>(depth_norm, 1.0, oct_n.x, oct_n.y),
        vec4<f32>(vis0, vis1, vis2, vis3),
        desc.e0_visible,
        desc.e1_bio_optical,
        desc.e2_polarimetric_rf
    );
}
"#;

/// Parse and validate [`IMPOSTOR_ORTHO_RAYQUERY_WGSL`] with Etalon's Prism
/// frontend and `Capabilities::RAY_QUERY`.
#[cfg(not(target_arch = "wasm32"))]
pub fn validate_impostor_rayquery_wgsl() -> Result<(), String> {
    let module = etalon::prism::front::wgsl::parse_str(IMPOSTOR_ORTHO_RAYQUERY_WGSL).map_err(|err| {
        let wrapped = etalon::prism::error::ShaderError {
            source: IMPOSTOR_ORTHO_RAYQUERY_WGSL.to_owned(),
            label: Some("IMPOSTOR_ORTHO_RAYQUERY_WGSL".to_owned()),
            inner: Box::new(err),
        };
        format!("{wrapped}")
    })?;
    let mut validator = etalon::prism::valid::Validator::new(
        etalon::prism::valid::ValidationFlags::all(),
        etalon::prism::valid::Capabilities::RAY_QUERY,
    );
    validator.validate(&module).map_err(|err| {
        let wrapped = etalon::prism::error::ShaderError {
            source: IMPOSTOR_ORTHO_RAYQUERY_WGSL.to_owned(),
            label: Some("IMPOSTOR_ORTHO_RAYQUERY_WGSL".to_owned()),
            inner: err,
        };
        format!("{wrapped}")
    })?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn validate_impostor_rayquery_wgsl() -> Result<(), String> {
    Ok(())
}

/// Compact 32-byte pre-order BVH node shared by Level-1 BLAS archetypes and Level-2 TLAS crowns.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct BvhNode {
    pub bounds_min: [f32; 3],
    /// When `prim_count == 0`, index of the right child node (left is `node_idx + 1`).
    /// When `prim_count > 0`, start index into the primitive indirection buffer.
    pub payload: u32,
    pub bounds_max: [f32; 3],
    /// `0` = internal node, `> 0` = leaf primitive count.
    pub prim_count: u32,
}

const _: () = assert!(core::mem::size_of::<BvhNode>() == 32);

/// Compact 48-byte `INST` record in Level-2 TLAS supporting `250,000+` instances in `< 50 MiB` RAM.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct OrganInstance {
    pub rotation_xyzw: [f32; 4],
    pub translation: [f32; 3],
    pub scale: f32,
    pub archetype_idx: u16,
    pub material_override: u16,
    pub physio_override_8b: [u16; 4],
    pub seed: u32,
}

const _: () = assert!(core::mem::size_of::<OrganInstance>() == 48);

/// Multi-band surface optical & SGGX microflake material bound to a triangle or instance override.
#[derive(Clone, Debug)]
pub struct OrganMaterialEmf {
    pub spectrum: LeafEmfSurfaceSpectrum,
    pub epistemic_class: EmfEpistemicSourceClass,
    pub band_validity_mask: EmfBandValidityMask,
    pub opacity_mode: OpacityMode,
    pub double_sided: bool,
    pub alpha_cutoff: f32,
    pub base_color: [f32; 4],
    pub emissive: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub sggx_sigma: [f32; 2],
    pub wind_trunk_stiffness: f32,
    pub wind_phase_height: f32,
    pub base_color_texture_digest: [u8; 32],
    pub procedural_uv_cutout: bool,
    pub texture_rgba8: Option<TextureRgba8>,
}

/// Optional decoded RGBA8 texture payload bound to a material slot for alpha cutouts & UV albedo.
#[derive(Clone, Debug)]
pub struct TextureRgba8 {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<[u8]>,
}

impl TextureRgba8 {
    #[inline]
    fn sample_bilinear(&self, uv: [f32; 2]) -> [f32; 4] {
        if self.width == 0 || self.height == 0 || self.pixels.len() < 4 {
            return [1.0, 1.0, 1.0, 1.0];
        }
        let u = uv[0].rem_euclid(1.0);
        let v = uv[1].rem_euclid(1.0);
        let fx = u * (self.width.saturating_sub(1) as f32);
        let fy = v * (self.height.saturating_sub(1) as f32);
        let x0 = (fx.floor() as u32).min(self.width - 1);
        let y0 = (fy.floor() as u32).min(self.height - 1);
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let fetch = |x: u32, y: u32| -> [f32; 4] {
            let off = ((y * self.width + x) as usize) * 4;
            let px = self.pixels.get(off..off + 4).unwrap_or(&[255, 255, 255, 255]);
            [
                px[0] as f32 / 255.0,
                px[1] as f32 / 255.0,
                px[2] as f32 / 255.0,
                px[3] as f32 / 255.0,
            ]
        };
        let p00 = fetch(x0, y0);
        let p10 = fetch(x1, y0);
        let p01 = fetch(x0, y1);
        let p11 = fetch(x1, y1);
        std::array::from_fn(|c| {
            let a = p00[c] + (p10[c] - p00[c]) * tx;
            let b = p01[c] + (p11[c] - p01[c]) * tx;
            a + (b - a) * ty
        })
    }
}

impl OrganMaterialEmf {
    /// Construct a constitutive biophysical leaf material directly from [`LeafOpticalBiophysicsParams`].
    pub fn from_biophysics(
        params: &LeafOpticalBiophysicsParams,
        roughness: f32,
        opacity_mode: OpacityMode,
        alpha_cutoff: f32,
        double_sided: bool,
    ) -> Self {
        let spectrum = LeafEmfSurfaceSpectrum::synthesize(params, 0.65, 0.2);
        let r550 = spectrum.evaluate_visible_reflectance(550.0);
        let r440 = spectrum.evaluate_visible_reflectance(440.0);
        let r680 = spectrum.evaluate_visible_reflectance(680.0);
        let r_clamp = roughness.clamp(0.05, 1.0);
        Self {
            spectrum,
            epistemic_class: EmfEpistemicSourceClass::ConstitutiveBiophysicalModel,
            band_validity_mask: EmfBandValidityMask::ALL_BIOPHYSICAL,
            opacity_mode,
            double_sided,
            alpha_cutoff,
            base_color: [r680.clamp(0.0, 1.0), r550.clamp(0.0, 1.0), r440.clamp(0.0, 1.0), 1.0],
            emissive: [0.0; 3],
            roughness: r_clamp,
            metallic: 0.0,
            sggx_sigma: [0.35 + 0.55 * r_clamp, 0.90],
            wind_trunk_stiffness: 1.1,
            wind_phase_height: 0.5,
            base_color_texture_digest: [0; 32],
            procedural_uv_cutout: matches!(opacity_mode, OpacityMode::Mask | OpacityMode::Blend),
            texture_rgba8: None,
        }
    }

    /// Construct a constitutive biophysical woody bark/stem material (low transmittance, lignified).
    pub fn biophysical_bark(linear_rgb: [f32; 3], roughness: f32) -> Self {
        let coeffs = invert_srgb_to_coeffs(linear_rgb, [0.0; 3]);
        let r_clamp = roughness.clamp(0.15, 1.0);
        Self {
            spectrum: LeafEmfSurfaceSpectrum {
                e0_visible_basis: [coeffs[0], coeffs[1], coeffs[2], 0.0],
                e1_bio_optical: [
                    (linear_rgb[2] * 0.45).clamp(0.02, 0.25),
                    0.34,
                    0.28,
                    pack_lwir_emissivity_dt(0.955, 1.5),
                ],
                e2_polarimetric_rf: [0.03, 0.0, 1.2, 7.5],
            },
            epistemic_class: EmfEpistemicSourceClass::ConstitutiveBiophysicalModel,
            band_validity_mask: EmfBandValidityMask::ALL_BIOPHYSICAL,
            opacity_mode: OpacityMode::Opaque,
            double_sided: false,
            alpha_cutoff: 0.5,
            base_color: [linear_rgb[0], linear_rgb[1], linear_rgb[2], 1.0],
            emissive: [0.0; 3],
            roughness: r_clamp,
            metallic: 0.0,
            sggx_sigma: [0.70, 0.85],
            wind_trunk_stiffness: 2.2,
            wind_phase_height: 0.0,
            base_color_texture_digest: [0; 32],
            procedural_uv_cutout: false,
            texture_rgba8: None,
        }
    }

    /// Construct a visible-only EMF uplift from a `.10d` `MaterialRecord`.
    ///
    /// When `mat.emf_companion_bound` is `false`, epistemic provenance is strictly marked
    /// [`EmfEpistemicSourceClass::InferredMetamericVisibleOnly`] (`VIS_ONLY`), with `E1`/`E2`
    /// non-visible channels suppressed.
    pub fn from_material_record(mat: &MaterialRecord, default_leaf_params: Option<&LeafOpticalBiophysicsParams>) -> Self {
        let base_rgb = [
            (mat.base_color[0] + mat.emissive[0]).clamp(0.0, 1.0),
            (mat.base_color[1] + mat.emissive[1]).clamp(0.0, 1.0),
            (mat.base_color[2] + mat.emissive[2]).clamp(0.0, 1.0),
        ];
        if mat.emf_companion_bound {
            let class = EmfEpistemicSourceClass::from_u8(mat.epistemic_class)
                .unwrap_or(EmfEpistemicSourceClass::InferredMetamericVisibleOnly);
            let mask = EmfBandValidityMask::from_bits_truncate(u32::from(mat.band_validity_mask));
            let coeffs = invert_srgb_to_coeffs(base_rgb, [0.0; 3]);
            let mut spec = if let Some(params) = default_leaf_params {
                LeafEmfSurfaceSpectrum::synthesize(params, 0.65, 0.2)
            } else {
                LeafEmfSurfaceSpectrum::synthesize(
                    &LeafOpticalBiophysicsParams::from_economics_and_turgor(
                        &LeafEconomicsProfile::eucalyptus_sclerophyll(),
                        1.2,
                    ),
                    0.65,
                    0.2,
                )
            };
            spec.e0_visible_basis[0] = coeffs[0];
            spec.e0_visible_basis[1] = coeffs[1];
            spec.e0_visible_basis[2] = coeffs[2];
            if matches!(class, EmfEpistemicSourceClass::InferredMetamericVisibleOnly) {
                spec.e1_bio_optical = [0.0; 4];
                spec.e2_polarimetric_rf = [0.0; 4];
            }
            let r_clamp = mat.roughness.clamp(0.05, 1.0);
            Self {
                spectrum: spec,
                epistemic_class: class,
                band_validity_mask: if mask.is_empty() {
                    EmfBandValidityMask::VIS_ONLY
                } else {
                    mask
                },
                opacity_mode: mat.opacity_mode,
                double_sided: mat.double_sided,
                alpha_cutoff: mat.alpha_cutoff.clamp(0.0, 1.0),
                base_color: mat.base_color,
                emissive: mat.emissive,
                roughness: r_clamp,
                metallic: mat.metallic.clamp(0.0, 1.0),
                sggx_sigma: [0.35 + 0.55 * r_clamp, 0.85],
                wind_trunk_stiffness: if mat.wind_animated { 0.85 } else { 1.5 },
                wind_phase_height: if mat.wind_animated { 0.75 } else { 0.0 },
                base_color_texture_digest: mat.base_color_texture,
                procedural_uv_cutout: matches!(mat.opacity_mode, OpacityMode::Mask | OpacityMode::Blend)
                    && mat.base_color_texture != [0; 32],
                texture_rgba8: None,
            }
        } else {
            let coeffs = invert_srgb_to_coeffs(base_rgb, [0.0; 3]);
            let r_clamp = mat.roughness.clamp(0.05, 1.0);
            Self {
                spectrum: LeafEmfSurfaceSpectrum {
                    e0_visible_basis: [coeffs[0], coeffs[1], coeffs[2], 0.0],
                    e1_bio_optical: [0.0; 4],
                    e2_polarimetric_rf: [0.0; 4],
                },
                epistemic_class: EmfEpistemicSourceClass::InferredMetamericVisibleOnly,
                band_validity_mask: EmfBandValidityMask::VIS_ONLY,
                opacity_mode: mat.opacity_mode,
                double_sided: mat.double_sided,
                alpha_cutoff: mat.alpha_cutoff.clamp(0.0, 1.0),
                base_color: mat.base_color,
                emissive: mat.emissive,
                roughness: r_clamp,
                metallic: mat.metallic.clamp(0.0, 1.0),
                sggx_sigma: [0.35 + 0.55 * r_clamp, 0.85],
                wind_trunk_stiffness: if mat.wind_animated { 0.85 } else { 1.5 },
                wind_phase_height: if mat.wind_animated { 0.75 } else { 0.0 },
                base_color_texture_digest: mat.base_color_texture,
                procedural_uv_cutout: matches!(mat.opacity_mode, OpacityMode::Mask | OpacityMode::Blend)
                    && mat.base_color_texture != [0; 32],
                texture_rgba8: None,
            }
        }
    }
}

/// Level-1 BLAS over a single unique organ archetype (`AREF`).
#[derive(Clone, Debug)]
pub struct OrganArchetypeBlas {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub vertex_colors: Vec<[f32; 4]>,
    pub triangles: Vec<[u32; 3]>,
    pub face_normals: Vec<[f32; 3]>,
    pub face_materials: Vec<u16>,
    pub nodes: Vec<BvhNode>,
    pub tri_indices: Vec<u32>,
    pub local_min: [f32; 3],
    pub local_max: [f32; 3],
}

impl OrganArchetypeBlas {
    /// Build a compact Level-1 BVH over `mesh` triangles and material slots.
    pub fn build(
        mesh: &Mesh,
        uvs: Vec<[f32; 2]>,
        vertex_colors: Vec<[f32; 4]>,
        face_materials: Vec<u16>,
    ) -> Result<Self, String> {
        if mesh.positions.is_empty() || mesh.triangles.is_empty() {
            return Err("Organ archetype BLAS requires non-empty vertices and triangles".into());
        }
        if face_materials.len() != mesh.triangles.len() {
            return Err("Organ archetype material slot list length mismatch".into());
        }
        if !uvs.is_empty() && uvs.len() != mesh.positions.len() {
            return Err("Organ archetype UV0 length mismatch".into());
        }
        if !vertex_colors.is_empty() && vertex_colors.len() != mesh.positions.len() {
            return Err("Organ archetype vertex color length mismatch".into());
        }
        let n_verts = mesh.positions.len();
        let n_tris = mesh.triangles.len();
        let mut face_normals = Vec::with_capacity(n_tris);
        let mut tri_aabbs = Vec::with_capacity(n_tris);
        let mut local_min = [f32::INFINITY; 3];
        let mut local_max = [f32::NEG_INFINITY; 3];

        for &[i0, i1, i2] in &mesh.triangles {
            let (Some(&p0), Some(&p1), Some(&p2)) = (
                mesh.positions.get(i0 as usize),
                mesh.positions.get(i1 as usize),
                mesh.positions.get(i2 as usize),
            ) else {
                return Err(format!(
                    "Organ archetype triangle index out of range (verts={n_verts})"
                ));
            };
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let cx = e1[1] * e2[2] - e1[2] * e2[1];
            let cy = e1[2] * e2[0] - e1[0] * e2[2];
            let cz = e1[0] * e2[1] - e1[1] * e2[0];
            let len = (cx * cx + cy * cy + cz * cz).sqrt();
            let normal = if len > 1e-12 && len.is_finite() {
                [cx / len, cy / len, cz / len]
            } else {
                [0.0, 0.0, 1.0]
            };
            face_normals.push(normal);
            let tmin = [
                p0[0].min(p1[0]).min(p2[0]) - AABB_EXPAND_EPS,
                p0[1].min(p1[1]).min(p2[1]) - AABB_EXPAND_EPS,
                p0[2].min(p1[2]).min(p2[2]) - AABB_EXPAND_EPS,
            ];
            let tmax = [
                p0[0].max(p1[0]).max(p2[0]) + AABB_EXPAND_EPS,
                p0[1].max(p1[1]).max(p2[1]) + AABB_EXPAND_EPS,
                p0[2].max(p1[2]).max(p2[2]) + AABB_EXPAND_EPS,
            ];
            for axis in 0..3 {
                local_min[axis] = local_min[axis].min(tmin[axis]);
                local_max[axis] = local_max[axis].max(tmax[axis]);
            }
            tri_aabbs.push((tmin, tmax));
        }

        let (nodes, tri_indices) = build_compact_bvh(&tri_aabbs);
        Ok(Self {
            positions: mesh.positions.clone(),
            uvs,
            vertex_colors,
            triangles: mesh.triangles.clone(),
            face_normals,
            face_materials,
            nodes,
            tri_indices,
            local_min,
            local_max,
        })
    }

    #[inline]
    fn memory_bytes(&self) -> usize {
        self.positions.len() * core::mem::size_of::<[f32; 3]>()
            + self.uvs.len() * core::mem::size_of::<[f32; 2]>()
            + self.vertex_colors.len() * core::mem::size_of::<[f32; 4]>()
            + self.triangles.len() * core::mem::size_of::<[u32; 3]>()
            + self.face_normals.len() * core::mem::size_of::<[f32; 3]>()
            + self.face_materials.len() * core::mem::size_of::<u16>()
            + self.nodes.len() * core::mem::size_of::<BvhNode>()
            + self.tri_indices.len() * core::mem::size_of::<u32>()
    }
}

/// Two-level BVH (`Level 1` per-archetype BLAS + `Level 2` per-instance TLAS).
#[derive(Clone, Debug)]
pub struct TwoLevelOrganBvh {
    pub archetypes: Vec<OrganArchetypeBlas>,
    pub materials: Vec<OrganMaterialEmf>,
    pub instances: Vec<OrganInstance>,
    pub tlas_nodes: Vec<BvhNode>,
    pub tlas_instance_indices: Vec<u32>,
    pub world_min: [f32; 3],
    pub world_max: [f32; 3],
    pub sphere_center: [f32; 3],
    pub sphere_radius: f32,
    pub all_materials_opaque: bool,
}

#[derive(Clone, Copy, Debug)]
struct HitRecord {
    t: f32,
    world_normal: [f32; 3],
    uv: [f32; 2],
    vertex_color: [f32; 4],
    material_slot: u16,
    physio_override_8b: [u16; 4],
    seed: u32,
}

impl TwoLevelOrganBvh {
    /// Construct the Level-2 TLAS over `instances` referencing `archetypes`.
    pub fn build(
        archetypes: Vec<OrganArchetypeBlas>,
        materials: Vec<OrganMaterialEmf>,
        instances: Vec<OrganInstance>,
    ) -> Result<Self, String> {
        if archetypes.is_empty() || materials.is_empty() || instances.is_empty() {
            return Err("TwoLevelOrganBvh requires archetypes, materials, and instances".into());
        }
        for (a_idx, arch) in archetypes.iter().enumerate() {
            if let Some(&bad_slot) = arch
                .face_materials
                .iter()
                .find(|&&slot| usize::from(slot) >= materials.len())
            {
                return Err(format!(
                    "Archetype {a_idx} references out-of-range material slot {bad_slot} (materials={})",
                    materials.len()
                ));
            }
        }
        let mut world_min = [f32::INFINITY; 3];
        let mut world_max = [f32::NEG_INFINITY; 3];
        let mut inst_aabbs = Vec::with_capacity(instances.len());

        for (idx, inst) in instances.iter().enumerate() {
            let arch = archetypes.get(inst.archetype_idx as usize).ok_or_else(|| {
                format!("Instance {idx} references out-of-range archetype {}", inst.archetype_idx)
            })?;
            if inst.material_override != u16::MAX
                && usize::from(inst.material_override) >= materials.len()
            {
                return Err(format!(
                    "Instance {idx} references out-of-range material override {}",
                    inst.material_override
                ));
            }
            if !inst.scale.is_finite()
                || inst.scale <= 0.0
                || inst.translation.iter().any(|v| !v.is_finite())
                || inst.rotation_xyzw.iter().any(|v| !v.is_finite())
            {
                return Err(format!("Instance {idx} has non-finite or non-positive transform"));
            }
            let (bmin, bmax) = transform_aabb(
                arch.local_min,
                arch.local_max,
                inst.rotation_xyzw,
                inst.translation,
                inst.scale,
            );
            for axis in 0..3 {
                world_min[axis] = world_min[axis].min(bmin[axis]);
                world_max[axis] = world_max[axis].max(bmax[axis]);
            }
            inst_aabbs.push((bmin, bmax));
        }

        let (tlas_nodes, tlas_instance_indices) = build_compact_bvh(&inst_aabbs);
        drop(inst_aabbs);

        let sphere_center = [
            0.5 * (world_min[0] + world_max[0]),
            0.5 * (world_min[1] + world_max[1]),
            0.5 * (world_min[2] + world_max[2]),
        ];
        let half = [
            0.5 * (world_max[0] - world_min[0]),
            0.5 * (world_max[1] - world_min[1]),
            0.5 * (world_max[2] - world_min[2]),
        ];
        let sphere_radius =
            (half[0] * half[0] + half[1] * half[1] + half[2] * half[2])
                .sqrt()
                .max(1e-3);
        let all_materials_opaque = materials
            .iter()
            .all(|m| m.opacity_mode == OpacityMode::Opaque);

        Ok(Self {
            archetypes,
            materials,
            instances,
            tlas_nodes,
            tlas_instance_indices,
            world_min,
            world_max,
            sphere_center,
            sphere_radius,
            all_materials_opaque,
        })
    }

    /// Total host RAM footprint across Level-1 BLAS + Level-2 TLAS + instance & material tables.
    pub fn estimated_memory_bytes(&self) -> usize {
        let blas_bytes: usize = self.archetypes.iter().map(OrganArchetypeBlas::memory_bytes).sum();
        let inst_bytes = self.instances.len() * core::mem::size_of::<OrganInstance>();
        let tlas_bytes = self.tlas_nodes.len() * core::mem::size_of::<BvhNode>()
            + self.tlas_instance_indices.len() * core::mem::size_of::<u32>();
        let mat_bytes = self.materials.len() * core::mem::size_of::<OrganMaterialEmf>()
            + self
                .materials
                .iter()
                .filter_map(|m| m.texture_rgba8.as_ref().map(|t| t.pixels.len()))
                .sum::<usize>();
        blas_bytes + inst_bytes + tlas_bytes + mat_bytes
    }

    /// Effective total triangle count represented across all TLAS organ instances.
    pub fn effective_triangle_count(&self) -> u64 {
        self.instances
            .iter()
            .map(|inst| {
                self.archetypes
                    .get(inst.archetype_idx as usize)
                    .map_or(0, |a| a.triangles.len() as u64)
            })
            .sum()
    }

    #[inline]
    fn intersect_closest(&self, ray_o: [f32; 3], ray_d: [f32; 3], t_min: f32, t_max: f32) -> Option<HitRecord> {
        if self.tlas_nodes.is_empty() {
            return None;
        }
        let world_inv_d = [
            safe_recip(ray_d[0]),
            safe_recip(ray_d[1]),
            safe_recip(ray_d[2]),
        ];
        if intersect_aabb(
            ray_o,
            world_inv_d,
            self.tlas_nodes[0].bounds_min,
            self.tlas_nodes[0].bounds_max,
            t_min,
            t_max,
        )
        .is_none()
        {
            return None;
        }

        let mut best_t = t_max;
        let mut best_hit: Option<HitRecord> = None;
        let mut tlas_stack = [0u32; 64];
        let mut sp = 1usize;
        tlas_stack[0] = 0;

        while sp > 0 {
            sp -= 1;
            let node_idx = tlas_stack[sp] as usize;
            let node = self.tlas_nodes[node_idx];
            if intersect_aabb(
                ray_o,
                world_inv_d,
                node.bounds_min,
                node.bounds_max,
                t_min,
                best_t,
            )
            .is_none()
            {
                continue;
            }
            if node.prim_count > 0 {
                let first = node.payload as usize;
                let end = first + node.prim_count as usize;
                for &inst_idx in &self.tlas_instance_indices[first..end] {
                    self.intersect_instance(
                        inst_idx,
                        ray_o,
                        ray_d,
                        t_min,
                        &mut best_t,
                        &mut best_hit,
                    );
                }
            } else {
                let left = node_idx as u32 + 1;
                let right = node.payload;
                let d_l = intersect_aabb(
                    ray_o,
                    world_inv_d,
                    self.tlas_nodes[left as usize].bounds_min,
                    self.tlas_nodes[left as usize].bounds_max,
                    t_min,
                    best_t,
                );
                let d_r = intersect_aabb(
                    ray_o,
                    world_inv_d,
                    self.tlas_nodes[right as usize].bounds_min,
                    self.tlas_nodes[right as usize].bounds_max,
                    t_min,
                    best_t,
                );
                match (d_l, d_r) {
                    (Some(tl), Some(tr)) => {
                        let (near, far) = if tl <= tr { (left, right) } else { (right, left) };
                        if sp + 2 <= tlas_stack.len() {
                            tlas_stack[sp] = far;
                            tlas_stack[sp + 1] = near;
                            sp += 2;
                        }
                    }
                    (Some(_), None) => {
                        if sp < tlas_stack.len() {
                            tlas_stack[sp] = left;
                            sp += 1;
                        }
                    }
                    (None, Some(_)) => {
                        if sp < tlas_stack.len() {
                            tlas_stack[sp] = right;
                            sp += 1;
                        }
                    }
                    (None, None) => {}
                }
            }
        }
        best_hit
    }

    #[inline]
    fn intersect_instance(
        &self,
        inst_idx: u32,
        ray_o: [f32; 3],
        ray_d: [f32; 3],
        t_min: f32,
        best_t: &mut f32,
        best_hit: &mut Option<HitRecord>,
    ) {
        let inst = self.instances[inst_idx as usize];
        let arch = &self.archetypes[inst.archetype_idx as usize];
        if arch.nodes.is_empty() {
            return;
        }
        let inv_s = 1.0 / inst.scale;
        let rel = [
            ray_o[0] - inst.translation[0],
            ray_o[1] - inst.translation[1],
            ray_o[2] - inst.translation[2],
        ];
        let o_loc = mul3(quat_rotate_conj(inst.rotation_xyzw, rel), inv_s);
        let d_loc = mul3(quat_rotate_conj(inst.rotation_xyzw, ray_d), inv_s);
        let inv_d_loc = [
            safe_recip(d_loc[0]),
            safe_recip(d_loc[1]),
            safe_recip(d_loc[2]),
        ];

        if intersect_aabb(
            o_loc,
            inv_d_loc,
            arch.nodes[0].bounds_min,
            arch.nodes[0].bounds_max,
            t_min,
            *best_t,
        )
        .is_none()
        {
            return;
        }

        let mut stack = [0u32; 64];
        let mut sp = 1usize;
        stack[0] = 0;

        while sp > 0 {
            sp -= 1;
            let node_idx = stack[sp] as usize;
            let node = arch.nodes[node_idx];
            if intersect_aabb(
                o_loc,
                inv_d_loc,
                node.bounds_min,
                node.bounds_max,
                t_min,
                *best_t,
            )
            .is_none()
            {
                continue;
            }
            if node.prim_count > 0 {
                let first = node.payload as usize;
                let end = first + node.prim_count as usize;
                for &tri_idx in &arch.tri_indices[first..end] {
                    let ti = tri_idx as usize;
                    let [i0, i1, i2] = arch.triangles[ti];
                    let p0 = arch.positions[i0 as usize];
                    let p1 = arch.positions[i1 as usize];
                    let p2 = arch.positions[i2 as usize];
                    let Some((t, u, v, front_face)) =
                        moller_trumbore(o_loc, d_loc, p0, p1, p2, t_min, *best_t)
                    else {
                        continue;
                    };

                    let mat_slot = if inst.material_override != u16::MAX
                        && (inst.material_override as usize) < self.materials.len()
                    {
                        inst.material_override
                    } else {
                        arch.face_materials[ti]
                    };
                    let mat = &self.materials[mat_slot as usize];
                    if !mat.double_sided && !front_face {
                        continue;
                    }

                    let w = 1.0 - u - v;
                    let uv = if !arch.uvs.is_empty() {
                        let uv0 = arch.uvs[i0 as usize];
                        let uv1 = arch.uvs[i1 as usize];
                        let uv2 = arch.uvs[i2 as usize];
                        [
                            w * uv0[0] + u * uv1[0] + v * uv2[0],
                            w * uv0[1] + u * uv1[1] + v * uv2[1],
                        ]
                    } else {
                        [u, v]
                    };
                    let vtx_col = if !arch.vertex_colors.is_empty() {
                        let c0 = arch.vertex_colors[i0 as usize];
                        let c1 = arch.vertex_colors[i1 as usize];
                        let c2 = arch.vertex_colors[i2 as usize];
                        std::array::from_fn(|k| w * c0[k] + u * c1[k] + v * c2[k])
                    } else {
                        [1.0, 1.0, 1.0, 1.0]
                    };

                    if mat.opacity_mode != OpacityMode::Opaque {
                        let alpha = evaluate_material_alpha(mat, uv, vtx_col[3], inst.seed);
                        let pass = match mat.opacity_mode {
                            OpacityMode::Opaque => true,
                            OpacityMode::Mask => alpha >= mat.alpha_cutoff,
                            OpacityMode::Blend => alpha >= 0.08,
                        };
                        if !pass {
                            continue;
                        }
                    }

                    *best_t = t;
                    let local_n = arch.face_normals[ti];
                    let oriented_loc = if front_face {
                        local_n
                    } else {
                        [-local_n[0], -local_n[1], -local_n[2]]
                    };
                    let world_normal = normalize3(quat_rotate(inst.rotation_xyzw, oriented_loc));
                    *best_hit = Some(HitRecord {
                        t,
                        world_normal,
                        uv,
                        vertex_color: vtx_col,
                        material_slot: mat_slot,
                        physio_override_8b: inst.physio_override_8b,
                        seed: inst.seed,
                    });
                }
            } else {
                let left = node_idx as u32 + 1;
                let right = node.payload;
                let d_l = intersect_aabb(
                    o_loc,
                    inv_d_loc,
                    arch.nodes[left as usize].bounds_min,
                    arch.nodes[left as usize].bounds_max,
                    t_min,
                    *best_t,
                );
                let d_r = intersect_aabb(
                    o_loc,
                    inv_d_loc,
                    arch.nodes[right as usize].bounds_min,
                    arch.nodes[right as usize].bounds_max,
                    t_min,
                    *best_t,
                );
                match (d_l, d_r) {
                    (Some(tl), Some(tr)) => {
                        let (near, far) = if tl <= tr { (left, right) } else { (right, left) };
                        if sp + 2 <= stack.len() {
                            stack[sp] = far;
                            stack[sp + 1] = near;
                            sp += 2;
                        }
                    }
                    (Some(_), None) => {
                        if sp < stack.len() {
                            stack[sp] = left;
                            sp += 1;
                        }
                    }
                    (None, Some(_)) => {
                        if sp < stack.len() {
                            stack[sp] = right;
                            sp += 1;
                        }
                    }
                    (None, None) => {}
                }
            }
        }
    }

    #[inline]
    fn intersect_occluded(
        &self,
        ray_o: [f32; 3],
        ray_d: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> bool {
        if self.tlas_nodes.is_empty() {
            return false;
        }
        let world_inv_d = [
            safe_recip(ray_d[0]),
            safe_recip(ray_d[1]),
            safe_recip(ray_d[2]),
        ];
        if intersect_aabb(
            ray_o,
            world_inv_d,
            self.tlas_nodes[0].bounds_min,
            self.tlas_nodes[0].bounds_max,
            t_min,
            t_max,
        )
        .is_none()
        {
            return false;
        }
        let mut tlas_stack = [0u32; 64];
        let mut sp = 1usize;
        tlas_stack[0] = 0;

        while sp > 0 {
            sp -= 1;
            let node_idx = tlas_stack[sp] as usize;
            let node = self.tlas_nodes[node_idx];
            if node.prim_count > 0 {
                let first = node.payload as usize;
                let end = first + node.prim_count as usize;
                for &inst_idx in &self.tlas_instance_indices[first..end] {
                    if self.instance_occluded(inst_idx, ray_o, ray_d, t_min, t_max) {
                        return true;
                    }
                }
            } else {
                let left = node_idx as u32 + 1;
                let right = node.payload;
                if intersect_aabb(
                    ray_o,
                    world_inv_d,
                    self.tlas_nodes[left as usize].bounds_min,
                    self.tlas_nodes[left as usize].bounds_max,
                    t_min,
                    t_max,
                )
                .is_some()
                    && sp < tlas_stack.len()
                {
                    tlas_stack[sp] = left;
                    sp += 1;
                }
                if intersect_aabb(
                    ray_o,
                    world_inv_d,
                    self.tlas_nodes[right as usize].bounds_min,
                    self.tlas_nodes[right as usize].bounds_max,
                    t_min,
                    t_max,
                )
                .is_some()
                    && sp < tlas_stack.len()
                {
                    tlas_stack[sp] = right;
                    sp += 1;
                }
            }
        }
        false
    }

    #[inline]
    fn instance_occluded(
        &self,
        inst_idx: u32,
        ray_o: [f32; 3],
        ray_d: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> bool {
        let inst = self.instances[inst_idx as usize];
        let arch = &self.archetypes[inst.archetype_idx as usize];
        if arch.nodes.is_empty() {
            return false;
        }
        let inv_s = 1.0 / inst.scale;
        let rel = [
            ray_o[0] - inst.translation[0],
            ray_o[1] - inst.translation[1],
            ray_o[2] - inst.translation[2],
        ];
        let o_loc = mul3(quat_rotate_conj(inst.rotation_xyzw, rel), inv_s);
        let d_loc = mul3(quat_rotate_conj(inst.rotation_xyzw, ray_d), inv_s);
        let inv_d_loc = [
            safe_recip(d_loc[0]),
            safe_recip(d_loc[1]),
            safe_recip(d_loc[2]),
        ];
        if intersect_aabb(
            o_loc,
            inv_d_loc,
            arch.nodes[0].bounds_min,
            arch.nodes[0].bounds_max,
            t_min,
            t_max,
        )
        .is_none()
        {
            return false;
        }
        let mut stack = [0u32; 64];
        let mut sp = 1usize;
        stack[0] = 0;

        while sp > 0 {
            sp -= 1;
            let node_idx = stack[sp] as usize;
            let node = arch.nodes[node_idx];
            if node.prim_count > 0 {
                let first = node.payload as usize;
                let end = first + node.prim_count as usize;
                for &tri_idx in &arch.tri_indices[first..end] {
                    let ti = tri_idx as usize;
                    let [i0, i1, i2] = arch.triangles[ti];
                    let Some((_, _, _, front_face)) = moller_trumbore(
                        o_loc,
                        d_loc,
                        arch.positions[i0 as usize],
                        arch.positions[i1 as usize],
                        arch.positions[i2 as usize],
                        t_min,
                        t_max,
                    ) else {
                        continue;
                    };
                    let mat_slot = if inst.material_override != u16::MAX {
                        inst.material_override
                    } else {
                        arch.face_materials[ti]
                    };
                    let mat = &self.materials[mat_slot as usize];
                    if mat.double_sided || front_face {
                        return true;
                    }
                }
            } else {
                let left = node_idx as u32 + 1;
                let right = node.payload;
                if intersect_aabb(
                    o_loc,
                    inv_d_loc,
                    arch.nodes[left as usize].bounds_min,
                    arch.nodes[left as usize].bounds_max,
                    t_min,
                    t_max,
                )
                .is_some()
                    && sp < stack.len()
                {
                    stack[sp] = left;
                    sp += 1;
                }
                if intersect_aabb(
                    o_loc,
                    inv_d_loc,
                    arch.nodes[right as usize].bounds_min,
                    arch.nodes[right as usize].bounds_max,
                    t_min,
                    t_max,
                )
                .is_some()
                    && sp < stack.len()
                {
                    stack[sp] = right;
                    sp += 1;
                }
            }
        }
        false
    }

    #[inline]
    fn cone_sky_visibility(&self, origin: [f32; 3], dir: [f32; 3], max_dist: f32) -> f32 {
        if self.all_materials_opaque
            && self
                .materials
                .iter()
                .all(|m| m.spectrum.par_transmittance() <= 1.0e-4)
        {
            return if self.intersect_occluded(origin, dir, 0.002 * max_dist, max_dist) {
                0.0
            } else {
                1.0
            };
        }
        match self.intersect_closest(origin, dir, 0.002 * max_dist, max_dist) {
            None => 1.0,
            Some(hit) => {
                let mat = &self.materials[hit.material_slot as usize];
                let tau = mat.spectrum.par_transmittance().clamp(0.0, 0.75);
                if matches!(mat.opacity_mode, OpacityMode::Blend) {
                    (0.35 + 0.65 * tau).clamp(0.0, 1.0)
                } else {
                    tau * 0.45
                }
            }
        }
    }
}

/// Bake configuration for the multi-band EMF orthographic impostor baker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmfImpostorBakeConfig {
    pub grid_dim: u16,
    pub view_resolution: u16,
    pub aa_samples: u8,
    pub mobile_codecs: bool,
    pub zstd_plane_split: bool,
    pub solar_direction: [f32; 3],
    pub crown_ambient_temp_k: f64,
    pub default_leaf_params: Option<LeafOpticalBiophysicsParams>,
}

impl Default for EmfImpostorBakeConfig {
    fn default() -> Self {
        Self {
            grid_dim: DEFAULT_BAKE_GRID as u16,
            view_resolution: DEFAULT_BAKE_RESOLUTION as u16,
            aa_samples: DEFAULT_AA_SAMPLES as u8,
            mobile_codecs: false,
            zstd_plane_split: false,
            solar_direction: [0.42, 0.85, 0.31],
            crown_ambient_temp_k: 293.15,
            default_leaf_params: None,
        }
    }
}

/// Complete sealed output from baking an `IMPO` v2 section + companion `Q42EMF64` envelope.
#[derive(Clone, Debug)]
pub struct BakedEmfImpostorV2 {
    pub header: ImpostorSectionV2Header,
    pub impo_section_bytes: Vec<u8>,
    pub emf_companion_bytes: Vec<u8>,
    pub emf_companion_blake3: [u8; 32],
    pub g0_uncompressed_bytes: Vec<u8>,
    pub g0_uncompressed_u11: Vec<[u16; 2]>,
    pub g0_psnr_db: f64,
    pub archetype_count: usize,
    pub instance_count: usize,
    pub effective_triangle_count: u64,
    pub bvh_ram_bytes: usize,
    pub covered_texel_count: usize,
    pub mean_sggx_roughness: f32,
}

#[derive(Clone, Copy, Debug)]
struct TracedViewFrame {
    dir: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    span_x: f32,
    span_y: f32,
}

/// Legacy compatibility check for static `cluster.rs` leaf inputs.
pub(super) fn textured(material: &MaterialRecord) -> bool {
    [
        material.base_color_texture,
        material.normal_texture,
        material.metallic_roughness_texture,
        material.occlusion_texture,
        material.emissive_texture,
        material.stylized_ramp_texture,
    ]
    .iter()
    .any(|digest| *digest != [0; 32])
}

/// Backward-compatible `IMPO` v1 baker invoked by `cluster.rs`, powered by
/// [`TwoLevelOrganBvh`] with all legacy material/triangle rejections lifted
/// (accepts >20k triangles, `OpacityMode::Mask`/`Blend`, `ShadingModel::Stylized`,
/// nonzero emissive, texture digests, and `wind_animated`).
pub(super) fn bake(
    host: &mut AssetHost<'_>,
    mesh: &Mesh,
    materials: &[MaterialRecord],
    bindings: &[Binding],
    grid: usize,
    resolution: usize,
) -> Result<Vec<u8>, String> {
    if !(2..=64).contains(&grid) || !(4..=256).contains(&resolution) {
        return Err("Impostor grid or resolution out of supported bounds".into());
    }
    if bindings.len() != mesh.triangles.len() {
        return Err("Impostor triangle binding count mismatch".into());
    }
    if materials.is_empty() {
        return Err("Impostor bake requires at least one material record".into());
    }
    if let Some(bad) = bindings
        .iter()
        .find(|b| usize::from(b.material_slot) >= materials.len())
    {
        return Err(format!(
            "Impostor binding material slot {} exceeds materials len {}",
            bad.material_slot,
            materials.len()
        ));
    }
    host.charge(mesh.triangles.len().saturating_mul(16), 0)?;

    let [cx, cy, cz, radius] = enclosing_sphere(&mesh.positions)?;
    let emf_mats: Vec<OrganMaterialEmf> = materials
        .iter()
        .map(|mat| OrganMaterialEmf::from_material_record(mat, None))
        .collect();
    let face_mats: Vec<u16> = bindings.iter().map(|b| u16::from(b.material_slot)).collect();
    let blas = OrganArchetypeBlas::build(mesh, Vec::new(), Vec::new(), face_mats)?;
    let bvh = TwoLevelOrganBvh::build(
        vec![blas],
        emf_mats,
        vec![OrganInstance {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            translation: [0.0; 3],
            scale: 1.0,
            archetype_idx: 0,
            material_override: u16::MAX,
            physio_override_8b: [0; 4],
            seed: 1,
        }],
    )?;

    let width = grid * resolution;
    let layer_bytes = 4 * width * width;
    let mut payload = vec![0u8; layer_bytes * 2];
    let center_v = [cx, cy, cz];
    let r = radius;
    let inv_grid_m1 = 1.0 / (grid - 1) as f32;

    for view_y in 0..grid {
        for view_x in 0..grid {
            host.charge(0, 0)?;
            let uv = [view_x as f32 * inv_grid_m1, view_y as f32 * inv_grid_m1];
            let dir = normalize3(hemi_octahedral_decode(uv));
            let up_ref = if dir[2] < 0.999_99 {
                [0.0, 0.0, 1.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let right = normalize3(cross3(up_ref, dir));
            let up = cross3(dir, right);

            for y in 0..resolution {
                for x in 0..resolution {
                    let u = ((x as f32 + 0.5) / resolution as f32) - 0.5;
                    let v = 0.5 - ((y as f32 + 0.5) / resolution as f32);
                    let ray_o = [
                        center_v[0] + right[0] * (u * 2.0 * r) + up[0] * (v * 2.0 * r) + dir[0] * r,
                        center_v[1] + right[1] * (u * 2.0 * r) + up[1] * (v * 2.0 * r) + dir[1] * r,
                        center_v[2] + right[2] * (u * 2.0 * r) + up[2] * (v * 2.0 * r) + dir[2] * r,
                    ];
                    let ray_d = [-dir[0], -dir[1], -dir[2]];
                    let Some(hit) = bvh.intersect_closest(ray_o, ray_d, 0.0, 2.0 * r) else {
                        continue;
                    };
                    let mat = &bvh.materials[hit.material_slot as usize];
                    let color_rgba = sample_material_albedo(mat, hit.uv, hit.vertex_color, hit.seed);
                    let pixel = 4 * ((view_y * resolution + y) * width + view_x * resolution + x);
                    let relative = (hit.t / (2.0 * r)).clamp(0.0, 1.0);
                    let depth_byte = 1 + (relative * 254.0).round() as u8;
                    payload[pixel..pixel + 4].copy_from_slice(&[
                        unorm8(color_rgba[0]),
                        unorm8(color_rgba[1]),
                        unorm8(color_rgba[2]),
                        depth_byte,
                    ]);
                    let normal_oct = encode_oct16_normal(hit.world_normal)
                        .map(|val| unorm8((f32::from(val) / 32767.0 + 1.0) * 0.5));
                    let normal_offset = layer_bytes + pixel;
                    payload[normal_offset..normal_offset + 4].copy_from_slice(&[
                        normal_oct[0],
                        normal_oct[1],
                        unorm8(mat.metallic),
                        unorm8(mat.roughness),
                    ]);
                }
            }
        }
    }

    if !payload[..layer_bytes]
        .chunks_exact(4)
        .any(|pixel| pixel[3] != 0)
    {
        return Err("Impostor bake produced no covered texels".into());
    }

    let mut flags = FLAG_HEMI_OCTAHEDRAL | FLAG_DEPTH_IN_ALPHA | FLAG_PBR_METALLIC_ROUGHNESS;
    if materials.iter().any(|m| m.wind_animated) {
        flags |= 1 << 4;
    }
    let header = ImpostorAtlasMiniHeader {
        magic: MAGIC_IMPO,
        version: IMPOSTOR_SECTION_VERSION,
        flags,
        grid_dimension: grid as u16,
        view_resolution: resolution as u16,
        sphere_center: [cx, cy, cz],
        sphere_radius: radius,
        atlas_byte_size: payload.len() as u32,
        channel_format: 0,
        reserved: [0; 31],
    };
    let mut section = vec![0u8; IMPOSTOR_MINI_HEADER_SIZE + payload.len()];
    encode_impostor_section(&header, &payload, &mut section).map_err(|e| e.to_string())?;
    let (decoded, bytes) = decode_impostor_section(&section).map_err(|e| e.to_string())?;
    if decoded != header || bytes != payload {
        return Err("Impostor atlas failed native byte-for-byte readback".into());
    }
    Ok(section)
}

/// Core 6-plane (`G0`, `G1`, `G2`, `E0`, `E1`, `E2`) orthographic BVH ray-traced baker
/// emitting a 64-byte-aligned `ImpostorSectionV2` plus companion `Q42EMF64` envelope.
pub fn bake_two_level_emf_impostor_v2(
    bvh: &TwoLevelOrganBvh,
    config: EmfImpostorBakeConfig,
) -> Result<BakedEmfImpostorV2, String> {
    let grid = usize::from(config.grid_dim);
    let view_res = usize::from(config.view_resolution);
    if !(2..=64).contains(&grid) || !(4..=256).contains(&view_res) {
        return Err("Impostor bake config grid_dim must be in 2..=64 and view_resolution in 4..=256".into());
    }
    let aa_samples = usize::from(config.aa_samples.max(1)).min(16);

    let center = bvh.sphere_center;
    let radius = bvh.sphere_radius.max(1e-3);
    let (crop_w, crop_h) = compute_tight_crop_dimensions(
        bvh.world_min,
        bvh.world_max,
        center,
        radius,
        grid,
        view_res,
    );
    let atlas_w1 = grid * crop_w;
    let atlas_h1 = grid * crop_h;
    let atlas_w2 = ((atlas_w1 / 2).max(4) + 3) & !3;
    let atlas_h2 = ((atlas_h1 / 2).max(4) + 3) & !3;
    let atlas_w4 = ((atlas_w1 / 4).max(4) + 3) & !3;
    let atlas_h4 = ((atlas_h1 / 4).max(4) + 3) & !3;

    let n1 = atlas_w1 * atlas_h1;
    let mut g0_depth = vec![1.0f32; n1];
    let mut g0_cov = vec![0.0f32; n1];
    let mut n1_vecs = vec![[0.0f32; 3]; n1];
    let mut r1_vals = vec![0.35f32; n1];
    let mut vis1_vals = vec![[1.0f32; 4]; n1];
    let mut e0_vals = vec![[0.0f32; 4]; n1];
    let mut e1_vals = vec![[0.0f32; 4]; n1];
    let mut e2_vals = vec![[0.0f32; 2]; n1];

    // Epistemic class is strictly downgraded to visible-only unless every material is biophysical/measured.
    let all_non_inferred = bvh
        .materials
        .iter()
        .all(|m| !matches!(m.epistemic_class, EmfEpistemicSourceClass::InferredMetamericVisibleOnly));
    let crown_epistemic = if all_non_inferred {
        EmfEpistemicSourceClass::ConstitutiveBiophysicalModel
    } else {
        EmfEpistemicSourceClass::InferredMetamericVisibleOnly
    };
    let crown_mask = if all_non_inferred {
        bvh.materials.iter().fold(EmfBandValidityMask::ALL_BIOPHYSICAL, |acc, m| {
            acc.intersection(m.band_validity_mask)
        })
    } else {
        EmfBandValidityMask::VIS_ONLY
    };

    let sun_dir = normalize3(config.solar_direction);
    let aa_offsets = aa_pattern(aa_samples);
    let inv_grid_m1 = 1.0 / (grid - 1) as f32;
    let inv_aa = 1.0 / aa_samples as f32;

    let mut covered_texel_count = 0usize;
    let mut crown_spec_weight_sum = 0.0f64;
    let mut crown_spec_bins_sum = [0.0f64; 6];
    let mut crown_dt_k_sum = 0.0f64;
    let mut wind_stiff_sum = 0.0f64;
    let mut wind_phase_sum = 0.0f64;

    for vy in 0..grid {
        for vx in 0..grid {
            let uv = [vx as f32 * inv_grid_m1, vy as f32 * inv_grid_m1];
            let frame = view_frame_from_oct_uv(uv, radius, crop_w, crop_h, view_res);
            let cone_dirs = build_visibility_cones(sun_dir, frame.dir, frame.right, frame.up);

            for ly in 0..crop_h {
                let gy = vy * crop_h + ly;
                for lx in 0..crop_w {
                    let gx = vx * crop_w + lx;
                    let idx = gy * atlas_w1 + gx;

                    let mut hits = 0usize;
                    let mut depth_sum = 0.0f32;
                    let mut n_sum = [0.0f32; 3];
                    let mut rough_sum = 0.0f32;
                    let mut nearest_t = f32::INFINITY;
                    let mut nearest_cone_origin = [0.0f32; 3];
                    let mut e0_sum = [0.0f32; 4];
                    let mut e1_sum = [0.0f32; 4];
                    let mut e2_sum = [0.0f32; 2];

                    for &[ox, oy] in &aa_offsets {
                        let u = ((lx as f32 + ox) / crop_w as f32) - 0.5;
                        let v = 0.5 - ((ly as f32 + oy) / crop_h as f32);
                        let ray_o = [
                            center[0]
                                + frame.right[0] * (u * frame.span_x)
                                + frame.up[0] * (v * frame.span_y)
                                + frame.dir[0] * radius,
                            center[1]
                                + frame.right[1] * (u * frame.span_x)
                                + frame.up[1] * (v * frame.span_y)
                                + frame.dir[1] * radius,
                            center[2]
                                + frame.right[2] * (u * frame.span_x)
                                + frame.up[2] * (v * frame.span_y)
                                + frame.dir[2] * radius,
                        ];
                        let ray_d = [-frame.dir[0], -frame.dir[1], -frame.dir[2]];
                        let Some(hit) = bvh.intersect_closest(ray_o, ray_d, 0.0, 2.0 * radius) else {
                            continue;
                        };
                        hits += 1;
                        let mat = &bvh.materials[hit.material_slot as usize];
                        let depth_norm = (hit.t / (2.0 * radius)).clamp(0.0, 1.0);
                        depth_sum += depth_norm;

                        let oriented_n = if dot3(hit.world_normal, frame.dir) < 0.0 {
                            [-hit.world_normal[0], -hit.world_normal[1], -hit.world_normal[2]]
                        } else {
                            hit.world_normal
                        };
                        n_sum[0] += oriented_n[0];
                        n_sum[1] += oriented_n[1];
                        n_sum[2] += oriented_n[2];
                        rough_sum += mat.roughness;

                        if hit.t < nearest_t {
                            nearest_t = hit.t;
                            nearest_cone_origin = [
                                ray_o[0] + ray_d[0] * hit.t + oriented_n[0] * (0.004 * radius),
                                ray_o[1] + ray_d[1] * hit.t + oriented_n[1] * (0.004 * radius),
                                ray_o[2] + ray_d[2] * hit.t + oriented_n[2] * (0.004 * radius),
                            ];
                        }

                        let mut spec = evaluate_hit_spectrum(mat, hit.uv, hit.vertex_color, hit.physio_override_8b, hit.seed);
                        if !all_non_inferred {
                            spec.e1_bio_optical = [0.0; 4];
                            spec.e2_polarimetric_rf = [0.0; 4];
                        }
                        for k in 0..4 {
                            e0_sum[k] += spec.e0_visible_basis[k];
                        }
                        if all_non_inferred {
                            let (eps, dt_k) = spec.lwir_emissivity_and_dt();
                            e1_sum[0] += spec.e1_bio_optical[0];
                            e1_sum[1] += spec.e1_bio_optical[1];
                            e1_sum[2] += spec.e1_bio_optical[2];
                            e1_sum[3] += dt_k;
                            e2_sum[0] += spec.e2_polarimetric_rf[0];
                            e2_sum[1] += spec.e2_polarimetric_rf[1];

                            crown_dt_k_sum += f64::from(dt_k);
                            crown_spec_bins_sum[0] += f64::from(spec.e1_bio_optical[0]);
                            crown_spec_bins_sum[1] += f64::from(spec.evaluate_visible_reflectance(440.0));
                            crown_spec_bins_sum[2] += f64::from(spec.evaluate_visible_reflectance(550.0));
                            crown_spec_bins_sum[3] += f64::from(spec.evaluate_visible_reflectance(680.0));
                            crown_spec_bins_sum[4] += f64::from(spec.e1_bio_optical[1]);
                            crown_spec_bins_sum[5] += f64::from(spec.e1_bio_optical[2]);
                            let _ = eps;
                        } else {
                            crown_spec_bins_sum[1] += f64::from(spec.evaluate_visible_reflectance(440.0));
                            crown_spec_bins_sum[2] += f64::from(spec.evaluate_visible_reflectance(550.0));
                            crown_spec_bins_sum[3] += f64::from(spec.evaluate_visible_reflectance(680.0));
                        }
                        crown_spec_weight_sum += 1.0;
                        wind_stiff_sum += f64::from(mat.wind_trunk_stiffness);
                        wind_phase_sum += f64::from(mat.wind_phase_height);
                    }

                    if hits > 0 {
                        covered_texel_count += 1;
                        let inv_h = 1.0 / hits as f32;
                        let vis_texel = [
                            bvh.cone_sky_visibility(nearest_cone_origin, cone_dirs[0], 2.0 * radius).clamp(0.0, 1.0),
                            bvh.cone_sky_visibility(nearest_cone_origin, cone_dirs[1], 2.0 * radius).clamp(0.0, 1.0),
                            bvh.cone_sky_visibility(nearest_cone_origin, cone_dirs[2], 2.0 * radius).clamp(0.0, 1.0),
                            bvh.cone_sky_visibility(nearest_cone_origin, cone_dirs[3], 2.0 * radius).clamp(0.0, 1.0),
                        ];
                        g0_depth[idx] = (depth_sum * inv_h).clamp(0.0, 1.0);
                        g0_cov[idx] = (hits as f32 * inv_aa).clamp(0.0, 1.0);
                        n1_vecs[idx] = [n_sum[0] * inv_h, n_sum[1] * inv_h, n_sum[2] * inv_h];
                        r1_vals[idx] = (rough_sum * inv_h).clamp(0.05, 1.0);
                        vis1_vals[idx] = vis_texel;
                        e0_vals[idx] = [
                            e0_sum[0] * inv_h,
                            e0_sum[1] * inv_h,
                            e0_sum[2] * inv_h,
                            (e0_sum[3] * inv_h).clamp(0.0, 1.0),
                        ];
                        e1_vals[idx] = [
                            (e1_sum[0] * inv_h).clamp(0.0, 1.0),
                            (e1_sum[1] * inv_h).clamp(0.0, 1.0),
                            (e1_sum[2] * inv_h).clamp(0.0, 1.0),
                            e1_sum[3] * inv_h,
                        ];
                        e2_vals[idx] = [
                            (e2_sum[0] * inv_h).clamp(-1.0, 1.0),
                            (e2_sum[1] * inv_h).clamp(-1.0, 1.0),
                        ];
                    }
                }
            }
        }
    }

    if covered_texel_count == 0 {
        return Err("Two-level EMF impostor bake produced zero covered texels".into());
    }

    // Dilate boundary fringe for G0 depth (keeping G0 coverage strictly un-dilated) so 4x4 block endpoints stay sharp.
    dilate_depth_margin(&mut g0_depth, &g0_cov, atlas_w1, atlas_h1, 3);

    // Downsample 2x -> (atlas_w2 x atlas_h2) for G1 (SGGX normal pooling), G2, E0, E1.
    let n2 = atlas_w2 * atlas_h2;
    let mut cov2 = vec![0.0f32; n2];
    let mut g1_oct2 = vec![[0.5f32; 2]; n2];
    let mut g2_2 = vec![[1.0f32; 4]; n2];
    let mut e0_2 = vec![[0.0f32; 4]; n2];
    let mut e1_2 = vec![[0.0f32; 4]; n2];
    let mut sggx_sum = 0.0f64;
    let mut sggx_count = 0usize;

    for y2 in 0..atlas_h2 {
        for x2 in 0..atlas_w2 {
            let i2 = y2 * atlas_w2 + x2;
            let mut w_sum = 0.0f32;
            let mut n_acc = [0.0f32; 3];
            let mut r_acc = 0.0f32;
            let mut v_acc = [0.0f32; 4];
            let mut e0_acc = [0.0f32; 4];
            let mut e1_acc = [0.0f32; 4];
            for dy in 0..2 {
                let y1 = (y2 * 2 + dy).min(atlas_h1 - 1);
                for dx in 0..2 {
                    let x1 = (x2 * 2 + dx).min(atlas_w1 - 1);
                    let i1 = y1 * atlas_w1 + x1;
                    let w = g0_cov[i1];
                    if w <= 0.0 {
                        continue;
                    }
                    w_sum += w;
                    for k in 0..3 {
                        n_acc[k] += n1_vecs[i1][k] * w;
                    }
                    r_acc += r1_vals[i1] * w;
                    for k in 0..4 {
                        v_acc[k] += vis1_vals[i1][k] * w;
                        e0_acc[k] += e0_vals[i1][k] * w;
                        e1_acc[k] += e1_vals[i1][k] * w;
                    }
                }
            }
            if w_sum > 0.0 {
                let inv_w = 1.0 / w_sum;
                cov2[i2] = (w_sum * 0.25).clamp(0.0, 1.0);
                let n_mean = [n_acc[0] * inv_w, n_acc[1] * inv_w, n_acc[2] * inv_w];
                let n_len = length3(n_mean).clamp(0.0, 1.0);
                let base_r = r_acc * inv_w;
                let sggx_r = (base_r * base_r + (1.0 - n_len * n_len)).sqrt().clamp(0.05, 1.0);
                sggx_sum += f64::from(sggx_r);
                sggx_count += 1;
                let oct = encode_oct16_normal(normalize3(n_mean));
                g1_oct2[i2] = [
                    (f32::from(oct[0]) / 32767.0 * 0.5 + 0.5).clamp(0.0, 1.0),
                    (f32::from(oct[1]) / 32767.0 * 0.5 + 0.5).clamp(0.0, 1.0),
                ];
                g2_2[i2] = v_acc.map(|v| (v * inv_w).clamp(0.0, 1.0));
                e0_2[i2] = [
                    e0_acc[0] * inv_w,
                    e0_acc[1] * inv_w,
                    e0_acc[2] * inv_w,
                    (e0_acc[3] * inv_w).clamp(0.0, 1.0),
                ];
                e1_2[i2] = [
                    (e1_acc[0] * inv_w).clamp(0.0, 1.0),
                    (e1_acc[1] * inv_w).clamp(0.0, 1.0),
                    (e1_acc[2] * inv_w).clamp(0.0, 1.0),
                    e1_acc[3] * inv_w,
                ];
            }
        }
    }

    // Downsample 4x -> (atlas_w4 x atlas_h4) for E2 polarimetric/RF.
    let n4 = atlas_w4 * atlas_h4;
    let mut cov4 = vec![0.0f32; n4];
    let mut e2_4 = vec![[0.5f32; 2]; n4];
    for y4 in 0..atlas_h4 {
        for x4 in 0..atlas_w4 {
            let i4 = y4 * atlas_w4 + x4;
            let mut w_sum = 0.0f32;
            let mut p_sum = [0.0f32; 2];
            for dy in 0..4 {
                let y1 = (y4 * 4 + dy).min(atlas_h1 - 1);
                for dx in 0..4 {
                    let x1 = (x4 * 4 + dx).min(atlas_w1 - 1);
                    let i1 = y1 * atlas_w1 + x1;
                    let w = g0_cov[i1];
                    if w <= 0.0 {
                        continue;
                    }
                    w_sum += w;
                    p_sum[0] += e2_vals[i1][0] * w;
                    p_sum[1] += e2_vals[i1][1] * w;
                }
            }
            if w_sum > 0.0 {
                cov4[i4] = (w_sum / 16.0).clamp(0.0, 1.0);
                if all_non_inferred {
                    let qi = (p_sum[0] / w_sum).clamp(-1.0, 1.0);
                    let ui = (p_sum[1] / w_sum).clamp(-1.0, 1.0);
                    e2_4[i4] = [0.5 + 0.5 * qi, 0.5 + 0.5 * ui];
                }
            }
        }
    }

    dilate_vec2_margin(&mut g1_oct2, &cov2, atlas_w2, atlas_h2, 2);
    dilate_vec4_margin(&mut g2_2, &cov2, atlas_w2, atlas_h2, 2);
    dilate_e0_margin(&mut e0_2, &cov2, atlas_w2, atlas_h2, 2);
    if all_non_inferred {
        dilate_vec4_margin(&mut e1_2, &cov2, atlas_w2, atlas_h2, 2);
        dilate_vec2_margin(&mut e2_4, &cov4, atlas_w4, atlas_h4, 2);
    }

    // Encode all 6 block-compressed textures (Desktop BC5+BC3 or Mobile EAC RG11+ETC2 RGBA8).
    let (g0_codec, g0_raw, g0_uncomp_rg8, g0_uncomp_u11, g0_psnr_db) =
        encode_rg_plane(&g0_depth, &g0_cov, atlas_w1, atlas_h1, config.mobile_codecs)?;
    let (g1_codec, g1_raw, _, _, _) = encode_rg_pairs_plane(&g1_oct2, atlas_w2, atlas_h2, config.mobile_codecs)?;
    let (g2_codec, g2_raw) = encode_rgba_plane(&g2_2, atlas_w2, atlas_h2, config.mobile_codecs, encode_g2_texel)?;
    let (e0_codec, e0_raw) = encode_rgba_plane(&e0_2, atlas_w2, atlas_h2, config.mobile_codecs, encode_e0_texel)?;
    let (e1_codec, e1_raw) = encode_rgba_plane(&e1_2, atlas_w2, atlas_h2, config.mobile_codecs, |px| {
        if all_non_inferred {
            encode_e1_texel(px)
        } else {
            [0, 0, 0, 0]
        }
    })?;
    let (e2_codec, e2_raw, _, _, _) = encode_rg_pairs_plane(&e2_4, atlas_w4, atlas_h4, config.mobile_codecs)?;

    // Build and seal the companion Q42EMF64 v4 envelope and record its exact BLAKE3 digest.
    let inv_w_sum = if crown_spec_weight_sum > 0.0 {
        1.0 / crown_spec_weight_sum
    } else {
        1.0
    };
    let mean_bins: [f64; 6] = crown_spec_bins_sum.map(|v| (v * inv_w_sum).clamp(0.0, 1.0));
    let mean_dt_k = crown_dt_k_sum * inv_w_sum;
    let emf_companion_bytes = build_companion_emf_v4(
        center,
        crown_epistemic,
        &mean_bins,
        config.crown_ambient_temp_k + mean_dt_k,
    )?;
    let emf_companion_blake3: [u8; 32] = *blake3::hash(&emf_companion_bytes).as_bytes();

    // Optional Zstd plane-split packing per plane.
    let (p0_bytes, p0_flags) = pack_plane_payload(&g0_raw, config.zstd_plane_split)?;
    let (p1_bytes, p1_flags) = pack_plane_payload(&g1_raw, config.zstd_plane_split)?;
    let (p2_bytes, p2_flags) = pack_plane_payload(&g2_raw, config.zstd_plane_split)?;
    let (p3_bytes, p3_flags) = pack_plane_payload(&e0_raw, config.zstd_plane_split)?;
    let (p4_bytes, p4_flags) = pack_plane_payload(&e1_raw, config.zstd_plane_split)?;
    let (p5_bytes, p5_flags) = pack_plane_payload(&e2_raw, config.zstd_plane_split)?;

    let inputs = [
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::G0DepthCoverage,
            codec: g0_codec,
            res_scale_num: 1,
            res_scale_den: 1,
            plane_split_flags: p0_flags,
            uncompressed_len_u32: g0_raw.len() as u32,
            bytes: &p0_bytes,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::G1OctNormalRoughness,
            codec: g1_codec,
            res_scale_num: 1,
            res_scale_den: 2,
            plane_split_flags: p1_flags,
            uncompressed_len_u32: g1_raw.len() as u32,
            bytes: &p1_bytes,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::G2DirectionalVisAo,
            codec: g2_codec,
            res_scale_num: 1,
            res_scale_den: 2,
            plane_split_flags: p2_flags,
            uncompressed_len_u32: g2_raw.len() as u32,
            bytes: &p2_bytes,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::E0VisibleSpectralBasis,
            codec: e0_codec,
            res_scale_num: 1,
            res_scale_den: 2,
            plane_split_flags: p3_flags,
            uncompressed_len_u32: e0_raw.len() as u32,
            bytes: &p3_bytes,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::E1BioOpticalUvNirSwirLwir,
            codec: e1_codec,
            res_scale_num: 1,
            res_scale_den: 2,
            plane_split_flags: p4_flags,
            uncompressed_len_u32: e1_raw.len() as u32,
            bytes: &p4_bytes,
        },
        ImpostorPlaneInputV2 {
            plane_kind: ImpostorPlaneKind::E2PolarimetricRf,
            codec: e2_codec,
            res_scale_num: 1,
            res_scale_den: 4,
            plane_split_flags: p5_flags,
            uncompressed_len_u32: e2_raw.len() as u32,
            bytes: &p5_bytes,
        },
    ];

    let mut flags = FLAG_HEMI_OCTAHEDRAL | FLAG_DEPTH_IN_ALPHA | FLAG_PBR_METALLIC_ROUGHNESS;
    if bvh.materials.iter().any(|m| m.wind_trunk_stiffness > 0.0 || m.wind_phase_height > 0.0) {
        flags |= 1 << 4;
    }

    let header = ImpostorSectionV2Header {
        crop_wh: [crop_w as u16, crop_h as u16],
        grid_dim: config.grid_dim,
        view_resolution: config.view_resolution,
        sphere_center: center,
        sphere_radius: radius,
        wind_trunk_stiffness: (wind_stiff_sum * inv_w_sum) as f32,
        wind_phase_height: (wind_phase_sum * inv_w_sum) as f32,
        epistemic_class: crown_epistemic as u8,
        band_validity_mask: crown_mask.bits() as u8,
        emf_companion_blake3,
        flags,
        ..ImpostorSectionV2Header::default()
    };

    let section_len = impostor_v2_encoded_len(&inputs).map_err(|e| e.to_string())?;
    let mut impo_section_bytes = vec![0u8; section_len];
    let written = encode_impostor_section_v2(&header, &inputs, &mut impo_section_bytes)
        .map_err(|e| e.to_string())?;
    impo_section_bytes.truncate(written);

    let mut descs = [ImpostorPlaneDescriptorV2::zeroed(); MAX_IMPOSTOR_PLANES_V2];
    let (decoded_hdr, decoded_count) =
        decode_impostor_section_v2(&impo_section_bytes, &mut descs).map_err(|e| e.to_string())?;
    if decoded_count != 6 {
        return Err("IMPO v2 readback plane count mismatch".into());
    }

    let mean_sggx_roughness = if sggx_count > 0 {
        (sggx_sum / sggx_count as f64) as f32
    } else {
        0.5
    };

    Ok(BakedEmfImpostorV2 {
        header: decoded_hdr,
        impo_section_bytes,
        emf_companion_bytes,
        emf_companion_blake3,
        g0_uncompressed_bytes: g0_uncomp_rg8,
        g0_uncompressed_u11: g0_uncomp_u11,
        g0_psnr_db,
        archetype_count: bvh.archetypes.len(),
        instance_count: bvh.instances.len(),
        effective_triangle_count: bvh.effective_triangle_count(),
        bvh_ram_bytes: bvh.estimated_memory_bytes(),
        covered_texel_count,
        mean_sggx_roughness,
    })
}

/// Result metrics returned by holdout ray-tracing silhouette & PSNR verification.
#[derive(Clone, Debug, PartialEq)]
pub struct ImpostorHoldoutVerification {
    pub holdout_view_count: usize,
    pub mean_silhouette_iou: f64,
    pub min_silhouette_iou: f64,
    pub holdout_depth_psnr_db: f64,
    pub holdout_coverage_psnr_db: f64,
    pub g0_codec: ImpostorBlockCodec,
    pub plane_count: usize,
    pub all_planes_64b_aligned: bool,
    pub holo_0x0306_present: bool,
}

/// Evaluate off-grid holdout angles from a sealed `IMPO` v2 `.10d` against ground-truth `bvh`.
pub fn evaluate_holdout_silhouette_and_psnr(
    sealed_10d: &[u8],
    bvh: &TwoLevelOrganBvh,
    holdout_dirs: &[[f32; 3]],
    aa_samples: usize,
) -> Result<ImpostorHoldoutVerification, String> {
    if holdout_dirs.is_empty() {
        return Err("At least one holdout direction is required".into());
    }
    let loaded = decode_load_10d(sealed_10d)?;
    let holo_0x0306_present = loaded.holo_segment_count > 0 || loaded.active_harmonic_order > 0;
    let Some(LoadedImpostorSection::V2 { header, planes }) = loaded.impostor else {
        return Err("Expected an IMPO v2 section inside sealed .10d".into());
    };
    let all_planes_64b_aligned = planes
        .iter()
        .all(|p| p.descriptor.aligned_offset_u32 as usize % QAP_IMPOSTOR_PLANE_ALIGN == 0);
    let g0_plane = planes
        .iter()
        .find(|p| p.descriptor.plane_kind == ImpostorPlaneKind::G0DepthCoverage as u8)
        .ok_or("IMPO v2 missing G0DepthCoverage plane")?;
    let g0_codec = ImpostorBlockCodec::from_u8(g0_plane.descriptor.codec)
        .ok_or("Invalid G0 block codec")?;

    let grid = usize::from(header.grid_dim);
    let crop_w = usize::from(header.crop_wh[0]);
    let crop_h = usize::from(header.crop_wh[1]);
    let view_res = usize::from(header.view_resolution).max(crop_w).max(crop_h);
    let atlas_w = (grid * crop_w) as u32;
    let atlas_h = (grid * crop_h) as u32;

    let raw_g0_blocks = unpack_plane_payload(g0_plane)?;
    let (decoded_depth, decoded_cov) = decode_g0_to_float(&raw_g0_blocks, g0_codec, atlas_w, atlas_h)?;

    let mut iou_sum = 0.0f64;
    let mut iou_min = 1.0f64;
    let mut depth_sse = 0.0f64;
    let mut depth_cnt = 0usize;
    let mut cov_sse = 0.0f64;
    let mut cov_cnt = 0usize;
    let aa_offsets = aa_pattern(aa_samples.max(1).min(8));
    let inv_aa = 1.0 / aa_offsets.len() as f32;
    let inv_grid_m1 = 1.0 / (grid - 1) as f32;

    for &raw_dir in holdout_dirs {
        let mut dir = normalize3(raw_dir);
        if dir[2] < 0.0 {
            dir[2] = dir[2].abs();
            dir = normalize3(dir);
        }
        let h_frame = frame_from_dir(dir, header.sphere_radius, crop_w, crop_h, view_res);
        let blend = sample_impostor_blend_weights(dir, header.grid_dim);
        let neighbor_frames: [TracedViewFrame; 3] = std::array::from_fn(|k| {
            let tidx = usize::from(blend.view_indices[k]);
            let vx = tidx % grid;
            let vy = tidx / grid;
            let uv = [vx as f32 * inv_grid_m1, vy as f32 * inv_grid_m1];
            view_frame_from_oct_uv(uv, header.sphere_radius, crop_w, crop_h, view_res)
        });

        let mut inter = 0usize;
        let mut union = 0usize;
        for ly in 0..crop_h {
            for lx in 0..crop_w {
                let mut gt_hits = 0usize;
                let mut gt_depth_sum = 0.0f32;
                for &[ox, oy] in &aa_offsets {
                    let u = ((lx as f32 + ox) / crop_w as f32) - 0.5;
                    let v = 0.5 - ((ly as f32 + oy) / crop_h as f32);
                    let ro = [
                        header.sphere_center[0]
                            + h_frame.right[0] * (u * h_frame.span_x)
                            + h_frame.up[0] * (v * h_frame.span_y)
                            + h_frame.dir[0] * header.sphere_radius,
                        header.sphere_center[1]
                            + h_frame.right[1] * (u * h_frame.span_x)
                            + h_frame.up[1] * (v * h_frame.span_y)
                            + h_frame.dir[1] * header.sphere_radius,
                        header.sphere_center[2]
                            + h_frame.right[2] * (u * h_frame.span_x)
                            + h_frame.up[2] * (v * h_frame.span_y)
                            + h_frame.dir[2] * header.sphere_radius,
                    ];
                    let rd = [-h_frame.dir[0], -h_frame.dir[1], -h_frame.dir[2]];
                    if let Some(hit) = bvh.intersect_closest(ro, rd, 0.0, 2.0 * header.sphere_radius) {
                        gt_hits += 1;
                        gt_depth_sum += (hit.t / (2.0 * header.sphere_radius)).clamp(0.0, 1.0);
                    }
                }
                let gt_cov = (gt_hits as f32 * inv_aa).clamp(0.0, 1.0);
                let gt_depth = if gt_hits > 0 {
                    gt_depth_sum / gt_hits as f32
                } else {
                    1.0
                };

                // Reconstruct off-grid view via ray-height reprojection across the 3 barycentric neighbors.
                let u_c = ((lx as f32 + 0.5) / crop_w as f32) - 0.5;
                let v_c = 0.5 - ((ly as f32 + 0.5) / crop_h as f32);
                let ray_origin_hold = [
                    header.sphere_center[0]
                        + h_frame.right[0] * (u_c * h_frame.span_x)
                        + h_frame.up[0] * (v_c * h_frame.span_y)
                        + h_frame.dir[0] * header.sphere_radius,
                    header.sphere_center[1]
                        + h_frame.right[1] * (u_c * h_frame.span_x)
                        + h_frame.up[1] * (v_c * h_frame.span_y)
                        + h_frame.dir[1] * header.sphere_radius,
                    header.sphere_center[2]
                        + h_frame.right[2] * (u_c * h_frame.span_x)
                        + h_frame.up[2] * (v_c * h_frame.span_y)
                        + h_frame.dir[2] * header.sphere_radius,
                ];
                let (pred_depth, pred_cov) = sample_parallax_impostor_g0(
                    &decoded_depth,
                    &decoded_cov,
                    atlas_w as usize,
                    grid,
                    crop_w,
                    crop_h,
                    header.sphere_center,
                    header.sphere_radius,
                    ray_origin_hold,
                    [-h_frame.dir[0], -h_frame.dir[1], -h_frame.dir[2]],
                    &blend.view_indices,
                    &blend.weights,
                    &neighbor_frames,
                );

                let gt_solid = gt_cov >= 0.45;
                let pred_solid = pred_cov >= 0.40;
                if gt_solid && pred_solid {
                    inter += 1;
                }
                if gt_solid || pred_solid {
                    union += 1;
                }
                if gt_solid && pred_solid {
                    let dd = f64::from(gt_depth - pred_depth);
                    depth_sse += dd * dd;
                    depth_cnt += 1;
                }
                let dc = f64::from(gt_cov - pred_cov);
                cov_sse += dc * dc;
                cov_cnt += 1;
            }
        }
        let view_iou = if union > 0 {
            inter as f64 / union as f64
        } else {
            1.0
        };
        iou_sum += view_iou;
        iou_min = iou_min.min(view_iou);
    }

    let depth_psnr_db = if depth_cnt == 0 {
        0.0
    } else {
        let mse = depth_sse / depth_cnt as f64;
        if mse <= 1e-12 {
            120.0
        } else {
            10.0 * (1.0 / mse).log10()
        }
    };
    let cov_psnr_db = if cov_cnt == 0 {
        0.0
    } else {
        let mse = cov_sse / cov_cnt as f64;
        if mse <= 1e-12 {
            120.0
        } else {
            10.0 * (1.0 / mse).log10()
        }
    };

    Ok(ImpostorHoldoutVerification {
        holdout_view_count: holdout_dirs.len(),
        mean_silhouette_iou: iou_sum / holdout_dirs.len() as f64,
        min_silhouette_iou: iou_min,
        holdout_depth_psnr_db: depth_psnr_db,
        holdout_coverage_psnr_db: cov_psnr_db,
        g0_codec,
        plane_count: planes.len(),
        all_planes_64b_aligned,
        holo_0x0306_present,
    })
}

impl AssetHost<'_> {
    /// Bake a Two-Level BLAS/TLAS multi-band EMF orthographic `IMPO` v2 section,
    /// inject it cleanly onto a `.10d` container (preserving/upgrading `HOLO` `0x0306`),
    /// and emit its companion `Q42EMF64` v4 spectral/epistemic envelope.
    pub(crate) fn bake_raytraced_emf_impostor_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "source_10d",
                "archetype_resources",
                "impostor_grid",
                "impostor_view_resolution",
                "aa_samples",
                "mobile_codecs",
                "zstd_plane_split",
                "crown_ambient_temp_k",
                "solar_direction",
            ],
        )?;
        let src_bytes = read_10d_bytes_arg(self, required(args, "source_10d")?)?;
        let grid = count(args, "impostor_grid", DEFAULT_BAKE_GRID, 32)? as u16;
        let view_resolution =
            count(args, "impostor_view_resolution", DEFAULT_BAKE_RESOLUTION, 256)? as u16;
        let aa_samples = count(args, "aa_samples", DEFAULT_AA_SAMPLES, 16)? as u8;
        let mobile_codecs = boolean(args, "mobile_codecs", false)?;
        let zstd_plane_split = boolean(args, "zstd_plane_split", false)?;
        let crown_ambient_temp_k = number(args, "crown_ambient_temp_k", 293.15)?;
        let solar_direction = match args.get("solar_direction") {
            Some(v) => vector::<3>(v)?.map(|x| x as f32),
            None => [0.42, 0.85, 0.31],
        };

        let mut archetype_lookup: Vec<(Option<String>, Vec<u8>)> = Vec::new();
        if let Some(arch_list) = args.get("archetype_resources") {
            for item in crate::list(arch_list)? {
                match item {
                    Value::Record(row) if row.contains_key("resource") => {
                        fields(row, &["leaf_key", "resource", "taxon_or_class_iri"])?;
                        let key = row.get("leaf_key").map(text).transpose()?.map(str::to_owned);
                        let res_bytes = read_10d_bytes_arg(self, required(row, "resource")?)?;
                        archetype_lookup.push((key, res_bytes));
                    }
                    other => {
                        let res_bytes = read_10d_bytes_arg(self, other)?;
                        archetype_lookup.push((None, res_bytes));
                    }
                }
            }
        }

        let cfg = EmfImpostorBakeConfig {
            grid_dim: grid,
            view_resolution,
            aa_samples,
            mobile_codecs,
            zstd_plane_split,
            solar_direction,
            crown_ambient_temp_k,
            default_leaf_params: None,
        };

        let arch_refs: Vec<(Option<&str>, &[u8])> = archetype_lookup
            .iter()
            .map(|(k, b)| (k.as_deref(), b.as_slice()))
            .collect();
        let (sealed_10d, baked) =
            self.bake_and_inject_impostor_on_bytes(&src_bytes, &arch_refs, cfg)?;

        let asset_sha256 = format!("{:x}", Sha256::digest(&sealed_10d));
        let emf_blake3_hex = hex_encode_lower(&baked.emf_companion_blake3);
        let mut asset_handle = self.admit_encoded("10d", sealed_10d)?;
        crate::propagate_textures(required(args, "source_10d")?, &mut asset_handle);
        let impo_handle = self.admit_encoded("bin", baked.impo_section_bytes.clone())?;
        let emf_handle = self.admit_encoded("emf", baked.emf_companion_bytes.clone())?;
        let metrics = baked_metrics_record(&baked, cfg);

        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset_handle),
            ("asset_sha256".into(), Value::String(asset_sha256)),
            ("impo_section".into(), impo_handle),
            ("emf_companion".into(), emf_handle),
            ("emf_companion_blake3".into(), Value::String(emf_blake3_hex)),
            (
                "epistemic_class".into(),
                Value::U64(u64::from(baked.header.epistemic_class)),
            ),
            (
                "band_validity_mask".into(),
                Value::U64(u64::from(baked.header.band_validity_mask)),
            ),
            ("impostor_metrics".into(), metrics),
        ])))
    }

    /// Verify off-grid holdout silhouette IoU and decoded `G0` depth/coverage PSNR on a baked `.10d`.
    pub(crate) fn verify_impostor_silhouette_psnr(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "impostor_10d",
                "reference_10d",
                "archetype_resources",
                "holdout_directions",
                "aa_samples",
            ],
        )?;
        let impostor_bytes = read_10d_bytes_arg(self, required(args, "impostor_10d")?)?;
        let ref_bytes = match args.get("reference_10d") {
            Some(v) => read_10d_bytes_arg(self, v)?,
            None => impostor_bytes.clone(),
        };
        let aa_samples = count(args, "aa_samples", DEFAULT_AA_SAMPLES, 8)?;

        let mut archetype_lookup: Vec<(Option<String>, Vec<u8>)> = Vec::new();
        if let Some(arch_list) = args.get("archetype_resources") {
            for item in crate::list(arch_list)? {
                match item {
                    Value::Record(row) if row.contains_key("resource") => {
                        fields(row, &["leaf_key", "resource", "taxon_or_class_iri"])?;
                        let key = row.get("leaf_key").map(text).transpose()?.map(str::to_owned);
                        let res_bytes = read_10d_bytes_arg(self, required(row, "resource")?)?;
                        archetype_lookup.push((key, res_bytes));
                    }
                    other => {
                        let res_bytes = read_10d_bytes_arg(self, other)?;
                        archetype_lookup.push((None, res_bytes));
                    }
                }
            }
        }
        let arch_refs: Vec<(Option<&str>, &[u8])> = archetype_lookup
            .iter()
            .map(|(k, b)| (k.as_deref(), b.as_slice()))
            .collect();
        let bvh = build_bvh_from_10d_container(&ref_bytes, &arch_refs, None)?;
        self.charge(
            (bvh.effective_triangle_count() as usize).saturating_mul(8),
            bvh.estimated_memory_bytes(),
        )?;

        let holdouts: Vec<[f32; 3]> = if let Some(dirs_val) = args.get("holdout_directions") {
            let list_vals = crate::list(dirs_val)?;
            if list_vals.is_empty() || list_vals.len() > MAX_HOLD_VIEWS {
                return Err(format!("holdout_directions must contain 1..={MAX_HOLD_VIEWS} vectors"));
            }
            list_vals
                .iter()
                .map(|v| Ok(vector::<3>(v)?.map(|c| c as f32)))
                .collect::<Result<Vec<_>, String>>()?
        } else {
            vec![
                [0.35, 0.25, 0.90],
                [-0.45, 0.30, 0.84],
                [0.20, -0.55, 0.81],
                [-0.30, -0.40, 0.86],
                [0.65, 0.15, 0.74],
                [0.12, 0.62, 0.77],
            ]
        };

        let report =
            evaluate_holdout_silhouette_and_psnr(&impostor_bytes, &bvh, &holdouts, aa_samples)?;

        Ok(Value::Record(BTreeMap::from([
            (
                "holdout_view_count".into(),
                Value::U64(report.holdout_view_count as u64),
            ),
            (
                "mean_silhouette_iou".into(),
                Value::F64(report.mean_silhouette_iou),
            ),
            (
                "min_silhouette_iou".into(),
                Value::F64(report.min_silhouette_iou),
            ),
            (
                "holdout_depth_psnr_db".into(),
                Value::F64(report.holdout_depth_psnr_db),
            ),
            (
                "holdout_coverage_psnr_db".into(),
                Value::F64(report.holdout_coverage_psnr_db),
            ),
            ("plane_count".into(), Value::U64(report.plane_count as u64)),
            (
                "all_planes_64b_aligned".into(),
                Value::Bool(report.all_planes_64b_aligned),
            ),
            (
                "holo_0x0306_present".into(),
                Value::Bool(report.holo_0x0306_present),
            ),
        ])))
    }

    /// Helper invoked directly by `leaf_assembly_sealer.rs` and `bake_raytraced_emf_impostor_10d`.
    pub(crate) fn bake_and_inject_impostor_on_bytes(
        &mut self,
        source_10d: &[u8],
        archetypes: &[(Option<&str>, &[u8])],
        cfg: EmfImpostorBakeConfig,
    ) -> Result<(Vec<u8>, BakedEmfImpostorV2), String> {
        let bvh = build_bvh_from_10d_container(source_10d, archetypes, cfg.default_leaf_params)?;
        let tile_est = usize::from(cfg.grid_dim)
            * usize::from(cfg.grid_dim)
            * usize::from(cfg.view_resolution)
            * usize::from(cfg.view_resolution);
        self.charge(
            tile_est.saturating_mul(usize::from(cfg.aa_samples)),
            bvh.estimated_memory_bytes().saturating_add(tile_est * 16),
        )?;
        let baked = bake_two_level_emf_impostor_v2(&bvh, cfg)?;
        let sealed = inject_or_replace_impostor_section_10d(source_10d, &baked.impo_section_bytes)
            .map_err(|e| format!("IMPO .10d injection: {e}"))?;
        Ok((sealed, baked))
    }

    /// Private-module-safe wrapper invoked by `leaf_assembly_sealer.rs` when `bake_emf_impostor` is enabled.
    pub(crate) fn bake_and_attach_emf_impostor_for_assembly(
        &mut self,
        assembly_10d: &[u8],
        archetypes: &[(Option<&str>, &[u8])],
        grid: u16,
        view_resolution: u16,
        aa_samples: u8,
        mobile_codecs: bool,
        zstd_plane_split: bool,
    ) -> Result<(Vec<u8>, Vec<u8>, String, Value), String> {
        let cfg = EmfImpostorBakeConfig {
            grid_dim: grid,
            view_resolution,
            aa_samples,
            mobile_codecs,
            zstd_plane_split,
            ..EmfImpostorBakeConfig::default()
        };
        let (sealed_10d, baked) =
            self.bake_and_inject_impostor_on_bytes(assembly_10d, archetypes, cfg)?;
        let blake3_hex = hex_encode_lower(&baked.emf_companion_blake3);
        let metrics = baked_metrics_record(&baked, cfg);
        Ok((sealed_10d, baked.emf_companion_bytes, blake3_hex, metrics))
    }
}

pub(crate) fn baked_metrics_record(baked: &BakedEmfImpostorV2, cfg: EmfImpostorBakeConfig) -> Value {
    Value::Record(BTreeMap::from([
        ("grid_dim".into(), Value::U64(u64::from(baked.header.grid_dim))),
        (
            "view_resolution".into(),
            Value::U64(u64::from(baked.header.view_resolution)),
        ),
        (
            "crop_width".into(),
            Value::U64(u64::from(baked.header.crop_wh[0])),
        ),
        (
            "crop_height".into(),
            Value::U64(u64::from(baked.header.crop_wh[1])),
        ),
        (
            "plane_count".into(),
            Value::U64(u64::from(baked.header.plane_count)),
        ),
        (
            "archetype_count".into(),
            Value::U64(baked.archetype_count as u64),
        ),
        (
            "instance_count".into(),
            Value::U64(baked.instance_count as u64),
        ),
        (
            "effective_triangle_count".into(),
            Value::U64(baked.effective_triangle_count),
        ),
        (
            "bvh_ram_bytes".into(),
            Value::U64(baked.bvh_ram_bytes as u64),
        ),
        ("mobile_codecs".into(), Value::Bool(cfg.mobile_codecs)),
        ("zstd_plane_split".into(), Value::Bool(cfg.zstd_plane_split)),
        (
            "covered_texel_count".into(),
            Value::U64(baked.covered_texel_count as u64),
        ),
        (
            "mean_sggx_roughness".into(),
            Value::F64(f64::from(baked.mean_sggx_roughness)),
        ),
        ("g0_psnr_db".into(), Value::F64(baked.g0_psnr_db)),
    ]))
}

pub(crate) fn hex_encode_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn read_10d_bytes_arg(host: &AssetHost<'_>, handle: &Value) -> Result<Vec<u8>, String> {
    if let Ok(TypedArtifact::SceneGraph10d(sg)) = host.workspace.typed(handle) {
        return Ok(sg.fields().as_10d_bytes().to_vec());
    }
    if let Ok(TypedArtifact::FieldLattice(fl)) = host.workspace.typed(handle) {
        if let FieldLattice::TenD(f) = fl.as_ref() {
            return Ok(f.as_10d_bytes().to_vec());
        }
    }
    let res = encoded_resource(host, handle)?;
    if res.kind != "10d" {
        return Err(format!("Expected a .10d resource, got '{}'", res.kind));
    }
    Ok(res.bytes.clone())
}

/// Extract a [`TwoLevelOrganBvh`] from either a monolithic `.10d` mesh OR an `AREF`/`INST`/`IOVR` assembly.
pub fn build_bvh_from_10d_container(
    container_10d: &[u8],
    archetypes: &[(Option<&str>, &[u8])],
    default_leaf_params: Option<LeafOpticalBiophysicsParams>,
) -> Result<TwoLevelOrganBvh, String> {
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut records = scratch;
    if let Ok(view) = TypedPayloadResolver::new(container_10d, &[], &mut scratch, &mut records) {
        let aref_count = view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).count();
        if aref_count > 0 {
            let mut key_map: HashMap<u64, &[u8]> = HashMap::new();
            let mut entity_map: HashMap<[u8; 16], &[u8]> = HashMap::new();
            let mut digest_map: HashMap<[u8; 32], &[u8]> = HashMap::new();
            for &(opt_key, arch_bytes) in archetypes {
                if let Some(key) = opt_key {
                    key_map.insert(qualia_core_db::q_hash(key), arch_bytes);
                    key_map.insert(qualia_core_db::q_hash(&hmc_entry_key_iri(key)), arch_bytes);
                }
                let sha: [u8; 32] = Sha256::digest(arch_bytes).into();
                digest_map.insert(sha, arch_bytes);
                digest_map.insert(*blake3::hash(arch_bytes).as_bytes(), arch_bytes);
                let mut a_s = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
                let mut a_r = a_s;
                if let Ok(a_view) = TypedPayloadResolver::new(arch_bytes, &[], &mut a_s, &mut a_r) {
                    if let Some(id) = a_view.identity() {
                        entity_map.insert(id.entity_id.0, arch_bytes);
                    }
                }
            }

            let mut inst_batch: Vec<InstanceBatchRecord> = Vec::new();
            if let Some(Ok(batch)) = view.payloads_of_kind(FIELD_KIND_INSTANCE_BATCH).next() {
                inst_batch.resize(aref_count, InstanceBatchRecord::default());
                let _ = decode_instance_batch_into(batch.bytes, &mut inst_batch)
                    .map_err(|e| format!("INST batch decode: {e:?}"))?;
            }

            let mut blas_list: Vec<OrganArchetypeBlas> = Vec::new();
            let mut mat_list: Vec<OrganMaterialEmf> = Vec::new();
            let mut resolved_ptr_to_arch_idx: HashMap<usize, u16> = HashMap::new();
            let mut instances = Vec::with_capacity(aref_count);

            let iovr_fields: Vec<_> = view
                .payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            let aref_fields: Vec<_> = view
                .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;

            let mut coeff_buf = [qualia_core_db::container_10d::SsmInstanceCoeff::default();
                MAX_INSTANCE_SSM_COEFFS];
            for (slot, aref_field) in aref_fields.iter().enumerate() {
                let aref = decode_archetype_ref_record(aref_field.bytes)
                    .map_err(|e| format!("AREF decode at slot {slot}: {e:?}"))?;
                let arch_bytes = key_map
                    .get(&aref.subresource_key_hash)
                    .copied()
                    .or_else(|| digest_map.get(&aref.archetype_digest).copied())
                    .or_else(|| entity_map.get(&aref.archetype_entity_id).copied())
                    .ok_or_else(|| {
                        format!(
                            "Assembly slot {slot} archetype not provided in archetype_resources"
                        )
                    })?;

                let ptr_key = arch_bytes.as_ptr() as usize;
                let archetype_idx = if let Some(&existing) = resolved_ptr_to_arch_idx.get(&ptr_key) {
                    existing
                } else {
                    let mat_base = u16::try_from(mat_list.len())
                        .map_err(|_| "Impostor material table exceeds u16::MAX".to_string())?;
                    let (blas, mats) = decode_single_archetype_blas(
                        arch_bytes,
                        mat_base,
                        default_leaf_params.as_ref(),
                    )?;
                    let idx = u16::try_from(blas_list.len())
                        .map_err(|_| "Impostor archetype table exceeds u16::MAX".to_string())?;
                    blas_list.push(blas);
                    mat_list.extend(mats);
                    resolved_ptr_to_arch_idx.insert(ptr_key, idx);
                    idx
                };

                let (motor_f32, scale, physio) = if let Some(iovr_f) = iovr_fields.get(slot) {
                    let (hdr, phys_opt, _) =
                        decode_instance_overrides_with_physiology_into(iovr_f.bytes, &mut coeff_buf)
                            .map_err(|e| format!("IOVR decode at slot {slot}: {e:?}"))?;
                    let phys_raw = phys_opt.map(|p| convert_iovr_phys_to_leaf_8b(p)).unwrap_or([0; 4]);
                    (hdr.local_pga_motor, hdr.uniform_scale, phys_raw)
                } else if let Some(inst) = inst_batch.get(slot) {
                    let pga = [
                        inst.pga_rotor[0],
                        inst.pga_rotor[1],
                        inst.pga_rotor[2],
                        inst.pga_rotor[3],
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                    ];
                    (pga, inst.uniform_scale, [0; 4])
                } else {
                    ([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1.0, [0; 4])
                };

                let (rotation_xyzw, translation) = decompose_pga_motor(motor_f32)?;
                let seed = inst_batch
                    .get(slot)
                    .map_or(slot as u32 + 1, |i| (i.proc_seed as u32).max(1));
                instances.push(OrganInstance {
                    rotation_xyzw,
                    translation,
                    scale,
                    archetype_idx,
                    material_override: u16::MAX,
                    physio_override_8b: physio,
                    seed,
                });
            }
            return TwoLevelOrganBvh::build(blas_list, mat_list, instances);
        }
    }

    // Fallback: decode single leaf/mesh container directly via decode_load_10d_with_emf(orbit_fit=false).
    let (blas, mats) = decode_single_archetype_blas(container_10d, 0, default_leaf_params.as_ref())?;
    TwoLevelOrganBvh::build(
        vec![blas],
        mats,
        vec![OrganInstance {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            translation: [0.0; 3],
            scale: 1.0,
            archetype_idx: 0,
            material_override: u16::MAX,
            physio_override_8b: [0; 4],
            seed: 1,
        }],
    )
}

fn decode_single_archetype_blas(
    bytes: &[u8],
    mat_offset: u16,
    default_leaf_params: Option<&LeafOpticalBiophysicsParams>,
) -> Result<(OrganArchetypeBlas, Vec<OrganMaterialEmf>), String> {
    let loaded = decode_load_10d_with_emf(bytes, false, None)?;
    if loaded.positions.is_empty() || loaded.indices.len() < 3 {
        return Err("Archetype .10d contains empty mesh geometry".into());
    }
    let mesh = Mesh {
        positions: loaded.positions,
        triangles: loaded
            .indices
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect(),
        min: [0.0; 3],
        max: [0.0; 3],
    };

    let (emf_mats, face_mats) = if loaded.materials.is_empty() {
        let m = OrganMaterialEmf::from_material_record(
            &MaterialRecord::legacy_default(),
            default_leaf_params,
        );
        (vec![m], vec![mat_offset; mesh.triangles.len()])
    } else {
        let emf_mats: Vec<OrganMaterialEmf> = loaded
            .materials
            .iter()
            .map(|m| OrganMaterialEmf::from_material_record(m, default_leaf_params))
            .collect();
        let mut face_mats = vec![mat_offset; mesh.triangles.len()];
        for range in &loaded.ranges {
            let start = range.first_index as usize / 3;
            let count = range.index_count as usize / 3;
            let local_slot = loaded
                .materials
                .iter()
                .position(|m| m.id == range.material_id)
                .unwrap_or(0) as u16;
            for dst in face_mats.iter_mut().skip(start).take(count) {
                *dst = mat_offset
                    .checked_add(local_slot)
                    .ok_or("Impostor material slot count exceeds u16::MAX")?;
            }
        }
        (emf_mats, face_mats)
    };

    let blas = OrganArchetypeBlas::build(
        &mesh,
        loaded.uv0.unwrap_or_default(),
        loaded.colors,
        face_mats,
    )?;
    Ok((blas, emf_mats))
}

#[inline]
fn convert_iovr_phys_to_leaf_8b(ovr: PhysiologicalEmfOverride8) -> [u16; 4] {
    if ovr.is_neutral() {
        return [0; 4];
    }
    let [chlorophyll, turgor, antho_scorch, dt_k] = ovr.to_normalized();
    let drought = (1.0 - turgor).clamp(0.0, 1.0);
    let fire_scorch = (1.0 - chlorophyll).clamp(0.0, 1.0) * 0.65;
    pack_physiological_override_8b(drought, antho_scorch, fire_scorch, dt_k)
}

/// Convert `[s, e23, e31, e12, e01, e02, e03, e0123]` into normalized `[qx, qy, qz, qw]` and `[tx, ty, tz]`.
fn decompose_pga_motor(pga: [f32; 8]) -> Result<([f32; 4], [f32; 3]), String> {
    let [s, e23, e31, e12, e01, e02, e03, e0123] = pga.map(f64::from);
    let motor = Motor {
        r_w: s,
        r_x: e23,
        r_y: e31,
        r_z: e12,
        d_w: e0123,
        d_x: -e01,
        d_y: -e02,
        d_z: -e03,
    };
    if !valid_motor(&motor) {
        return Err("PGA motor must be finite, unit-norm, and Plücker-orthogonal".into());
    }
    let t = motor.transform_point([0.0; 3]);
    let rot_only = Motor {
        d_w: 0.0,
        d_x: 0.0,
        d_y: 0.0,
        d_z: 0.0,
        ..motor
    };
    let c0 = rot_only.transform_point([1.0, 0.0, 0.0]);
    let c1 = rot_only.transform_point([0.0, 1.0, 0.0]);
    let c2 = rot_only.transform_point([0.0, 0.0, 1.0]);
    let q = mat3_to_quat(c0, c1, c2);
    Ok((q, [t[0] as f32, t[1] as f32, t[2] as f32]))
}

fn mat3_to_quat(c0: [f64; 3], c1: [f64; 3], c2: [f64; 3]) -> [f32; 4] {
    let m00 = c0[0];
    let m10 = c0[1];
    let m20 = c0[2];
    let m01 = c1[0];
    let m11 = c1[1];
    let m21 = c1[2];
    let m02 = c2[0];
    let m12 = c2[1];
    let m22 = c2[2];
    let tr = m00 + m11 + m22;
    let (x, y, z, w) = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        ((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        (0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        ((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        ((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
    };
    let norm = (x * x + y * y + z * z + w * w).sqrt().max(1e-12);
    [
        (x / norm) as f32,
        (y / norm) as f32,
        (z / norm) as f32,
        (w / norm) as f32,
    ]
}

// ---------------------------------------------------------------------------
// Compact Pre-Order BVH Builder & Intersection Kernels
// ---------------------------------------------------------------------------

fn build_compact_bvh(aabbs: &[([f32; 3], [f32; 3])]) -> (Vec<BvhNode>, Vec<u32>) {
    let n = aabbs.len();
    let mut indices: Vec<u32> = (0..n as u32).collect();
    let mut nodes: Vec<BvhNode> = Vec::with_capacity((n * 2 / BVH_LEAF_CAPACITY).max(8));
    if n > 0 {
        build_bvh_rec(aabbs, &mut indices, 0..n, &mut nodes);
    }
    (nodes, indices)
}

fn build_bvh_rec(
    aabbs: &[([f32; 3], [f32; 3])],
    indices: &mut [u32],
    range: core::ops::Range<usize>,
    nodes: &mut Vec<BvhNode>,
) -> usize {
    let node_idx = nodes.len();
    nodes.push(BvhNode::default());

    let mut bmin = [f32::INFINITY; 3];
    let mut bmax = [f32::NEG_INFINITY; 3];
    let mut cmin = [f32::INFINITY; 3];
    let mut cmax = [f32::NEG_INFINITY; 3];
    for &prim in &indices[range.clone()] {
        let (pmin, pmax) = aabbs[prim as usize];
        for axis in 0..3 {
            bmin[axis] = bmin[axis].min(pmin[axis]);
            bmax[axis] = bmax[axis].max(pmax[axis]);
            let c = 0.5 * (pmin[axis] + pmax[axis]);
            cmin[axis] = cmin[axis].min(c);
            cmax[axis] = cmax[axis].max(c);
        }
    }

    let count = range.end - range.start;
    if count <= BVH_LEAF_CAPACITY {
        nodes[node_idx] = BvhNode {
            bounds_min: bmin,
            payload: range.start as u32,
            bounds_max: bmax,
            prim_count: count as u32,
        };
        return node_idx;
    }

    let ext = [cmax[0] - cmin[0], cmax[1] - cmin[1], cmax[2] - cmin[2]];
    let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
        0
    } else if ext[1] >= ext[2] {
        1
    } else {
        2
    };

    let split_pos = if ext[axis] > 1e-7 {
        let mid_c = 0.5 * (cmin[axis] + cmax[axis]);
        let mut i = range.start;
        let mut j = range.end;
        while i < j {
            let p = indices[i] as usize;
            let c = 0.5 * (aabbs[p].0[axis] + aabbs[p].1[axis]);
            if c < mid_c {
                i += 1;
            } else {
                j -= 1;
                indices.swap(i, j);
            }
        }
        if i == range.start || i == range.end {
            range.start + count / 2
        } else {
            i
        }
    } else {
        range.start + count / 2
    };

    let _left = build_bvh_rec(aabbs, indices, range.start..split_pos, nodes);
    let right = build_bvh_rec(aabbs, indices, split_pos..range.end, nodes);
    nodes[node_idx] = BvhNode {
        bounds_min: bmin,
        payload: right as u32,
        bounds_max: bmax,
        prim_count: 0,
    };
    node_idx
}

#[inline]
fn safe_recip(v: f32) -> f32 {
    if v.abs() < 1.0e-18 {
        if v.is_sign_negative() {
            -1.0e18
        } else {
            1.0e18
        }
    } else {
        1.0 / v
    }
}

#[inline]
fn intersect_aabb(
    origin: [f32; 3],
    inv_dir: [f32; 3],
    bmin: [f32; 3],
    bmax: [f32; 3],
    t_min_in: f32,
    t_max_in: f32,
) -> Option<f32> {
    let mut t_min = t_min_in;
    let mut t_max = t_max_in;
    for axis in 0..3 {
        let t0 = (bmin[axis] - origin[axis]) * inv_dir[axis];
        let t1 = (bmax[axis] - origin[axis]) * inv_dir[axis];
        let (lo, hi) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        t_min = t_min.max(lo);
        t_max = t_max.min(hi);
        if t_min > t_max {
            return None;
        }
    }
    Some(t_min)
}

#[inline]
fn moller_trumbore(
    o: [f32; 3],
    d: [f32; 3],
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    t_min: f32,
    t_max: f32,
) -> Option<(f32, f32, f32, bool)> {
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let pvec = cross3(d, e2);
    let det = dot3(e1, pvec);
    if det.abs() < 1.0e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = [o[0] - p0[0], o[1] - p0[1], o[2] - p0[2]];
    let u = dot3(tvec, pvec) * inv_det;
    if !(-1.0e-5..=1.0 + 1.0e-5).contains(&u) {
        return None;
    }
    let qvec = cross3(tvec, e1);
    let v = dot3(d, qvec) * inv_det;
    if v < -1.0e-5 || u + v > 1.0 + 1.0e-5 {
        return None;
    }
    let t = dot3(e2, qvec) * inv_det;
    if t < t_min || t > t_max {
        return None;
    }
    Some((t, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), det > 0.0))
}

#[inline]
fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let u = [q[0], q[1], q[2]];
    let s = q[3];
    let dot_uv = dot3(u, v);
    let dot_uu = dot3(u, u);
    let c = cross3(u, v);
    [
        2.0 * dot_uv * u[0] + (s * s - dot_uu) * v[0] + 2.0 * s * c[0],
        2.0 * dot_uv * u[1] + (s * s - dot_uu) * v[1] + 2.0 * s * c[1],
        2.0 * dot_uv * u[2] + (s * s - dot_uu) * v[2] + 2.0 * s * c[2],
    ]
}

#[inline]
fn quat_rotate_conj(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    quat_rotate([-q[0], -q[1], -q[2], q[3]], v)
}

#[inline]
fn transform_aabb(
    lmin: [f32; 3],
    lmax: [f32; 3],
    q: [f32; 4],
    t: [f32; 3],
    scale: f32,
) -> ([f32; 3], [f32; 3]) {
    let mut bmin = [f32::INFINITY; 3];
    let mut bmax = [f32::NEG_INFINITY; 3];
    for c in 0..8 {
        let lp = [
            if c & 1 != 0 { lmax[0] } else { lmin[0] },
            if c & 2 != 0 { lmax[1] } else { lmin[1] },
            if c & 4 != 0 { lmax[2] } else { lmin[2] },
        ];
        let rp = quat_rotate(q, [lp[0] * scale, lp[1] * scale, lp[2] * scale]);
        for axis in 0..3 {
            let wp = rp[axis] + t[axis];
            bmin[axis] = bmin[axis].min(wp);
            bmax[axis] = bmax[axis].max(wp);
        }
    }
    (
        [
            bmin[0] - AABB_EXPAND_EPS,
            bmin[1] - AABB_EXPAND_EPS,
            bmin[2] - AABB_EXPAND_EPS,
        ],
        [
            bmax[0] + AABB_EXPAND_EPS,
            bmax[1] + AABB_EXPAND_EPS,
            bmax[2] + AABB_EXPAND_EPS,
        ],
    )
}

// ---------------------------------------------------------------------------
// Material, Alpha, Optical Evaluation, Crop & Resampling Helpers
// ---------------------------------------------------------------------------

#[inline]
fn evaluate_material_alpha(mat: &OrganMaterialEmf, uv: [f32; 2], vtx_alpha: f32, seed: u32) -> f32 {
    if let Some(tex) = &mat.texture_rgba8 {
        return (tex.sample_bilinear(uv)[3] * mat.base_color[3] * vtx_alpha).clamp(0.0, 1.0);
    }
    let base_a = (mat.base_color[3] * vtx_alpha).clamp(0.0, 1.0);
    if !mat.procedural_uv_cutout {
        return base_a;
    }
    // Deterministic botanical leaf blade UV serrated vignette when texture digest is present without decoded PNG bytes.
    let cx = (uv[0] - 0.5) * 2.0;
    let cy = (uv[1] - 0.5) * 2.0;
    let serration = 0.06 * ((uv[1] * 24.0 + (seed & 7) as f32).sin());
    let oval = cx * cx + (cy * cy) * 0.72 + serration;
    let mask = if oval <= 0.92 { 1.0 } else { 0.0 };
    base_a * mask
}

#[inline]
fn sample_material_albedo(
    mat: &OrganMaterialEmf,
    uv: [f32; 2],
    vtx_col: [f32; 4],
    seed: u32,
) -> [f32; 4] {
    let tex = if let Some(tex) = &mat.texture_rgba8 {
        tex.sample_bilinear(uv)
    } else if mat.base_color_texture_digest != [0; 32] {
        let wave = 0.92 + 0.08 * ((uv[0] * 17.0 + uv[1] * 23.0 + (seed & 15) as f32).sin());
        [wave, wave, wave, 1.0]
    } else {
        [1.0, 1.0, 1.0, 1.0]
    };
    [
        (mat.base_color[0] * tex[0] * vtx_col[0] + mat.emissive[0]).clamp(0.0, 1.0),
        (mat.base_color[1] * tex[1] * vtx_col[1] + mat.emissive[1]).clamp(0.0, 1.0),
        (mat.base_color[2] * tex[2] * vtx_col[2] + mat.emissive[2]).clamp(0.0, 1.0),
        (mat.base_color[3] * tex[3] * vtx_col[3]).clamp(0.0, 1.0),
    ]
}

#[inline]
fn evaluate_hit_spectrum(
    mat: &OrganMaterialEmf,
    uv: [f32; 2],
    vtx_col: [f32; 4],
    physio: [u16; 4],
    seed: u32,
) -> LeafEmfSurfaceSpectrum {
    let mut spec = if mat.epistemic_class == EmfEpistemicSourceClass::InferredMetamericVisibleOnly {
        let rgba = sample_material_albedo(mat, uv, vtx_col, seed);
        let coeffs = invert_srgb_to_coeffs([rgba[0], rgba[1], rgba[2]], [0.0; 3]);
        LeafEmfSurfaceSpectrum {
            e0_visible_basis: [coeffs[0], coeffs[1], coeffs[2], 0.0],
            e1_bio_optical: [0.0; 4],
            e2_polarimetric_rf: [0.0; 4],
        }
    } else {
        mat.spectrum
    };
    if physio != [0; 4] {
        spec = spec.with_physiological_override_8b(physio);
    }
    spec
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn mul3(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn length3(a: [f32; 3]) -> f32 {
    dot3(a, a).sqrt()
}

#[inline]
fn normalize3(a: [f32; 3]) -> [f32; 3] {
    let l = length3(a);
    if l > 1.0e-12 && l.is_finite() {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn compute_tight_crop_dimensions(
    wmin: [f32; 3],
    wmax: [f32; 3],
    center: [f32; 3],
    radius: f32,
    grid: usize,
    view_res: usize,
) -> (usize, usize) {
    let mut max_u = 0.0f32;
    let mut max_v = 0.0f32;
    let inv_grid_m1 = 1.0 / (grid - 1) as f32;
    for vy in 0..grid {
        for vx in 0..grid {
            let dir = normalize3(hemi_octahedral_decode([
                vx as f32 * inv_grid_m1,
                vy as f32 * inv_grid_m1,
            ]));
            let up_ref = if dir[2] < 0.999_99 {
                [0.0, 0.0, 1.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let right = normalize3(cross3(up_ref, dir));
            let up = cross3(dir, right);
            for c in 0..8 {
                let p = [
                    (if c & 1 != 0 { wmax[0] } else { wmin[0] }) - center[0],
                    (if c & 2 != 0 { wmax[1] } else { wmin[1] }) - center[1],
                    (if c & 4 != 0 { wmax[2] } else { wmin[2] }) - center[2],
                ];
                max_u = max_u.max(dot3(p, right).abs());
                max_v = max_v.max(dot3(p, up).abs());
            }
        }
    }
    // Slight margin (+2 texels equivalent) so edge AA doesn't clip tight bounds.
    let align = if view_res >= 16 { 16 } else { 4 };
    let pad = 2.0 / view_res as f32;
    let frac_u = (max_u / radius + pad).clamp(0.25, 1.0);
    let frac_v = (max_v / radius + pad).clamp(0.25, 1.0);
    let raw_w = (frac_u * view_res as f32).ceil() as usize;
    let raw_h = (frac_v * view_res as f32).ceil() as usize;
    let cw = ((raw_w + align - 1) & !(align - 1)).clamp(align, view_res);
    let ch = ((raw_h + align - 1) & !(align - 1)).clamp(align, view_res);
    (cw, ch)
}

#[inline]
fn view_frame_from_oct_uv(
    uv: [f32; 2],
    radius: f32,
    crop_w: usize,
    crop_h: usize,
    view_res: usize,
) -> TracedViewFrame {
    let dir = normalize3(hemi_octahedral_decode(uv));
    frame_from_dir(dir, radius, crop_w, crop_h, view_res)
}

#[inline]
fn frame_from_dir(
    dir: [f32; 3],
    radius: f32,
    crop_w: usize,
    crop_h: usize,
    view_res: usize,
) -> TracedViewFrame {
    let up_ref = if dir[2] < 0.999_99 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let right = normalize3(cross3(up_ref, dir));
    let up = cross3(dir, right);
    let span_x = 2.0 * radius * (crop_w as f32 / view_res as f32);
    let span_y = 2.0 * radius * (crop_h as f32 / view_res as f32);
    TracedViewFrame {
        dir,
        right,
        up,
        span_x,
        span_y,
    }
}

fn build_visibility_cones(
    sun: [f32; 3],
    view_dir: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
) -> [[f32; 3]; 4] {
    [
        normalize3([0.0, 0.25, 0.9682]),
        sun,
        normalize3([
            view_dir[0] * 0.72 + right[0] * 0.69,
            view_dir[1] * 0.72 + right[1] * 0.69,
            view_dir[2] * 0.72 + right[2] * 0.69,
        ]),
        normalize3([
            view_dir[0] * 0.72 - up[0] * 0.69,
            view_dir[1] * 0.72 - up[1] * 0.69,
            view_dir[2] * 0.72 - up[2] * 0.69,
        ]),
    ]
}

fn aa_pattern(aa: usize) -> Vec<[f32; 2]> {
    if aa <= 1 {
        return vec![[0.5, 0.5]];
    }
    if aa == 4 {
        return vec![[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]];
    }
    let side = (aa as f32).sqrt().ceil() as usize;
    let mut pts = Vec::with_capacity(aa);
    for sy in 0..side {
        for sx in 0..side {
            if pts.len() >= aa {
                break;
            }
            pts.push([
                (sx as f32 + 0.5) / side as f32,
                (sy as f32 + 0.5) / side as f32,
            ]);
        }
    }
    pts
}

fn dilate_depth_margin(depth: &mut [f32], cov: &[f32], w: usize, h: usize, iters: usize) {
    let mut valid: Vec<bool> = cov.iter().map(|&c| c > 0.0).collect();
    for _ in 0..iters {
        let prev = depth.to_vec();
        let prev_v = valid.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if prev_v[idx] {
                    continue;
                }
                let mut sum = 0.0f32;
                let mut cnt = 0usize;
                for dy in -1isize..=1 {
                    let ny = y as isize + dy;
                    if ny < 0 || ny >= h as isize {
                        continue;
                    }
                    for dx in -1isize..=1 {
                        let nx = x as isize + dx;
                        if nx < 0 || nx >= w as isize {
                            continue;
                        }
                        let ni = (ny as usize) * w + (nx as usize);
                        if prev_v[ni] {
                            sum += prev[ni];
                            cnt += 1;
                        }
                    }
                }
                if cnt > 0 {
                    depth[idx] = sum / cnt as f32;
                    valid[idx] = true;
                }
            }
        }
    }
}

fn dilate_vec2_margin(vals: &mut [[f32; 2]], cov: &[f32], w: usize, h: usize, iters: usize) {
    let mut valid: Vec<bool> = cov.iter().map(|&c| c > 0.0).collect();
    for _ in 0..iters {
        let prev = vals.to_vec();
        let prev_v = valid.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if prev_v[idx] {
                    continue;
                }
                let mut sum = [0.0f32; 2];
                let mut cnt = 0usize;
                for dy in -1isize..=1 {
                    let ny = y as isize + dy;
                    if ny < 0 || ny >= h as isize {
                        continue;
                    }
                    for dx in -1isize..=1 {
                        let nx = x as isize + dx;
                        if nx < 0 || nx >= w as isize {
                            continue;
                        }
                        let ni = (ny as usize) * w + (nx as usize);
                        if prev_v[ni] {
                            sum[0] += prev[ni][0];
                            sum[1] += prev[ni][1];
                            cnt += 1;
                        }
                    }
                }
                if cnt > 0 {
                    vals[idx] = [sum[0] / cnt as f32, sum[1] / cnt as f32];
                    valid[idx] = true;
                }
            }
        }
    }
}

fn dilate_vec4_margin(vals: &mut [[f32; 4]], cov: &[f32], w: usize, h: usize, iters: usize) {
    let mut valid: Vec<bool> = cov.iter().map(|&c| c > 0.0).collect();
    for _ in 0..iters {
        let prev = vals.to_vec();
        let prev_v = valid.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if prev_v[idx] {
                    continue;
                }
                let mut sum = [0.0f32; 4];
                let mut cnt = 0usize;
                for dy in -1isize..=1 {
                    let ny = y as isize + dy;
                    if ny < 0 || ny >= h as isize {
                        continue;
                    }
                    for dx in -1isize..=1 {
                        let nx = x as isize + dx;
                        if nx < 0 || nx >= w as isize {
                            continue;
                        }
                        let ni = (ny as usize) * w + (nx as usize);
                        if prev_v[ni] {
                            for k in 0..4 {
                                sum[k] += prev[ni][k];
                            }
                            cnt += 1;
                        }
                    }
                }
                if cnt > 0 {
                    vals[idx] = sum.map(|v| v / cnt as f32);
                    valid[idx] = true;
                }
            }
        }
    }
}

fn dilate_e0_margin(vals: &mut [[f32; 4]], cov: &[f32], w: usize, h: usize, iters: usize) {
    let mut valid: Vec<bool> = cov.iter().map(|&c| c > 0.0).collect();
    for _ in 0..iters {
        let prev = vals.to_vec();
        let prev_v = valid.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if prev_v[idx] {
                    continue;
                }
                let mut sum = [0.0f32; 3];
                let mut cnt = 0usize;
                for dy in -1isize..=1 {
                    let ny = y as isize + dy;
                    if ny < 0 || ny >= h as isize {
                        continue;
                    }
                    for dx in -1isize..=1 {
                        let nx = x as isize + dx;
                        if nx < 0 || nx >= w as isize {
                            continue;
                        }
                        let ni = (ny as usize) * w + (nx as usize);
                        if prev_v[ni] {
                            for k in 0..3 {
                                sum[k] += prev[ni][k];
                            }
                            cnt += 1;
                        }
                    }
                }
                if cnt > 0 {
                    vals[idx] = [
                        sum[0] / cnt as f32,
                        sum[1] / cnt as f32,
                        sum[2] / cnt as f32,
                        0.0,
                    ];
                    valid[idx] = true;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Block-Compressed Plane Encoding & Companion EMF v4 Packing
// ---------------------------------------------------------------------------

#[inline]
fn unorm8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[inline]
fn unorm11(value: f32) -> u16 {
    (value.clamp(0.0, 1.0) * 2047.0).round() as u16
}

fn encode_rg_plane(
    r: &[f32],
    g: &[f32],
    w: usize,
    h: usize,
    mobile: bool,
) -> Result<(ImpostorBlockCodec, Vec<u8>, Vec<u8>, Vec<[u16; 2]>, f64), String> {
    let out_len = compressed_16b_byte_len(w as u32, h as u32).ok_or("Plane dimension overflow")?;
    let mut blocks = vec![0u8; out_len];
    let mut rg8 = Vec::with_capacity(r.len() * 2);
    let mut rg11 = Vec::with_capacity(r.len());
    for (&rv, &gv) in r.iter().zip(g) {
        rg8.push(unorm8(rv));
        rg8.push(unorm8(gv));
        rg11.push([unorm11(rv), unorm11(gv)]);
    }
    if mobile {
        encode_eac_rg11_image_into(&rg11, w as u32, h as u32, &mut blocks)
            .map_err(|e| format!("EAC RG11 encode: {e}"))?;
        let mut decoded = vec![[0u16; 2]; rg11.len()];
        decode_eac_rg11_image_into(&blocks, w as u32, h as u32, &mut decoded)
            .map_err(|e| format!("EAC RG11 decode: {e:?}"))?;
        let psnr = psnr_u11_pairs(&rg11, &decoded);
        Ok((ImpostorBlockCodec::EacRg11Unorm, blocks, rg8, rg11, psnr))
    } else {
        encode_bc5_image_into(&rg8, w as u32, h as u32, &mut blocks)
            .map_err(|e| format!("BC5 encode: {e}"))?;
        let mut decoded = vec![0u8; rg8.len()];
        decode_bc5_image_into(&blocks, w as u32, h as u32, &mut decoded)
            .map_err(|e| format!("BC5 decode: {e:?}"))?;
        let psnr = psnr_u8_channels(&rg8, &decoded, 2, 2);
        Ok((ImpostorBlockCodec::Bc5RgUnorm, blocks, rg8, rg11, psnr))
    }
}

fn encode_rg_pairs_plane(
    pairs: &[[f32; 2]],
    w: usize,
    h: usize,
    mobile: bool,
) -> Result<(ImpostorBlockCodec, Vec<u8>, Vec<u8>, Vec<[u16; 2]>, f64), String> {
    let r: Vec<f32> = pairs.iter().map(|p| p[0]).collect();
    let g: Vec<f32> = pairs.iter().map(|p| p[1]).collect();
    encode_rg_plane(&r, &g, w, h, mobile)
}

#[inline]
fn encode_g2_texel(px: [f32; 4]) -> [u8; 4] {
    [unorm8(px[0]), unorm8(px[1]), unorm8(px[2]), unorm8(px[3])]
}

#[inline]
fn encode_e0_texel(px: [f32; 4]) -> [u8; 4] {
    [
        unorm8((px[0] + 24.0) / 48.0),
        unorm8((px[1] + 24.0) / 48.0),
        unorm8((px[2] + 8.0) / 16.0),
        unorm8(px[3]),
    ]
}

#[inline]
fn encode_e1_texel(px: [f32; 4]) -> [u8; 4] {
    [
        unorm8(px[0]),
        unorm8(px[1]),
        unorm8(px[2]),
        unorm8((px[3] + 10.0) / 32.0),
    ]
}

fn encode_rgba_plane<F>(
    texels: &[[f32; 4]],
    w: usize,
    h: usize,
    mobile: bool,
    map_fn: F,
) -> Result<(ImpostorBlockCodec, Vec<u8>), String>
where
    F: Fn([f32; 4]) -> [u8; 4],
{
    let out_len = compressed_16b_byte_len(w as u32, h as u32).ok_or("Plane dimension overflow")?;
    let mut blocks = vec![0u8; out_len];
    let mut rgba8 = Vec::with_capacity(texels.len() * 4);
    for &t in texels {
        rgba8.extend_from_slice(&map_fn(t));
    }
    if mobile {
        encode_etc2_rgba8_image_into(&rgba8, w as u32, h as u32, &mut blocks)
            .map_err(|e| format!("ETC2 RGBA8 encode: {e}"))?;
        Ok((ImpostorBlockCodec::Etc2Rgba8Unorm, blocks))
    } else {
        encode_bc3_image_into(&rgba8, w as u32, h as u32, &mut blocks)
            .map_err(|e| format!("BC3 encode: {e}"))?;
        Ok((ImpostorBlockCodec::Bc3RgbaUnorm, blocks))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn pack_plane_payload(raw: &[u8], zstd_split: bool) -> Result<(Vec<u8>, u16), String> {
    if !zstd_split {
        return Ok((raw.to_vec(), IMPOSTOR_PLANE_FLAG_NONE));
    }
    let comp = compress_split_blocks_zstd(raw, 16, 6)
        .map_err(|e| format!("IMPO plane-split Zstd compression: {e}"))?;
    Ok((comp, IMPOSTOR_PLANE_FLAG_SPLIT_16B | IMPOSTOR_PLANE_FLAG_ZSTD))
}

#[cfg(target_arch = "wasm32")]
fn pack_plane_payload(raw: &[u8], _zstd_split: bool) -> Result<(Vec<u8>, u16), String> {
    Ok((raw.to_vec(), IMPOSTOR_PLANE_FLAG_NONE))
}

fn unpack_plane_payload(
    plane: &qualia_core_db::render::portal_load_10d::LoadedImpostorPlaneV2,
) -> Result<Vec<u8>, String> {
    let flags = plane.descriptor.plane_split_flags;
    if flags == IMPOSTOR_PLANE_FLAG_NONE {
        return Ok(plane.bytes.clone());
    }
    if flags == IMPOSTOR_PLANE_FLAG_SPLIT_16B {
        let mut out = vec![0u8; plane.bytes.len()];
        unsplit_block_planes_8b_16b(&plane.bytes, 16, &mut out).map_err(|e| e.to_string())?;
        return Ok(out);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if flags == (IMPOSTOR_PLANE_FLAG_SPLIT_16B | IMPOSTOR_PLANE_FLAG_ZSTD) {
        return decompress_split_blocks_zstd(
            &plane.bytes,
            16,
            plane.descriptor.uncompressed_len_u32 as usize,
        )
        .map_err(|e| e.to_string());
    }
    Err(format!("Unsupported IMPO plane_split_flags {flags:#06x}"))
}

fn decode_g0_to_float(
    blocks: &[u8],
    codec: ImpostorBlockCodec,
    w: u32,
    h: u32,
) -> Result<(Vec<f32>, Vec<f32>), String> {
    let count = (w * h) as usize;
    let mut depth = vec![1.0f32; count];
    let mut cov = vec![0.0f32; count];
    match codec {
        ImpostorBlockCodec::Bc5RgUnorm => {
            let mut rg8 = vec![0u8; count * 2];
            decode_bc5_image_into(blocks, w, h, &mut rg8).map_err(|e| format!("{e:?}"))?;
            for i in 0..count {
                depth[i] = rg8[i * 2] as f32 / 255.0;
                cov[i] = rg8[i * 2 + 1] as f32 / 255.0;
            }
        }
        ImpostorBlockCodec::EacRg11Unorm => {
            let mut rg11 = vec![[0u16; 2]; count];
            decode_eac_rg11_image_into(blocks, w, h, &mut rg11).map_err(|e| format!("{e:?}"))?;
            for i in 0..count {
                depth[i] = rg11[i][0] as f32 / 2047.0;
                cov[i] = rg11[i][1] as f32 / 2047.0;
            }
        }
        ImpostorBlockCodec::Bc3RgbaUnorm | ImpostorBlockCodec::Etc2Rgba8Unorm => {
            let fmt = if codec == ImpostorBlockCodec::Bc3RgbaUnorm {
                CompressedBlockFormat::Bc3Rgba
            } else {
                CompressedBlockFormat::Etc2Rgba
            };
            let mut rgba = vec![0u8; count * 4];
            decode_compressed_image_to_rgba8(blocks, w, h, fmt, &mut rgba)
                .map_err(|e| format!("{e:?}"))?;
            for i in 0..count {
                depth[i] = rgba[i * 4] as f32 / 255.0;
                cov[i] = rgba[i * 4 + 1] as f32 / 255.0;
            }
        }
        other => return Err(format!("Unsupported G0 block codec {other:?}")),
    }
    Ok((depth, cov))
}

#[allow(clippy::too_many_arguments)]
fn sample_parallax_impostor_g0(
    atlas_depth: &[f32],
    atlas_cov: &[f32],
    atlas_w: usize,
    grid: usize,
    crop_w: usize,
    crop_h: usize,
    center: [f32; 3],
    radius: f32,
    ray_origin: [f32; 3],
    ray_dir: [f32; 3],
    view_indices: &[u16; 3],
    weights: &[f32; 3],
    frames: &[TracedViewFrame; 3],
) -> (f32, f32) {
    let mut depth_acc = 0.0f32;
    let mut cov_acc = 0.0f32;
    let mut hit_w = 0.0f32;
    let steps = 24usize;
    let max_dist = 2.0 * radius;
    let step_len = max_dist / steps as f32;
    let thickness = (2.0 / crop_w.min(crop_h) as f32).max(0.065);

    for k in 0..3 {
        let wk = weights[k];
        if wk <= 1.0e-4 {
            continue;
        }
        let tidx = usize::from(view_indices[k]);
        let tx = tidx % grid;
        let ty = tidx / grid;
        let ox = tx * crop_w;
        let oy = ty * crop_h;
        let frame = frames[k];

        let mut best_s: Option<f32> = None;
        let mut best_cov = 0.0f32;
        for step in 0..=steps {
            let s = step as f32 * step_len;
            let world_pt = [
                ray_origin[0] + ray_dir[0] * s - center[0],
                ray_origin[1] + ray_dir[1] * s - center[1],
                ray_origin[2] + ray_dir[2] * s - center[2],
            ];
            let u = dot3(world_pt, frame.right) / frame.span_x + 0.5;
            let v = 0.5 - dot3(world_pt, frame.up) / frame.span_y;
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                continue;
            }
            let (d_stored, c_stored) =
                bilinear_tile(atlas_depth, atlas_cov, atlas_w, ox, oy, crop_w, crop_h, u, v);
            let d_ray = 0.5 - dot3(world_pt, frame.dir) / max_dist;
            if c_stored >= 0.30 && d_ray + thickness >= d_stored && d_ray - thickness <= d_stored + 0.15 {
                let target_world_pt = [
                    world_pt[0] + frame.dir[0] * ((d_ray - d_stored) * max_dist),
                    world_pt[1] + frame.dir[1] * ((d_ray - d_stored) * max_dist),
                    world_pt[2] + frame.dir[2] * ((d_ray - d_stored) * max_dist),
                ];
                let refined_s = dot3(
                    [
                        target_world_pt[0] + center[0] - ray_origin[0],
                        target_world_pt[1] + center[1] - ray_origin[1],
                        target_world_pt[2] + center[2] - ray_origin[2],
                    ],
                    ray_dir,
                )
                .clamp(0.0, max_dist);
                best_s = Some(refined_s / max_dist);
                best_cov = c_stored;
                break;
            }
        }
        if let Some(d_hit) = best_s {
            depth_acc += wk * d_hit;
            cov_acc += wk * best_cov;
            hit_w += wk;
        }
    }

    if hit_w > 0.0 {
        (depth_acc / hit_w, cov_acc.clamp(0.0, 1.0))
    } else {
        (1.0, 0.0)
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn bilinear_tile(
    depth: &[f32],
    cov: &[f32],
    atlas_w: usize,
    ox: usize,
    oy: usize,
    crop_w: usize,
    crop_h: usize,
    u: f32,
    v: f32,
) -> (f32, f32) {
    let fx = (u.clamp(0.0, 1.0) * (crop_w - 1) as f32).clamp(0.0, (crop_w - 1) as f32);
    let fy = (v.clamp(0.0, 1.0) * (crop_h - 1) as f32).clamp(0.0, (crop_h - 1) as f32);
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(crop_w - 1);
    let y1 = (y0 + 1).min(crop_h - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let i00 = (oy + y0) * atlas_w + (ox + x0);
    let i10 = (oy + y0) * atlas_w + (ox + x1);
    let i01 = (oy + y1) * atlas_w + (ox + x0);
    let i11 = (oy + y1) * atlas_w + (ox + x1);

    let c0 = cov[i00] + (cov[i10] - cov[i00]) * tx;
    let c1 = cov[i01] + (cov[i11] - cov[i01]) * tx;
    let c = c0 + (c1 - c0) * ty;

    let d0 = depth[i00] + (depth[i10] - depth[i00]) * tx;
    let d1 = depth[i01] + (depth[i11] - depth[i01]) * tx;
    let d = d0 + (d1 - d0) * ty;
    (d, c)
}

fn build_companion_emf_v4(
    crown_center_m: [f32; 3],
    epistemic: EmfEpistemicSourceClass,
    mean_bins_6: &[f64; 6],
    crown_temp_k: f64,
) -> Result<Vec<u8>, String> {
    const BIOPHYS_LAMBDAS: [f64; 6] = [350.0e-9, 440.0e-9, 550.0e-9, 680.0e-9, 850.0e-9, 1600.0e-9];
    const VIS_ONLY_LAMBDAS: [f64; 3] = [440.0e-9, 550.0e-9, 680.0e-9];

    let is_biophys = epistemic != EmfEpistemicSourceClass::InferredMetamericVisibleOnly;
    let coords: &[f64] = if is_biophys {
        &BIOPHYS_LAMBDAS
    } else {
        &VIS_ONLY_LAMBDAS
    };
    let vals: &[f64] = if is_biophys {
        mean_bins_6
    } else {
        &mean_bins_6[1..4]
    };
    let bins = coords.len() as u32;
    let stride = 64 + ((usize::try_from(bins).unwrap() * 8 + 63) & !63);
    let mut payload = vec![0u8; stride];
    for (i, &c) in crown_center_m.iter().enumerate() {
        payload[i * 8..(i + 1) * 8].copy_from_slice(&f64::from(c).to_le_bytes());
    }
    // tick = 0 ([24..32]), material_entry = 0 ([32..36]), axis_metadata_id = 6 ([36..40])
    payload[36..40].copy_from_slice(&6u32.to_le_bytes());
    if is_biophys {
        let tk = if crown_temp_k.is_finite() {
            crown_temp_k.clamp(1.0, 1000.0)
        } else {
            293.15
        };
        payload[40..48].copy_from_slice(&tk.to_le_bytes());
        payload[48..52].copy_from_slice(&1u32.to_le_bytes());
    }
    for (i, &v) in vals.iter().enumerate() {
        let off = 64 + i * 8;
        let clamped = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        payload[off..off + 8].copy_from_slice(&clamped.to_le_bytes());
    }

    let spec = ExtendedModeSpec::Spectrum {
        axis: SpectralAxisSpec {
            axis: "vacuum_wavelength_m",
            sample_semantics: "point_density",
            physical_quantity: "dimensionless_reflectance",
            unit: "1",
            coordinates: coords,
            sigma_interpretation: "none",
            sigma_bounds: None,
        },
        bins,
        response_cal: None,
    };
    let prov = FieldProvenance {
        role: 1,
        algorithm: Some("hypermedia.impostor.two_level_bvh_emf_v2"),
        algorithm_version: Some("2.0.0"),
        lineage: Some(if is_biophys {
            "constitutive_biophysical_leaf_model"
        } else {
            "inferred_metameric_visible_only"
        }),
    };
    let clock = FieldClock {
        scale: 0,
        epoch_seconds: 1_700_000_000,
        epoch_nanoseconds: 0,
        ticks_per_second_num: 1000,
        ticks_per_second_den: 1,
    };
    let frame = FieldFrame {
        origin_m: crown_center_m.map(f64::from),
        rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
        grid: None,
    };
    let mut meta_buf = vec![0u8; 4096];
    let mut staging = vec![0u8; 8192];
    let mut output = vec![0u8; 8192];
    let mut md = [NodeState::default(); 32];
    let mut ed = [NodeState::default(); 8];
    let mut scratch = EmfSemanticsScratch {
        metadata: &mut md,
        entries: &mut ed,
    };
    let encoded = write_extended_envelope(
        clock,
        frame,
        prov,
        0x0103,
        None,
        0,
        0,
        None,
        1,
        &payload,
        &spec,
        &mut meta_buf,
        &mut staging,
        &mut output,
        &mut scratch,
        FieldWriteLimits::default(),
    )
    .map_err(|e| format!("Companion EMF write failed: {e:?}"))?;
    Ok(encoded.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ToolLimits;
    use qualia_core_db::container_10d::{
        attach_material_section, attach_texture_coordinate_section, compute_whole_file_crc32c,
        parse_section_table, Container10dHeader, SectionType, SubmeshRange,
    };
    use qualia_core_db::q42::emf_profiles::{Limits as EmfLimits, ProfileReader};
    use qualia_core_db::q42::field_envelope::{Family, Limits as StoreLimits, StructuralView};
    use qualia_core_db::render::compile_10d::{
        compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2,
    };
    use std::sync::atomic::AtomicBool;

    fn leaf_card_archetype_mesh(tris_per_leaf: usize) -> Mesh {
        // Build an 8+ triangle compound serrated leaf spray archetype for BLAS tests.
        let mut positions = Vec::new();
        let mut triangles = Vec::new();
        let segs = (tris_per_leaf / 2).max(4);
        for s in 0..=segs {
            let t = s as f32 / segs as f32;
            let width = 0.22 * (1.0 - (2.0 * t - 1.0).abs() * 0.65);
            let curve_z = 0.06 * (t * core::f32::consts::PI).sin();
            positions.push([-width, t * 0.46, curve_z]);
            positions.push([width, t * 0.46, curve_z]);
        }
        for s in 0..segs {
            let b = (s * 2) as u32;
            triangles.push([b, b + 1, b + 3]);
            triangles.push([b, b + 3, b + 2]);
        }
        Mesh {
            positions,
            triangles,
            min: [-0.22, 0.0, 0.0],
            max: [0.22, 0.46, 0.06],
        }
    }

    fn phyllotactic_instances(count: usize, num_archetypes: usize) -> Vec<OrganInstance> {
        let mut instances = Vec::with_capacity(count);
        let golden = 2.399_963_2f32;
        for i in 0..count {
            let f = (i as f32 + 0.5) / count as f32;
            let theta = i as f32 * golden;
            let phi = (1.0 - 2.0 * f).clamp(-1.0, 1.0).acos();
            let r = 1.05 * f.cbrt();
            let x = r * phi.sin() * theta.cos();
            let y = 1.2 + 0.90 * r * phi.cos();
            let z = r * phi.sin() * theta.sin();

            let yaw = theta * 0.5;
            let pitch = 0.35 * phi;
            let cy = yaw.cos();
            let sy = yaw.sin();
            let cp = pitch.cos();
            let sp = pitch.sin();
            let qx = sp * cy;
            let qy = cp * sy;
            let qz = -sp * sy;
            let qw = cp * cy;
            let qn = (qx * qx + qy * qy + qz * qz + qw * qw).sqrt();

            instances.push(OrganInstance {
                rotation_xyzw: [qx / qn, qy / qn, qz / qn, qw / qn],
                translation: [x, y, z],
                scale: 0.75 + 0.5 * ((i % 7) as f32 / 6.0),
                archetype_idx: (i % num_archetypes) as u16,
                material_override: u16::MAX,
                physio_override_8b: [0; 4],
                seed: i as u32 + 1,
            });
        }
        instances
    }

    #[test]
    fn two_level_bvh_supports_250k_instances_2m_tris_under_50_mib_and_bakes_500k_crown() {
        // 1. Memory proof: 250,000 instances x 8 tris/leaf = 2,000,000 effective triangles < 50 MiB.
        let leaf_mesh_8 = leaf_card_archetype_mesh(8);
        let leaf_blas_8 = OrganArchetypeBlas::build(
            &leaf_mesh_8,
            Vec::new(),
            Vec::new(),
            vec![0; leaf_mesh_8.triangles.len()],
        )
        .unwrap();
        let params = LeafOpticalBiophysicsParams::from_economics_and_turgor(
            &LeafEconomicsProfile::eucalyptus_sclerophyll(),
            1.25,
        );
        let mat_leaf = OrganMaterialEmf::from_biophysics(&params, 0.35, OpacityMode::Opaque, 0.5, true);
        let instances_250k = phyllotactic_instances(250_000, 1);
        let bvh_250k = TwoLevelOrganBvh::build(vec![leaf_blas_8], vec![mat_leaf.clone()], instances_250k).unwrap();
        assert_eq!(bvh_250k.effective_triangle_count(), 2_000_000);
        let ram = bvh_250k.estimated_memory_bytes();
        assert!(
            ram < 50 * 1024 * 1024,
            "250k-instance 2M-triangle TLAS+BLAS RAM {ram} bytes exceeded 50 MiB budget"
        );
        drop(bvh_250k);

        // 2. Full 12x12 bake over > 500,000 effective triangles (5,000 instances x 104 tris = 520,000 tris).
        let foliage_spray = leaf_card_archetype_mesh(104);
        assert!(foliage_spray.triangles.len() >= 104);
        let spray_blas = OrganArchetypeBlas::build(
            &foliage_spray,
            Vec::new(),
            Vec::new(),
            vec![0; foliage_spray.triangles.len()],
        )
        .unwrap();
        let crown_5k = TwoLevelOrganBvh::build(
            vec![spray_blas],
            vec![mat_leaf],
            phyllotactic_instances(5_000, 1),
        )
        .unwrap();
        assert!(crown_5k.effective_triangle_count() >= 520_000);
        assert!(crown_5k.estimated_memory_bytes() < 50 * 1024 * 1024);

        let base_carrier = upgrade_legacy_10d_to_holographic_v2(
            &compile_mesh_to_10d(&leaf_mesh_8).unwrap(),
            "https://intenteco.org/taxa/Corymbia_aparrerinja",
            1,
            [0.0, 3.0, 2.0, 0.0, 1.6, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .unwrap();

        for mobile_codecs in [false, true] {
            let baked = bake_two_level_emf_impostor_v2(
                &crown_5k,
                EmfImpostorBakeConfig {
                    grid_dim: 12,
                    view_resolution: 32,
                    aa_samples: 2,
                    mobile_codecs,
                    zstd_plane_split: cfg!(not(target_arch = "wasm32")),
                    ..EmfImpostorBakeConfig::default()
                },
            )
            .unwrap();

            assert_eq!(baked.header.grid_dim, 12);
            assert_eq!(baked.header.plane_count, 6);
            assert_eq!(
                baked.header.epistemic_class,
                EmfEpistemicSourceClass::ConstitutiveBiophysicalModel as u8
            );
            assert!(baked.covered_texel_count > 100);
            assert_eq!(*blake3::hash(&baked.emf_companion_bytes).as_bytes(), baked.emf_companion_blake3);

            // Inject into .10d, verify HOLO 0x0306 presence, 64B plane alignment, CRC-32C, and holdout IoU/PSNR.
            let sealed_10d = inject_or_replace_impostor_section_10d(&base_carrier, &baked.impo_section_bytes).unwrap();
            let header = Container10dHeader::parse(&sealed_10d).unwrap();
            assert_eq!(header.header_crc32c, compute_whole_file_crc32c(&sealed_10d));
            let descs = parse_section_table(&sealed_10d, &header).unwrap();
            let impo_desc = descs
                .iter()
                .find(|d| d.typ() == Some(SectionType::ImpostorAtlas))
                .expect("IMPO section present");
            assert_eq!(impo_desc.byte_offset % 64, 0);

            let report = evaluate_holdout_silhouette_and_psnr(
                &sealed_10d,
                &crown_5k,
                &[[0.35, 0.25, 0.90], [-0.45, 0.30, 0.84], [0.20, -0.55, 0.81]],
                2,
            )
            .unwrap();
            assert!(report.holo_0x0306_present, "HOLO 0x0306 must stay intact");
            assert!(report.all_planes_64b_aligned, "All IMPO v2 planes must be 64B aligned");
            assert_eq!(report.plane_count, 6);
            assert!(
                report.mean_silhouette_iou >= 0.45,
                "Holdout silhouette IoU too low: {:.3} (mobile={mobile_codecs})",
                report.mean_silhouette_iou
            );
            assert!(
                report.holdout_depth_psnr_db >= 14.0,
                "Holdout depth PSNR too low: {:.2} dB (mobile={mobile_codecs})",
                report.holdout_depth_psnr_db
            );
            assert!(
                baked.g0_psnr_db >= 32.0,
                "Encoded G0 codec PSNR too low: {:.2} dB (mobile={mobile_codecs})",
                baked.g0_psnr_db
            );
        }
    }

    #[test]
    fn lifts_legacy_material_limits_and_distinguishes_epistemic_srgb_uplift() {
        // Test Mask opacity, Stylized shading, non-zero emissive, wind_animated, and texture digest in legacy `bake()`.
        let mesh = Mesh {
            positions: vec![
                [-0.5, -0.5, 0.1],
                [0.5, -0.5, 0.1],
                [0.5, 0.5, 0.1],
                [-0.5, 0.5, 0.1],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            min: [-0.5, -0.5, 0.1],
            max: [0.5, 0.5, 0.1],
        };
        let mut mat = MaterialRecord::legacy_default();
        mat.shading_model = ShadingModel::Stylized;
        mat.opacity_mode = OpacityMode::Mask;
        mat.alpha_cutoff = 0.45;
        mat.emissive = [0.05, 0.1, 0.02];
        mat.wind_animated = true;
        mat.double_sided = true;
        mat.base_color = [0.2, 0.7, 0.3, 1.0];
        mat.base_color_texture = [0x42; 32];

        let cancel = AtomicBool::new(false);
        let limits = ToolLimits::default();
        let mut host = AssetHost {
            workspace: Default::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let bindings = [
            Binding {
                material_slot: 0,
                semantic_key: 1,
            },
            Binding {
                material_slot: 0,
                semantic_key: 1,
            },
        ];
        let v1_bytes = bake(&mut host, &mesh, &[mat], &bindings, 4, 16).unwrap();
        let (v1_hdr, _) = decode_impostor_section(&v1_bytes).unwrap();
        assert_eq!(v1_hdr.grid_dimension, 4);

        // sRGB-only mesh MUST record EmfEpistemicSourceClass::InferredMetamericVisibleOnly (2) and VIS_ONLY mask (2),
        // and omit non-visible spectral bins in the companion Q42EMF64 envelope.
        let legacy_10d = compile_mesh_to_10d(&mesh).unwrap();
        let with_mat = attach_material_section(
            &legacy_10d,
            &[mat],
            &[SubmeshRange {
                first_index: 0,
                index_count: 6,
                material_id: mat.id,
                semantic_id: 1,
            }],
            6,
        )
        .unwrap();
        let with_uv = attach_texture_coordinate_section(
            &with_mat,
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        )
        .unwrap();
        let upgraded = upgrade_legacy_10d_to_holographic_v2(
            &with_uv,
            "https://intenteco.org/taxa/Eucalyptus_test_leaf",
            1,
            [0.0; 10],
        )
        .unwrap();
        let src_handle = host.admit_encoded("10d", upgraded).unwrap();
        let res = host
            .bake_raytraced_emf_impostor_10d(&Args::from([
                ("source_10d".into(), src_handle),
                ("impostor_grid".into(), Value::U64(4)),
                ("impostor_view_resolution".into(), Value::U64(16)),
                ("aa_samples".into(), Value::U64(4)),
            ]))
            .unwrap();
        let rec = record(&res).unwrap();
        assert_eq!(
            rec.get("epistemic_class"),
            Some(&Value::U64(u64::from(
                EmfEpistemicSourceClass::InferredMetamericVisibleOnly as u8
            )))
        );
        assert_eq!(
            rec.get("band_validity_mask"),
            Some(&Value::U64(u64::from(EmfBandValidityMask::VIS_ONLY.bits() as u8)))
        );

        let emf_bytes = encoded_resource(&host, rec.get("emf_companion").unwrap()).unwrap().bytes.clone();
        let sv = StructuralView::open(&emf_bytes, Family::EmfV4Candidate, StoreLimits::default()).unwrap();
        let mut md = [NodeState::default(); 32];
        let mut ed = [NodeState::default(); 8];
        let mut scratch = EmfSemanticsScratch {
            metadata: &mut md,
            entries: &mut ed,
        };
        let mut reader = ProfileReader::open(&sv, &mut scratch, EmfLimits::default(), 65_536).unwrap();
        let chunk = reader.chunk(1).unwrap();
        assert_eq!(chunk.spectrum(0).unwrap().unwrap().values().count(), 3);

        // Verify holdout silhouette & PSNR tool runs cleanly on sealed output
        let verify = host
            .verify_impostor_silhouette_psnr(&Args::from([
                ("impostor_10d".into(), rec.get("asset").unwrap().clone()),
                ("aa_samples".into(), Value::U64(2)),
            ]))
            .unwrap();
        let vrec = record(&verify).unwrap();
        assert_eq!(vrec.get("all_planes_64b_aligned"), Some(&Value::Bool(true)));
        assert_eq!(vrec.get("holo_0x0306_present"), Some(&Value::Bool(true)));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn wgsl_rayquery_impostor_baker_validates_with_prism() {
        validate_impostor_rayquery_wgsl().expect("IMPOSTOR_ORTHO_RAYQUERY_WGSL must pass Prism RAY_QUERY validation");
    }
}
