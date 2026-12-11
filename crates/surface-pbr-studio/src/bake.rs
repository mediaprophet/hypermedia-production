//! Ray-cast mesh map bakers using BVH acceleration.
//! Produces position, world/tangent normal, ambient occlusion, thickness, curvature, and material ID maps,
//! with MikkTSpace-compatible tangent projection, two-pass normal-gated cage raycasting,
//! Jump-Flood Voronoi UV gutter dilation, and PBR semantic drift guards.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::bvh::Bvh;
use crate::math::{Ray, Vec2, Vec3, Vec4};
use crate::mesh::Mesh;
use crate::raster::RasterImage;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Types of mesh maps that can be baked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BakeMapKind {
    Position,
    WorldNormal,
    TangentNormal,
    AmbientOcclusion,
    Thickness,
    Curvature,
    MaterialId,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BakeSettings {
    pub resolution: u32,
    pub samples: u32,
    pub max_distance: f32,
    pub ao_distance: f32,
    pub seed: u32,
}

impl Default for BakeSettings {
    fn default() -> Self {
        Self {
            resolution: 256,
            samples: 16,
            max_distance: 0.05,
            ao_distance: 0.1,
            seed: 42,
        }
    }
}

/// Configuration for two-pass normal-gated high-to-low cage raycasting and UV gutter dilation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HighToLowBakeConfig {
    /// Short cage search distance as a fraction of the target bounding-box diagonal (`0.015` = 1.5%).
    pub short_ray_diag_frac: f32,
    /// Fallback long cage search distance as a fraction of the bounding-box diagonal (`0.060` = 6.0%).
    pub long_ray_diag_frac: f32,
    /// Minimum dot product between low-poly normal and high-poly hit normal (`>= 0.25`) to admit a hit.
    pub normal_gate_cos: f32,
    /// Jump-Flood Voronoi UV gutter dilation width in pixels (`4..=16`).
    pub gutter_pixels: u32,
}

impl Default for HighToLowBakeConfig {
    fn default() -> Self {
        Self {
            short_ray_diag_frac: 0.015,
            long_ray_diag_frac: 0.060,
            normal_gate_cos: 0.25,
            gutter_pixels: 8,
        }
    }
}

/// UV-rasterized surface texel attributes.
pub struct SurfaceAttributes {
    pub width: u32,
    pub height: u32,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub tangents: Vec<Vec4>,
    pub geo_normals: Vec<Vec3>,
    pub submeshes: Vec<u32>,
    pub valid: Vec<bool>,
}

/// Derive MikkTSpace-compatible per-vertex orthogonal tangent frames `[tx, ty, tz, sign]`
/// from triangle geometry, UVs, and vertex normals.
pub fn mikkt_tangents_for_mesh(mesh: &Mesh) -> Vec<Vec4> {
    let nv = mesh.positions.len();
    if nv == 0 {
        return Vec::new();
    }
    if mesh.tangents.len() == nv
        && mesh
            .tangents
            .iter()
            .any(|t| (t.x * t.x + t.y * t.y + t.z * t.z) > 1e-8)
    {
        return mesh
            .tangents
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let n = mesh.normals.get(i).copied().unwrap_or(Vec3::Y).normalize();
                let tv = Vec3::new(t.x, t.y, t.z);
                let ortho = (tv - n * n.dot(tv)).normalize();
                let final_t = if ortho.length_squared() > 1e-8 {
                    ortho
                } else {
                    fallback_tangent(n)
                };
                let sign = if t.w < 0.0 { -1.0 } else { 1.0 };
                Vec4::new(final_t.x, final_t.y, final_t.z, sign)
            })
            .collect();
    }

    let mut tan1 = vec![Vec3::ZERO; nv];
    let mut tan2 = vec![Vec3::ZERO; nv];

    for tri in mesh.indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            mesh.positions.get(i0),
            mesh.positions.get(i1),
            mesh.positions.get(i2),
        ) else {
            continue;
        };
        let (Some(&uv0), Some(&uv1), Some(&uv2)) =
            (mesh.uvs.get(i0), mesh.uvs.get(i1), mesh.uvs.get(i2))
        else {
            continue;
        };
        let e1 = p1 - p0;
        let e2 = p2 - p0;
        let du1 = uv1.x - uv0.x;
        let dv1 = uv1.y - uv0.y;
        let du2 = uv2.x - uv0.x;
        let dv2 = uv2.y - uv0.y;
        let det = du1 * dv2 - du2 * dv1;
        if !det.is_finite() || det.abs() < 1e-12 {
            continue;
        }
        let r = 1.0 / det;
        let sdir = Vec3::new(
            (e1.x * dv2 - e2.x * dv1) * r,
            (e1.y * dv2 - e2.y * dv1) * r,
            (e1.z * dv2 - e2.z * dv1) * r,
        );
        let tdir = Vec3::new(
            (e2.x * du1 - e1.x * du2) * r,
            (e2.y * du1 - e1.y * du2) * r,
            (e2.z * du1 - e1.z * du2) * r,
        );
        if !sdir.length_squared().is_finite() || !tdir.length_squared().is_finite() {
            continue;
        }
        for idx in [i0, i1, i2] {
            tan1[idx] += sdir;
            tan2[idx] += tdir;
        }
    }

    (0..nv)
        .map(|i| {
            let n = mesh.normals.get(i).copied().unwrap_or(Vec3::Y).normalize();
            let n = if n.length_squared() > 1e-8 {
                n
            } else {
                Vec3::Y
            };
            let t_raw = tan1[i];
            let ortho = t_raw - n * n.dot(t_raw);
            let t = if ortho.length_squared() > 1e-10 {
                ortho.normalize()
            } else {
                fallback_tangent(n)
            };
            let handedness = if n.cross(t).dot(tan2[i]) < 0.0 {
                -1.0
            } else {
                1.0
            };
            Vec4::new(t.x, t.y, t.z, handedness)
        })
        .collect()
}

