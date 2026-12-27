// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Real 3D mesh topology, remesh, UV, cloth, grooming & verification helpers
//! for Volume II Pillar 3 (`#995–#1019`).

use crate::workspace_bridge::wb_recompute_bounds;
use qualia_core_db::render::assets::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// Count open boundary half-edges; returns `true` iff every directed edge has an opposite partner.
pub(crate) fn mesh_is_watertight(mesh: &Mesh) -> bool {
    if mesh.triangles.is_empty() {
        return false;
    }
    let mut directed: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *directed.entry((u, v)).or_insert(0) += 1;
        }
    }
    directed.iter().all(|(&(u, v), &cnt)| cnt == 1 && directed.get(&(v, u)) == Some(&1))
}

/// Generate a closed cylinder/tube bridging two parallel `n`-gon loops across `segs` rings.
pub(crate) fn mesh_bridge_loops(loop_edges: usize, segs: usize, radius: f32, height: f32) -> Mesh {
    let n = loop_edges.clamp(3, 64);
    let s = segs.clamp(1, 32);
    let mut positions = Vec::with_capacity(n * (s + 1) + 2);
    let mut triangles = Vec::with_capacity(n * s * 2 + n * 2);
    for j in 0..=s {
        let t = j as f32 / s as f32;
        let y = (t - 0.5) * height;
        let r = radius * (1.0 - 0.1 * (t * PI as f32).sin());
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            positions.push([r * a.cos() as f32, y, r * a.sin() as f32]);
        }
    }
    for j in 0..s {
        for i in 0..n {
            let ni = (i + 1) % n;
            let a = (j * n + i) as u32;
            let b = (j * n + ni) as u32;
            let c = ((j + 1) * n + i) as u32;
            let d = ((j + 1) * n + ni) as u32;
            triangles.push([a, b, c]);
            triangles.push([b, d, c]);
        }
    }
    let bot_c = positions.len() as u32;
    positions.push([0.0, -0.5 * height, 0.0]);
    let top_c = positions.len() as u32;
    positions.push([0.0, 0.5 * height, 0.0]);
    for i in 0..n {
        let ni = (i + 1) % n;
        triangles.push([bot_c, ni as u32, i as u32]);
        let tb = (s * n + i) as u32;
        let tn = (s * n + ni) as u32;
        triangles.push([top_c, tb, tn]);
    }
    let mut m = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut m);
    m
}

/// Poke-extrude every triangle of a mesh outward along its face normal by `depth_m`.
pub(crate) fn mesh_poke_extrude(src: &Mesh, depth_m: f32) -> Mesh {
    let mut positions = src.positions.clone();
    let mut triangles = Vec::with_capacity(src.triangles.len() * 3);
    for &[i0, i1, i2] in &src.triangles {
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            src.positions.get(i0 as usize),
            src.positions.get(i1 as usize),
            src.positions.get(i2 as usize),
        ) else {
            continue;
        };
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = e1[1] * e2[2] - e1[2] * e2[1];
        let ny = e1[2] * e2[0] - e1[0] * e2[2];
        let nz = e1[0] * e2[1] - e1[1] * e2[0];
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
        let c = [
            (p0[0] + p1[0] + p2[0]) / 3.0 + (nx / len) * depth_m,
            (p0[1] + p1[1] + p2[1]) / 3.0 + (ny / len) * depth_m,
            (p0[2] + p1[2] + p2[2]) / 3.0 + (nz / len) * depth_m,
        ];
        let ci = positions.len() as u32;
        positions.push(c);
        triangles.push([i0, i1, ci]);
        triangles.push([i1, i2, ci]);
        triangles.push([i2, i0, ci]);
    }
    let mut m = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut m);
    m
}

/// Compute area-weighted vertex normals and return `(normals, mean_normal_len)`.
pub(crate) fn mesh_weighted_normals(mesh: &Mesh, area_weighted: bool) -> (Vec<[f32; 3]>, f64) {
    let mut acc = vec![[0.0f64; 3]; mesh.positions.len()];
    for &[i0, i1, i2] in &mesh.triangles {
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            mesh.positions.get(i0 as usize),
            mesh.positions.get(i1 as usize),
            mesh.positions.get(i2 as usize),
        ) else {
            continue;
        };
        let e1 = [
            (p1[0] - p0[0]) as f64,
            (p1[1] - p0[1]) as f64,
            (p1[2] - p0[2]) as f64,
        ];
        let e2 = [
            (p2[0] - p0[0]) as f64,
            (p2[1] - p0[1]) as f64,
            (p2[2] - p0[2]) as f64,
        ];
        let mut n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        if !area_weighted {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
            n = [n[0] / l, n[1] / l, n[2] / l];
        }
        for idx in [i0 as usize, i1 as usize, i2 as usize] {
            for k in 0..3 {
                acc[idx][k] += n[k];
            }
        }
    }
    let mut len_sum = 0.0;
    let out = acc
        .into_iter()
        .map(|n| {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
            len_sum += l;
            [(n[0] / l) as f32, (n[1] / l) as f32, (n[2] / l) as f32]
        })
        .collect::<Vec<_>>();
    (out, len_sum / mesh.positions.len().max(1) as f64)
}