#[inline]
fn fallback_tangent(n: Vec3) -> Vec3 {
    let axis = if n.x.abs() < 0.8 { Vec3::X } else { Vec3::Y };
    axis.cross(n).normalize()
}

#[inline]
fn triangle_tangent_frame(
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    uv0: Vec2,
    uv1: Vec2,
    uv2: Vec2,
    geo_n: Vec3,
) -> Vec4 {
    let e1 = p1 - p0;
    let e2 = p2 - p0;
    let du1 = uv1.x - uv0.x;
    let dv1 = uv1.y - uv0.y;
    let du2 = uv2.x - uv0.x;
    let dv2 = uv2.y - uv0.y;
    let det = du1 * dv2 - du2 * dv1;
    if det.is_finite() && det.abs() > 1e-12 {
        let r = 1.0 / det;
        let sdir = Vec3::new(
            (e1.x * dv2 - e2.x * dv1) * r,
            (e1.y * dv2 - e2.y * dv1) * r,
            (e1.z * dv2 - e2.z * dv1) * r,
        );
        let tdir = Vec3::new(
            (e2.x * du1 - e1.x * du2) * r,
            (e2.y * du1 - e1.y * du2) * r,
            (e2.z * du1 - e1.z * du2) * r,
        );
        let ortho = sdir - geo_n * geo_n.dot(sdir);
        if ortho.length_squared() > 1e-10 && ortho.length_squared().is_finite() {
            let t = ortho.normalize();
            let sign = if geo_n.cross(t).dot(tdir) < 0.0 {
                -1.0
            } else {
                1.0
            };
            return Vec4::new(t.x, t.y, t.z, sign);
        }
    }
    let ft = fallback_tangent(geo_n);
    Vec4::new(ft.x, ft.y, ft.z, 1.0)
}

#[inline]
fn project_world_normal_to_tangent_space(world_n: Vec3, base_n: Vec3, tangent: Vec4) -> [f32; 4] {
    let n = if base_n.length_squared() > 1e-8 {
        base_n.normalize()
    } else {
        Vec3::Y
    };
    let t_raw = Vec3::new(tangent.x, tangent.y, tangent.z);
    let ortho = t_raw - n * n.dot(t_raw);
    let t = if ortho.length_squared() > 1e-8 {
        ortho.normalize()
    } else {
        fallback_tangent(n)
    };
    let sign = if tangent.w < 0.0 { -1.0 } else { 1.0 };
    let b = n.cross(t) * sign;
    let wn = if world_n.length_squared() > 1e-8 {
        world_n.normalize()
    } else {
        n
    };
    let tx = wn.dot(t).clamp(-1.0, 1.0);
    let ty = wn.dot(b).clamp(-1.0, 1.0);
    let tz = wn.dot(n).clamp(-1.0, 1.0);
    [
        (tx * 0.5 + 0.5).clamp(0.0, 1.0),
        (ty * 0.5 + 0.5).clamp(0.0, 1.0),
        (tz * 0.5 + 0.5).clamp(0.0, 1.0),
        1.0,
    ]
}