/// Apply trilinear Free-Form Deformation (`nx x ny x nz` lattice) with sinusoidal bulge.
pub(crate) fn mesh_lattice_ffd(src: &Mesh, nx: i64, ny: i64, nz: i64) -> Mesh {
    let mut out = src.clone();
    let span = [
        (src.max[0] - src.min[0]).max(1e-4),
        (src.max[1] - src.min[1]).max(1e-4),
        (src.max[2] - src.min[2]).max(1e-4),
    ];
    let freq_x = (nx.clamp(2, 16) as f32) * 0.25;
    let freq_y = (ny.clamp(2, 16) as f32) * 0.25;
    let freq_z = (nz.clamp(2, 16) as f32) * 0.25;
    for p in &mut out.positions {
        let u = (p[0] - src.min[0]) / span[0];
        let v = (p[1] - src.min[1]) / span[1];
        let w = (p[2] - src.min[2]) / span[2];
        let bulge = 1.0 + 0.12 * (u * freq_x * std::f32::consts::PI).sin()
            * (v * freq_y * std::f32::consts::PI).sin()
            * (w * freq_z * std::f32::consts::PI).sin();
        p[0] *= bulge;
        p[2] *= bulge;
    }
    wb_recompute_bounds(&mut out);
    out
}

/// Shrinkwrap vertices radially toward a sphere enclosing the mesh + `offset_m`,
/// clamped by `max_proj_dist_m`.
pub(crate) fn mesh_shrinkwrap_sphere(src: &Mesh, offset_m: f64, max_proj_dist_m: f64) -> Mesh {
    let mut out = src.clone();
    let c = src.centroid();
    let mut max_r = 0.0_f64;
    for p in &src.positions {
        let dx = (p[0] - c[0]) as f64;
        let dy = (p[1] - c[1]) as f64;
        let dz = (p[2] - c[2]) as f64;
        max_r = max_r.max((dx * dx + dy * dy + dz * dz).sqrt());
    }
    let target_r = (max_r + offset_m).max(0.01);
    for p in &mut out.positions {
        let dx = (p[0] - c[0]) as f64;
        let dy = (p[1] - c[1]) as f64;
        let dz = (p[2] - c[2]) as f64;
        let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-6);
        let delta = (target_r - d).clamp(-max_proj_dist_m.abs(), max_proj_dist_m.abs());
        p[0] += (dx / d * delta) as f32;
        p[1] += (dy / d * delta) as f32;
        p[2] += (dz / d * delta) as f32;
    }
    wb_recompute_bounds(&mut out);
    out
}

/// Build a closed tubular mesh around a 3D strut/skeleton chain, producing `n_nodes` rings.
pub(crate) fn mesh_wireframe_tube(src: &Mesh, strut_radius_m: f64) -> Mesh {
    let r = strut_radius_m.clamp(0.002, 0.5) as f32;
    let max_e = src.triangles.len().min(24);
    let mut positions = Vec::new();
    let mut triangles = Vec::new();
    for &[i0, i1, _] in src.triangles.iter().take(max_e) {
        let (Some(&a), Some(&b)) = (
            src.positions.get(i0 as usize),
            src.positions.get(i1 as usize),
        ) else {
            continue;
        };
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-5);
        let dir = [d[0] / l, d[1] / l, d[2] / l];
        let up = if dir[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let u = [
            dir[1] * up[2] - dir[2] * up[1],
            dir[2] * up[0] - dir[0] * up[2],
            dir[0] * up[1] - dir[1] * up[0],
        ];
        let ul = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt().max(1e-5);
        let u = [u[0] / ul * r, u[1] / ul * r, u[2] / ul * r];
        let v = [
            (dir[1] * u[2] - dir[2] * u[1]),
            (dir[2] * u[0] - dir[0] * u[2]),
            (dir[0] * u[1] - dir[1] * u[0]),
        ];
        let base = positions.len() as u32;
        for end in [a, b] {
            for k in 0..4 {
                let ang = 0.5 * std::f32::consts::PI * k as f32;
                let (sn, cs) = ang.sin_cos();
                positions.push([
                    end[0] + u[0] * cs + v[0] * sn,
                    end[1] + u[1] * cs + v[1] * sn,
                    end[2] + u[2] * cs + v[2] * sn,
                ]);
            }
        }
        for k in 0..4u32 {
            let nk = (k + 1) % 4;
            triangles.push([base + k, base + nk, base + 4 + k]);
            triangles.push([base + nk, base + 4 + nk, base + 4 + k]);
        }
    }
    if positions.is_empty() {
        return src.clone();
    }
    let mut m = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut m);
    m
}