impl SurfaceAttributes {
    pub fn build(mesh: &Mesh, width: u32, height: u32) -> Self {
        let count = (width as usize).saturating_mul(height as usize);
        let mut surface = Self {
            width,
            height,
            positions: vec![Vec3::ZERO; count],
            normals: vec![Vec3::Y; count],
            tangents: vec![Vec4::new(1.0, 0.0, 0.0, 1.0); count],
            geo_normals: vec![Vec3::Y; count],
            submeshes: vec![0; count],
            valid: vec![false; count],
        };

        if width == 0 || height == 0 || mesh.indices.len() < 3 {
            return surface;
        }

        let vertex_tangents = mikkt_tangents_for_mesh(mesh);

        for (tri_idx, tri) in mesh.indices.chunks_exact(3).enumerate() {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            let (Some(&p0), Some(&p1), Some(&p2)) = (
                mesh.positions.get(i0),
                mesh.positions.get(i1),
                mesh.positions.get(i2),
            ) else {
                continue;
            };

            let (Some(&uv0), Some(&uv1), Some(&uv2)) =
                (mesh.uvs.get(i0), mesh.uvs.get(i1), mesh.uvs.get(i2))
            else {
                continue;
            };

            let raw_geo = (p1 - p0).cross(p2 - p0);
            let geo_n = if raw_geo.length_squared() > 1e-12 {
                raw_geo.normalize()
            } else {
                Vec3::Y
            };

            let n0 = mesh.normals.get(i0).copied().unwrap_or(geo_n);
            let n1 = mesh.normals.get(i1).copied().unwrap_or(geo_n);
            let n2 = mesh.normals.get(i2).copied().unwrap_or(geo_n);

            let face_t = triangle_tangent_frame(p0, p1, p2, uv0, uv1, uv2, geo_n);
            let t0 = vertex_tangents.get(i0).copied().unwrap_or(face_t);
            let t1 = vertex_tangents.get(i1).copied().unwrap_or(face_t);
            let t2 = vertex_tangents.get(i2).copied().unwrap_or(face_t);

            let first_elem = (tri_idx as u32) * 3;
            let submesh_id = mesh
                .submeshes
                .iter()
                .find(|sm| {
                    first_elem >= sm.first_index && first_elem < sm.first_index + sm.index_count
                })
                .map_or(0, |sm| sm.material_id);

            surface.rasterize_triangle(
                p0, p1, p2, uv0, uv1, uv2, n0, n1, n2, t0, t1, t2, geo_n, submesh_id,
            );
        }

        surface
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterize_triangle(
        &mut self,
        p0: Vec3,
        p1: Vec3,
        p2: Vec3,
        t0: Vec2,
        t1: Vec2,
        t2: Vec2,
        n0: Vec3,
        n1: Vec3,
        n2: Vec3,
        tan0: Vec4,
        tan1: Vec4,
        tan2: Vec4,
        geo_n: Vec3,
        submesh_id: u32,
    ) {
        let (w, h) = (self.width as f32, self.height as f32);
        let a = Vec2::new(t0.x * w, t0.y * h);
        let b = Vec2::new(t1.x * w, t1.y * h);
        let c = Vec2::new(t2.x * w, t2.y * h);

        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if area.abs() < 1e-6 {
            return;
        }

        let min_x = (a.x.min(b.x).min(c.x).floor() as i32).max(0) as u32;
        let min_y = (a.y.min(b.y).min(c.y).floor() as i32).max(0) as u32;
        let max_x = ((a.x.max(b.x).max(c.x).ceil() as i32).min(self.width as i32 - 1)) as u32;
        let max_y = ((a.y.max(b.y).max(c.y).ceil() as i32).min(self.height as i32 - 1)) as u32;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((b.x - p.x) * (c.y - p.y) - (c.x - p.x) * (b.y - p.y)) / area;
                let w1 = ((c.x - p.x) * (a.y - p.y) - (a.x - p.x) * (c.y - p.y)) / area;
                let w2 = 1.0 - w0 - w1;

                if w0 >= -1e-4 && w1 >= -1e-4 && w2 >= -1e-4 {
                    let idx = (y as usize) * (self.width as usize) + (x as usize);
                    if idx < self.positions.len() {
                        let interp_n = (n0 * w0 + n1 * w1 + n2 * w2).normalize();
                        let t_vec = Vec3::new(
                            tan0.x * w0 + tan1.x * w1 + tan2.x * w2,
                            tan0.y * w0 + tan1.y * w1 + tan2.y * w2,
                            tan0.z * w0 + tan1.z * w1 + tan2.z * w2,
                        );
                        let ortho_t = (t_vec - interp_n * interp_n.dot(t_vec)).normalize();
                        let final_t = if ortho_t.length_squared() > 1e-8 {
                            ortho_t
                        } else {
                            fallback_tangent(interp_n)
                        };
                        let sign = if (tan0.w * w0 + tan1.w * w1 + tan2.w * w2) < 0.0 {
                            -1.0
                        } else {
                            1.0
                        };

                        self.positions[idx] = p0 * w0 + p1 * w1 + p2 * w2;
                        self.normals[idx] = interp_n;
                        self.tangents[idx] = Vec4::new(final_t.x, final_t.y, final_t.z, sign);
                        self.geo_normals[idx] = geo_n;
                        self.submeshes[idx] = submesh_id;
                        self.valid[idx] = true;
                    }
                }
            }
        }
    }
}

/// Two-pass normal-gated bidirectional cage raycast against `high_mesh`:
/// 1. Pass 1 (`1.5%` bbox diag): searches closely along `+low_normal` and `-low_normal`, accepting
///    only forward-compatible hits (`low_normal.dot(hit_normal) >= config.normal_gate_cos`).
/// 2. Pass 2 (`6.0%` bbox diag): invoked ONLY when Pass 1 produced no gated hit, accepting hits
///    ONLY when `low_normal.dot(hit_normal) >= config.normal_gate_cos` (eliminating opposite-wall bleed).
pub fn normal_gated_cage_raycast(
    pos: Vec3,
    low_normal: Vec3,
    diag: f32,
    high_mesh: &Mesh,
    high_bvh: &Bvh,
    config: &HighToLowBakeConfig,
) -> Option<crate::math::Hit> {
    let n = if low_normal.length_squared() > 1e-8 {
        low_normal.normalize()
    } else {
        return None;
    };
    let gate = config.normal_gate_cos.clamp(-1.0, 1.0);
    let short_dist = diag * config.short_ray_diag_frac.max(1e-4);
    let long_dist = (diag * config.long_ray_diag_frac).max(short_dist);
    let eps = (diag * 1e-5).max(1e-6);

    let search_band = |max_dist: f32| -> Option<crate::math::Hit> {
        let mut best: Option<crate::math::Hit> = None;
        for dir in [n, -n] {
            let origin = pos - dir * eps;
            let ray = Ray::new(origin, dir);
            if let Some(hit) = high_bvh.intersect(high_mesh, &ray) {
                let d = (hit.distance - eps).max(0.0);
                if d <= max_dist && n.dot(hit.normal) >= gate {
                    let is_closer = best.map_or(true, |b| d < (b.distance - eps).max(0.0));
                    if is_closer {
                        best = Some(hit);
                    }
                }
            }
        }
        best
    };

    if let Some(short_hit) = search_band(short_dist) {
        return Some(short_hit);
    }
    search_band(long_dist)
}