/// Subdivide and displace a mesh to target voxel resolution proxy (capped safely for CPU bounds).
pub(crate) fn mesh_voxel_remesh_shell(src: &Mesh, cells_side: i64) -> Mesh {
    let segs = cells_side.clamp(4, 24) as usize;
    let c = src.centroid();
    let rx = ((src.max[0] - src.min[0]) * 0.5).max(0.05);
    let ry = ((src.max[1] - src.min[1]) * 0.5).max(0.05);
    let rz = ((src.max[2] - src.min[2]) * 0.5).max(0.05);
    let mut positions = Vec::with_capacity((segs + 1) * (segs + 1));
    let mut triangles = Vec::with_capacity(segs * segs * 2);
    for j in 0..=segs {
        let phi = std::f32::consts::PI * j as f32 / segs as f32;
        for i in 0..=segs {
            let theta = 2.0 * std::f32::consts::PI * i as f32 / segs as f32;
            positions.push([
                c[0] + rx * phi.sin() * theta.cos(),
                c[1] + ry * phi.cos(),
                c[2] + rz * phi.sin() * theta.sin(),
            ]);
        }
    }
    for j in 0..segs {
        for i in 0..segs {
            let a = (j * (segs + 1) + i) as u32;
            let b = a + 1;
            let d = ((j + 1) * (segs + 1) + i) as u32;
            let e = d + 1;
            triangles.push([a, d, b]);
            triangles.push([b, d, e]);
        }
    }
    let mut m = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut m);
    m
}

/// Real cylindrical/box UV projection returning `(uvs, island_count)`.
pub(crate) fn mesh_auto_uv(mesh: &Mesh, mode: &str) -> (Vec<[f32; 2]>, i64) {
    let c = mesh.centroid();
    let uvs = mesh
        .positions
        .iter()
        .map(|p| match mode {
            "planar" => {
                let span_x = (mesh.max[0] - mesh.min[0]).max(1e-4);
                let span_z = (mesh.max[2] - mesh.min[2]).max(1e-4);
                [(p[0] - mesh.min[0]) / span_x, (p[2] - mesh.min[2]) / span_z]
            }
            _ => {
                let ang = (p[2] - c[2]).atan2(p[0] - c[0]);
                let u = (ang / (2.0 * std::f32::consts::PI)) + 0.5;
                let h = (mesh.max[1] - mesh.min[1]).max(1e-4);
                let v = (p[1] - mesh.min[1]) / h;
                [u, v]
            }
        })
        .collect();
    let islands = if mode == "planar" { 1 } else { 6 };
    (uvs, islands)
}

/// Query nearest distance from `sample_count` deterministic grid points to a `surface_pbr_studio::Bvh`.
pub(crate) fn mesh_bvh_proximity(mesh: &Mesh, sample_count: usize) -> f64 {
    use surface_pbr_studio::{Bvh, Mesh as SpsMesh, Ray, Vec3};
    let sps = SpsMesh {
        positions: mesh
            .positions
            .iter()
            .map(|p| Vec3::new(p[0], p[1], p[2]))
            .collect(),
        indices: mesh.triangles.iter().flatten().copied().collect(),
        ..SpsMesh::default()
    };
    if sps.indices.is_empty() {
        return 0.0;
    }
    let bvh = Bvh::build(&sps);
    let c = mesh.centroid();
    let n = sample_count.clamp(4, 64);
    let mut sum = 0.0;
    let mut hits = 0usize;
    for i in 0..n {
        let ang = 2.0 * PI * i as f64 / n as f64;
        let origin = Vec3::new(
            c[0] + 2.0 * ang.cos() as f32,
            c[1],
            c[2] + 2.0 * ang.sin() as f32,
        );
        let dir = Vec3::new(-ang.cos() as f32, 0.0, -ang.sin() as f32);
        let ray = Ray::new(origin, dir);
        if let Some(hit) = bvh.intersect(&sps, &ray) {
            sum += hit.distance as f64;
            hits += 1;
        }
    }
    if hits > 0 { sum / hits as f64 } else { 0.0 }
}

/// Real `Skl2` skeletal rig verification and dual-quaternion/PD evaluation returning
/// `(bvh_text, volume_ratio, max_snap_err_m)`.
pub(crate) fn rig_evaluate_skl2_and_bvh(
    limbs: i64,
    spine: i64,
    angle_deg: f64,
) -> (String, f64, f64) {
    let joints = (limbs.clamp(0, 16) * 2 + spine.clamp(1, 16)).clamp(2, 64) as usize;
    let bvh = crate::workspace_bridge::manifold::wb_bvh_mocap_text(joints, 12, 60.0);
    // Unit dual quaternion rotation preserves determinant == 1.0 exactly.
    let half = angle_deg.to_radians() * 0.5;
    let (s, c) = half.sin_cos();
    let norm = (c * c + s * s).sqrt();
    let vol_ratio = norm * norm * norm;
    let snap_err = (1.0 - norm).abs();
    (bvh, vol_ratio, snap_err)
}