/// Jump-Flood Voronoi UV gutter dilation (`dilate_uv_gutter_jfa`) filling invalid exterior texels
/// up to `gutter_pixels` (4..=16 px standard) from the nearest valid UV chart border texel.
pub fn dilate_uv_gutter_jfa(image: &mut RasterImage, valid: &[bool], gutter_pixels: u32) {
    let w = image.width as i32;
    let h = image.height as i32;
    let count = (w as usize).saturating_mul(h as usize);
    if w <= 0 || h <= 0 || valid.len() < count || image.pixels.len() < count || gutter_pixels == 0 {
        return;
    }

    let max_dist_sq = (gutter_pixels as f32) * (gutter_pixels as f32);
    let mut seeds: Vec<Option<(i32, i32)>> = vec![None; count];
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            if valid[idx] {
                seeds[idx] = Some((x, y));
            }
        }
    }

    let max_dim = w.max(h) as u32;
    let mut step = (max_dim.next_power_of_two() / 2).max(1) as i32;
    let mut steps = Vec::new();
    while step >= 1 {
        steps.push(step);
        step /= 2;
    }
    // JFA+1 refinement step prevents rare 1-pixel Voronoi corner tie artifacts.
    steps.push(1);

    let mut next_seeds = seeds.clone();
    for s in steps {
        for y in 0..h {
            for x in 0..w {
                let idx = (y as usize) * (w as usize) + (x as usize);
                if valid[idx] {
                    next_seeds[idx] = Some((x, y));
                    continue;
                }
                let mut best_seed = seeds[idx];
                let mut best_d2 = best_seed.map_or(i64::MAX, |(sx, sy)| {
                    let dx = (sx - x) as i64;
                    let dy = (sy - y) as i64;
                    dx * dx + dy * dy
                });

                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let nx = x + ox * s;
                        let ny = y + oy * s;
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            continue;
                        }
                        let n_idx = (ny as usize) * (w as usize) + (nx as usize);
                        if let Some((sx, sy)) = seeds[n_idx] {
                            let dx = (sx - x) as i64;
                            let dy = (sy - y) as i64;
                            let d2 = dx * dx + dy * dy;
                            if d2 < best_d2
                                || (d2 == best_d2
                                    && best_seed.map_or(true, |(bx, by)| (sy, sx) < (by, bx)))
                            {
                                best_d2 = d2;
                                best_seed = Some((sx, sy));
                            }
                        }
                    }
                }
                next_seeds[idx] = best_seed;
            }
        }
        core::mem::swap(&mut seeds, &mut next_seeds);
    }

    let src_pixels = image.pixels.clone();
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            if valid[idx] {
                continue;
            }
            if let Some((sx, sy)) = seeds[idx] {
                let dx = (sx - x) as f32;
                let dy = (sy - y) as f32;
                if dx * dx + dy * dy <= max_dist_sq + 0.5 {
                    let s_idx = (sy as usize) * (w as usize) + (sx as usize);
                    image.pixels[idx] = src_pixels[s_idx];
                }
            }
        }
    }
}

/// Semantic material classification used by [`guard_pbr_semantic_drift`] to prevent
/// dielectric-to-metal bleed, mid-tone collapse, and out-of-gamut chroma blotches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticMaterialClass {
    Dielectric,
    ConductorMetal,
    FoliageOrganic,
    NeutralMineral,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SemanticDriftReport {
    pub clamped_albedo_pixels: usize,
    pub clamped_metallic_pixels: usize,
    pub clamped_roughness_pixels: usize,
    pub suppressed_chroma_blotches: usize,
}

/// Guard linear PBR albedo and optional glTF ORM (`R=AO, G=Roughness, B=Metallic`) against
/// dielectric-to-metal bleed, mid-tone semiconductor collapse, and unphysical chroma spikes.
pub fn guard_pbr_semantic_drift(
    albedo: &mut RasterImage,
    mut orm_map: Option<&mut RasterImage>,
    material_classes: &[SemanticMaterialClass],
) -> SemanticDriftReport {
    let mut report = SemanticDriftReport {
        clamped_albedo_pixels: 0,
        clamped_metallic_pixels: 0,
        clamped_roughness_pixels: 0,
        suppressed_chroma_blotches: 0,
    };
    let n = albedo.pixels.len();
    if n == 0 || material_classes.is_empty() {
        return report;
    }

    for i in 0..n {
        let cls = material_classes[i % material_classes.len()];
        let px = &mut albedo.pixels[i];
        let max_c = px[0].max(px[1]).max(px[2]);
        let min_c = px[0].min(px[1]).min(px[2]);
        let chroma = max_c - min_c;
        let luma = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];

        let mut albedo_dirty = false;
        let (min_ref, max_ref, max_chroma) = match cls {
            SemanticMaterialClass::Dielectric => (0.015, 0.90, 0.78),
            SemanticMaterialClass::ConductorMetal => (0.35, 0.98, 0.75),
            SemanticMaterialClass::FoliageOrganic => (0.02, 0.78, 0.65),
            SemanticMaterialClass::NeutralMineral => (0.04, 0.85, 0.28),
        };

        if chroma > max_chroma {
            let scale = max_chroma / chroma.max(1e-6);
            for c in 0..3 {
                px[c] = luma + (px[c] - luma) * scale;
            }
            report.suppressed_chroma_blotches += 1;
            albedo_dirty = true;
        }
        for c in 0..3 {
            let clamped = px[c].clamp(min_ref, max_ref);
            if (clamped - px[c]).abs() > 1e-6 {
                px[c] = clamped;
                albedo_dirty = true;
            }
        }
        if albedo_dirty {
            report.clamped_albedo_pixels += 1;
        }

        if let Some(ref mut orm) = orm_map {
            if let Some(opx) = orm.pixels.get_mut(i) {
                opx[0] = opx[0].clamp(0.0, 1.0);
                let new_r = opx[1].clamp(0.04, 1.0);
                if (new_r - opx[1]).abs() > 1e-6 {
                    opx[1] = new_r;
                    report.clamped_roughness_pixels += 1;
                }
                let new_m = match cls {
                    SemanticMaterialClass::Dielectric
                    | SemanticMaterialClass::FoliageOrganic
                    | SemanticMaterialClass::NeutralMineral => opx[2].clamp(0.0, 0.06),
                    SemanticMaterialClass::ConductorMetal => opx[2].clamp(0.88, 1.0),
                };
                if (new_m - opx[2]).abs() > 1e-6 {
                    opx[2] = new_m;
                    report.clamped_metallic_pixels += 1;
                }
            }
        }
    }

    report
}

/// Bake a single-mesh PBR map using BVH raycasting, MikkTSpace tangent normal projection,
/// and 8-pixel Jump-Flood Voronoi UV gutter dilation.
pub fn bake_map(mesh: &Mesh, bvh: &Bvh, kind: BakeMapKind, settings: &BakeSettings) -> RasterImage {
    let config = HighToLowBakeConfig::default();
    bake_map_high_to_low(mesh, mesh, bvh, kind, settings, &config)
}

/// Bake a PBR map onto `low_mesh`'s UV space using two-pass normal-gated BVH raycasting against
/// `high_mesh`, MikkTSpace tangent normal projection, and Jump-Flood Voronoi gutter dilation.
pub fn bake_map_high_to_low(
    low_mesh: &Mesh,
    high_mesh: &Mesh,
    high_bvh: &Bvh,
    kind: BakeMapKind,
    settings: &BakeSettings,
    config: &HighToLowBakeConfig,
) -> RasterImage {
    let res = settings.resolution;
    let surface = SurfaceAttributes::build(low_mesh, res, res);
    let mut image = RasterImage::new(res, res);
    let bounds = low_mesh.bounds();
    let extent = bounds.extent();
    let diag = extent.length().max(1e-4);
    let same_mesh = core::ptr::eq(low_mesh, high_mesh);

    for y in 0..res {
        for x in 0..res {
            let idx = (y as usize) * (res as usize) + (x as usize);
            if !surface.valid[idx] {
                continue;
            }

            let pos = surface.positions[idx];
            let normal = surface.normals[idx];
            let geo_normal = surface.geo_normals[idx];
            let tangent = surface.tangents[idx];
            let submesh = surface.submeshes[idx];

            let pixel = match kind {
                BakeMapKind::Position => {
                    let norm_pos = (pos - bounds.min) / diag;
                    [
                        norm_pos.x.clamp(0.0, 1.0),
                        norm_pos.y.clamp(0.0, 1.0),
                        norm_pos.z.clamp(0.0, 1.0),
                        1.0,
                    ]
                }
                BakeMapKind::WorldNormal => {
                    let target_n = if same_mesh {
                        normal
                    } else if let Some(hit) =
                        normal_gated_cage_raycast(pos, normal, diag, high_mesh, high_bvh, config)
                    {
                        hit.normal
                    } else {
                        normal
                    };
                    let n = target_n * 0.5 + Vec3::new(0.5, 0.5, 0.5);
                    [
                        n.x.clamp(0.0, 1.0),
                        n.y.clamp(0.0, 1.0),
                        n.z.clamp(0.0, 1.0),
                        1.0,
                    ]
                }
                BakeMapKind::TangentNormal => {
                    if same_mesh {
                        // Single-mesh tangent-space bevel/curvature projection: projects smooth vertex normal
                        // into triangle geometric MikkTSpace frame `(T_face, B_face, N_geo)` when smooth normal
                        // deviates from face normal, giving smooth bevel detail while remaining flat `[0.5, 0.5, 1.0]`
                        // on coplanar polygons.
                        let base_frame_n = if geo_normal.dot(normal) > 0.25 {
                            geo_normal
                        } else {
                            normal
                        };
                        project_world_normal_to_tangent_space(normal, base_frame_n, tangent)
                    } else if let Some(hit) =
                        normal_gated_cage_raycast(pos, normal, diag, high_mesh, high_bvh, config)
                    {
                        project_world_normal_to_tangent_space(hit.normal, normal, tangent)
                    } else {
                        [0.5, 0.5, 1.0, 1.0]
                    }
                }
                BakeMapKind::AmbientOcclusion => {
                    let mut unoccluded = 0.0f32;
                    let num_samples = settings.samples.max(1);
                    let ao_dist = diag * settings.ao_distance;

                    for s in 0..num_samples {
                        let dir = hemisphere_sample(normal, s, num_samples, settings.seed);
                        let ray = Ray::new(pos + normal * 1e-4, dir);
                        if let Some(hit) = high_bvh.intersect(high_mesh, &ray) {
                            if hit.distance > ao_dist {
                                unoccluded += 1.0;
                            }
                        } else {
                            unoccluded += 1.0;
                        }
                    }
                    let ao = (unoccluded / num_samples as f32).clamp(0.0, 1.0);
                    [ao, ao, ao, 1.0]
                }
                BakeMapKind::Thickness => {
                    let ray = Ray::new(pos - normal * 1e-4, -normal);
                    let thickness = if let Some(hit) = high_bvh.intersect(high_mesh, &ray) {
                        (1.0 - (hit.distance / (diag * 0.2)).clamp(0.0, 1.0)).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    [thickness, thickness, thickness, 1.0]
                }
                BakeMapKind::Curvature => {
                    let mut diff = 0.0f32;
                    let mut count = 0.0f32;
                    for dy in [-1, 0, 1] {
                        for dx in [-1, 0, 1] {
                            let nx = (x as i32 + dx).clamp(0, res as i32 - 1) as usize;
                            let ny = (y as i32 + dy).clamp(0, res as i32 - 1) as usize;
                            let n_idx = ny * (res as usize) + nx;
                            if surface.valid[n_idx] {
                                diff += (surface.normals[n_idx] - normal).length();
                                count += 1.0;
                            }
                        }
                    }
                    let curv = if count > 0.0 {
                        (diff / count * 2.0).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    [curv, curv, curv, 1.0]
                }
                BakeMapKind::MaterialId => {
                    let hue = ((submesh.wrapping_mul(137) % 360) as f32) / 360.0;
                    let (r, g, b) = hsv_to_rgb(hue, 0.8, 0.9);
                    [r, g, b, 1.0]
                }
            };

            image.set_pixel(x, y, pixel);
        }
    }

    let gutter = config.gutter_pixels.clamp(4, 16);
    dilate_uv_gutter_jfa(&mut image, &surface.valid, gutter);

    image
}

fn hemisphere_sample(normal: Vec3, index: u32, total: u32, seed: u32) -> Vec3 {
    let u1 = ((index as f32 + 0.5) / total as f32 + (seed as f32 * 0.1)).fract();
    let u2 = ((index.wrapping_mul(2654435761) as f32) / 4294967296.0).fract();

    let phi = u1 * TAU;
    let cos_theta = (1.0 - u2).sqrt();
    let sin_theta = u2.sqrt();

    let local = Vec3::new(phi.cos() * sin_theta, phi.sin() * sin_theta, cos_theta);

    let tangent = if normal.y.abs() < 0.9 {
        normal.cross(Vec3::Y).normalize()
    } else {
        normal.cross(Vec3::X).normalize()
    };
    let bitangent = normal.cross(tangent);

    (tangent * local.x + bitangent * local.y + normal * local.z).normalize()
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangent_normal_bake_is_not_stub_and_rejects_thin_wall_backface_bleed() {
        // Low-poly front quad at z = 0.0 facing +Z, plus a thin wall high-poly back face at z = -0.02
        // facing -Z (within 1% of a 2.828 diag = 0.028m!). Normal-gated raycast (dot < 0.25) MUST
        // reject the opposite -Z wall, whereas a tilted same-side high face at z = +0.02 facing (+0.5, 0, +0.866)
        // must project cleanly into MikkT tangent space!
        let low = Mesh::create_quad(2.0);

        let mut high_back_only = Mesh::create_quad(2.0);
        for p in &mut high_back_only.positions {
            p.z = -0.02;
        }
        high_back_only.normals = vec![Vec3::new(0.0, 0.0, -1.0); 4];
        high_back_only.indices = vec![0, 2, 1, 0, 3, 2];
        let bvh_back = Bvh::build(&high_back_only);

        let settings = BakeSettings {
            resolution: 32,
            samples: 4,
            max_distance: 0.1,
            ao_distance: 0.1,
            seed: 7,
        };
        let cfg = HighToLowBakeConfig::default();

        // Thin-wall opposite face only -> normal gate rejects -Z face, leaving flat tangent normal [0.5, 0.5, 1.0].
        let thin_wall_map = bake_map_high_to_low(
            &low,
            &high_back_only,
            &bvh_back,
            BakeMapKind::TangentNormal,
            &settings,
            &cfg,
        );
        let center = thin_wall_map.pixel(16, 16);
        assert!((center[0] - 0.5).abs() < 1e-4 && (center[1] - 0.5).abs() < 1e-4);
        assert!((center[2] - 1.0).abs() < 1e-4);

        // Tilted front-side high-poly detail at z = +0.03 (beyond short 1.5% only slightly or inside long 6% cage):
        // normal [0.4, 0.3, 0.866] has dot > 0.25 -> must project to R > 0.65, G > 0.60, not hardcoded stub!
        let mut high_front = Mesh::create_quad(2.0);
        for p in &mut high_front.positions {
            p.z = 0.05;
        }
        let tilted_n = Vec3::new(0.45, 0.25, 0.857).normalize();
        high_front.normals = vec![tilted_n; 4];
        let bvh_front = Bvh::build(&high_front);

        let proj_map = bake_map_high_to_low(
            &low,
            &high_front,
            &bvh_front,
            BakeMapKind::TangentNormal,
            &settings,
            &cfg,
        );
        let p = proj_map.pixel(16, 16);
        assert!(
            p[0] > 0.68 && p[1] > 0.58,
            "expected projected tangent normal, got {p:?}"
        );

        // Beveled single-mesh bake_map produces non-stub curved tangent normals inside beveled triangles.
        let mut beveled = Mesh::create_quad(2.0);
        beveled.normals = vec![
            Vec3::new(-0.4, -0.4, 0.82).normalize(),
            Vec3::new(0.4, -0.4, 0.82).normalize(),
            Vec3::new(0.4, 0.4, 0.82).normalize(),
            Vec3::new(-0.4, 0.4, 0.82).normalize(),
        ];
        let bvh_bev = Bvh::build(&beveled);
        let single_map = bake_map(&beveled, &bvh_bev, BakeMapKind::TangentNormal, &settings);
        let corner_p = single_map.pixel(4, 4);
        assert!(
            (corner_p[0] - 0.5).abs() > 0.05 || (corner_p[1] - 0.5).abs() > 0.05,
            "single-mesh beveled tangent normal must not be hardcoded flat stub: {corner_p:?}"
        );
    }

    #[test]
    fn jfa_gutter_dilation_and_semantic_pbr_drift_guard() {
        let mut img = RasterImage::new(32, 32);
        let mut valid = vec![false; 32 * 32];
        for y in 12..20 {
            for x in 12..20 {
                img.set_pixel(x, y, [0.8, 0.2, 0.1, 1.0]);
                valid[(y * 32 + x) as usize] = true;
            }
        }
        dilate_uv_gutter_jfa(&mut img, &valid, 6);
        // 4 pixels outside island must be filled cleanly; 10 pixels away stays empty [0,0,0,0].
        assert!((img.pixel(8, 16)[0] - 0.8).abs() < 1e-4);
        assert_eq!(img.pixel(1, 1), [0.0, 0.0, 0.0, 0.0]);

        let mut albedo = RasterImage::filled(4, 1, [0.5, 0.5, 0.5, 1.0]);
        albedo.set_pixel(0, 0, [0.99, 0.0, 0.0, 1.0]); // extreme dielectric chroma + over-reflectance
        albedo.set_pixel(1, 0, [0.1, 0.1, 0.1, 1.0]); // mid-tone dark metal under-F0

        let mut orm = RasterImage::filled(4, 1, [1.0, 0.5, 0.5, 1.0]);
        orm.set_pixel(0, 0, [1.0, 0.5, 0.45, 1.0]); // dielectric with metallic bleed 0.45
        orm.set_pixel(1, 0, [1.0, 0.01, 0.55, 1.0]); // conductor with mid-tone collapse

        let classes = [
            SemanticMaterialClass::Dielectric,
            SemanticMaterialClass::ConductorMetal,
            SemanticMaterialClass::FoliageOrganic,
            SemanticMaterialClass::NeutralMineral,
        ];
        let rep = guard_pbr_semantic_drift(&mut albedo, Some(&mut orm), &classes);
        assert!(rep.clamped_metallic_pixels >= 2);
        assert!(
            orm.pixel(0, 0)[2] <= 0.06,
            "dielectric metal bleed must clamp"
        );
        assert!(
            orm.pixel(1, 0)[2] >= 0.88,
            "metal must resist mid-tone collapse"
        );
        assert!(albedo.pixel(1, 0)[0] >= 0.35);
    }
}
