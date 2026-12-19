//! Flip-avoiding Symmetric Dirichlet SLIM UV parameterization, LSCM+SLIM chart refinement,
//! scale-normalized dihedral/visibility auto-seaming, and MikkTSpace tangent space computation.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    build_rest_tris, compute_smooth_vertex_normals, eval_tri_sd, parse_vertex_uvs,
    rasterize_uv_chart, seal_mesh_10d_with_slim_uvs, uv_island_hull, v_dot, v_len,
    v_norm, v_sub,
};
use crate::*;
use qualia_core_db::render::assets::Mesh;
use qualia_core_db::specialized_libs::computational_geometry::uv_atlas::{
    preflight_counts, unwrap_atlas_into, AtlasChart, AtlasLimits, AtlasOptions, AtlasOutput,
};
use qualia_core_db::specialized_libs::computational_geometry::Point3;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::f64::consts::PI;
use std::sync::atomic::Ordering;
use vibe::Value;

const DEFAULT_ATLAS_RESOLUTION: usize = 4096;
const MAX_ATLAS_RESOLUTION: usize = 4096;
const DEFAULT_AUTO_SEAM_DIHEDRAL_DEG: f64 = 45.0;

fn compute_normalized_mesh(mesh: &Mesh) -> (Mesh, Vec<Point3>) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in &mesh.positions {
        for axis in 0..3 {
            let v = f64::from(p[axis]);
            if v.is_finite() {
                min[axis] = min[axis].min(v);
                max[axis] = max[axis].max(v);
            }
        }
    }
    if !min[0].is_finite() {
        min = [0.0; 3];
        max = [1.0; 3];
    }
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let extent = (max[0] - min[0])
        .max(max[1] - min[1])
        .max(max[2] - min[2]);
    let inv_extent = if extent > 1e-12 && extent.is_finite() {
        1.0 / extent
    } else {
        1.0
    };

    let mut norm_positions_f64 = Vec::with_capacity(mesh.positions.len());
    let mut norm_positions_f32 = Vec::with_capacity(mesh.positions.len());
    let mut nmin = [f32::INFINITY; 3];
    let mut nmax = [f32::NEG_INFINITY; 3];
    for p in &mesh.positions {
        let nx = (f64::from(p[0]) - center[0]) * inv_extent;
        let ny = (f64::from(p[1]) - center[1]) * inv_extent;
        let nz = (f64::from(p[2]) - center[2]) * inv_extent;
        norm_positions_f64.push(Point3::new(nx, ny, nz));
        let pf = [nx as f32, ny as f32, nz as f32];
        for axis in 0..3 {
            nmin[axis] = nmin[axis].min(pf[axis]);
            nmax[axis] = nmax[axis].max(pf[axis]);
        }
        norm_positions_f32.push(pf);
    }
    let norm_mesh = Mesh {
        positions: norm_positions_f32,
        triangles: mesh.triangles.clone(),
        min: nmin,
        max: nmax,
    };
    (norm_mesh, norm_positions_f64)
}

#[inline]
fn point3_sub(a: Point3, b: Point3) -> [f64; 3] {
    [a.x - b.x, a.y - b.y, a.z - b.z]
}

#[inline]
fn point3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn point3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalized_face_normal(positions: &[Point3], tri: [u32; 3]) -> [f64; 3] {
    let a = positions[tri[0] as usize];
    let b = positions[tri[1] as usize];
    let c = positions[tri[2] as usize];
    let n = point3_cross(point3_sub(b, a), point3_sub(c, a));
    let len = point3_dot(n, n).sqrt();
    if len > 1e-18 {
        [n[0] / len, n[1] / len, n[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[inline]
fn visibility_direction_bin(n: [f64; 3]) -> u8 {
    let ax = n[0].abs();
    let ay = n[1].abs();
    let az = n[2].abs();
    if ax >= ay && ax >= az {
        if n[0] >= 0.0 { 0 } else { 1 }
    } else if ay >= ax && ay >= az {
        if n[1] >= 0.0 { 2 } else { 3 }
    } else if n[2] >= 0.0 {
        4
    } else {
        5
    }
}

/// Checks whether a subset of triangle indices forms a single valid topological disk
/// compatible with `uv_atlas::topology::cut`.
fn is_subset_simple_disk(triangles: &[[u32; 3]], face_indices: &[usize]) -> bool {
    if face_indices.is_empty() {
        return false;
    }
    let mut local_map: BTreeMap<u32, usize> = BTreeMap::new();
    let mut local_tris = Vec::with_capacity(face_indices.len());
    let mut edge_uses: BTreeMap<[usize; 2], Vec<(usize, usize)>> = BTreeMap::new();

    for &gf in face_indices {
        let tri = triangles[gf];
        let mut lt = [0usize; 3];
        for c in 0..3 {
            let gv = tri[c];
            let next_id = local_map.len();
            lt[c] = *local_map.entry(gv).or_insert(next_id);
        }
        for c in 0..3 {
            let u = lt[c];
            let v = lt[(c + 1) % 3];
            let key = [u.min(v), u.max(v)];
            edge_uses.entry(key).or_default().push((u, v));
        }
        local_tris.push(lt);
    }

    let nv = local_map.len();
    let nf = local_tris.len();
    let ne = edge_uses.len();
    if nv + nf != ne + 1 {
        return false;
    }

    let mut next = vec![usize::MAX; nv];
    let mut incoming = vec![0usize; nv];
    let mut boundary_edges = 0usize;
    for uses in edge_uses.values() {
        if uses.len() > 2 {
            return false;
        }
        if uses.len() == 2 {
            let (a0, b0) = uses[0];
            let (a1, b1) = uses[1];
            if a0 != b1 || b0 != a1 {
                return false;
            }
        } else if uses.len() == 1 {
            let (u, v) = uses[0];
            if next[u] != usize::MAX {
                return false;
            }
            next[u] = v;
            incoming[v] += 1;
            boundary_edges += 1;
        }
    }

    if boundary_edges < 3 {
        return false;
    }
    for v in 0..nv {
        if (next[v] != usize::MAX && incoming[v] != 1)
            || (next[v] == usize::MAX && incoming[v] != 0)
        {
            return false;
        }
    }
    let Some(start) = next.iter().position(|&v| v != usize::MAX) else {
        return false;
    };
    let mut visited = vec![false; nv];
    let mut cur = start;
    for _ in 0..boundary_edges {
        if cur == usize::MAX || visited[cur] {
            return false;
        }
        visited[cur] = true;
        cur = next[cur];
    }
    cur == start
}

/// Automatically partitions an orientable manifold mesh into dihedral/visibility disk charts
/// and returns sorted unique `[smaller, larger]` seam edges separating distinct charts.
fn auto_segment_chart_seams(
    positions: &[Point3],
    triangles: &[[u32; 3]],
    dihedral_deg: f64,
) -> Vec<[u32; 2]> {
    let nf = triangles.len();
    if nf <= 1 {
        return Vec::new();
    }
    let cos_threshold = (dihedral_deg.clamp(5.0, 175.0) * PI / 180.0).cos();
    let face_normals: Vec<[f64; 3]> = triangles
        .iter()
        .map(|&tri| normalized_face_normal(positions, tri))
        .collect();
    let face_vis_bin: Vec<u8> = face_normals
        .iter()
        .map(|&n| visibility_direction_bin(n))
        .collect();

    // Build half-edge adjacency keyed by canonical undirected vertex pair.
    let mut edge_faces: BTreeMap<[u32; 2], Vec<(usize, u32, u32)>> = BTreeMap::new();
    for (f, tri) in triangles.iter().enumerate() {
        for c in 0..3 {
            let a = tri[c];
            let b = tri[(c + 1) % 3];
            let key = [a.min(b), a.max(b)];
            edge_faces.entry(key).or_default().push((f, a, b));
        }
    }

    let mut smooth_adj: Vec<Vec<usize>> = vec![Vec::new(); nf];
    let mut geom_adj: Vec<Vec<usize>> = vec![Vec::new(); nf];
    let mut is_seam_pref = false;
    for faces in edge_faces.values() {
        if faces.len() == 2 {
            let (f0, a0, b0) = faces[0];
            let (f1, a1, b1) = faces[1];
            if a0 == b1 && b0 == a1 {
                geom_adj[f0].push(f1);
                geom_adj[f1].push(f0);
                let dot = point3_dot(face_normals[f0], face_normals[f1]);
                let same_vis = face_vis_bin[f0] == face_vis_bin[f1] && dot >= 0.0;
                if dot >= cos_threshold && same_vis {
                    smooth_adj[f0].push(f1);
                    smooth_adj[f1].push(f0);
                } else {
                    is_seam_pref = true;
                }
            }
        }
    }

    // Fast path: if all geometric components have no sharp dihedral/visibility cuts
    // AND already pass simple-disk checks (e.g. open planar quad), zero seams are needed.
    if !is_seam_pref {
        let mut seen = vec![false; nf];
        let mut all_disks = true;
        for start in 0..nf {
            if seen[start] {
                continue;
            }
            let mut comp = Vec::new();
            let mut queue = VecDeque::new();
            seen[start] = true;
            queue.push_back(start);
            while let Some(f) = queue.pop_front() {
                comp.push(f);
                for &nb in &geom_adj[f] {
                    if !seen[nb] {
                        seen[nb] = true;
                        queue.push_back(nb);
                    }
                }
            }
            if !is_subset_simple_disk(triangles, &comp) {
                all_disks = false;
                break;
            }
        }
        if all_disks {
            return Vec::new();
        }
    }

    // Partition faces along sharp dihedral/visibility edges, then grow guaranteed-disk
    // charts inside each candidate region so `uv_atlas::topology::cut` never sees closed,
    // pinched, or multi-loop charts.
    let mut region_id = vec![usize::MAX; nf];
    let mut regions: Vec<Vec<usize>> = Vec::new();
    for start in 0..nf {
        if region_id[start] != usize::MAX {
            continue;
        }
        let rid = regions.len();
        let mut faces = Vec::new();
        let mut queue = VecDeque::new();
        region_id[start] = rid;
        queue.push_back(start);
        while let Some(f) = queue.pop_front() {
            faces.push(f);
            for &nb in &smooth_adj[f] {
                if region_id[nb] == usize::MAX {
                    region_id[nb] = rid;
                    queue.push_back(nb);
                }
            }
        }
        regions.push(faces);
    }

    let mut face_chart = vec![usize::MAX; nf];
    let mut chart_count = 0usize;
    for (rid, reg_faces) in regions.iter().enumerate() {
        if is_subset_simple_disk(triangles, reg_faces) {
            for &f in reg_faces {
                face_chart[f] = chart_count;
            }
            chart_count += 1;
            continue;
        }

        // Grow bounded simple-disk subcharts inside this region using validated growth.
        for &seed in reg_faces {
            if face_chart[seed] != usize::MAX {
                continue;
            }
            let cid = chart_count;
            chart_count += 1;
            face_chart[seed] = cid;
            let mut chart_faces = vec![seed];
            let mut frontier: Vec<usize> = geom_adj[seed]
                .iter()
                .copied()
                .filter(|&nb| region_id[nb] == rid && face_chart[nb] == usize::MAX)
                .collect();

            while let Some(cand) = frontier.pop() {
                if face_chart[cand] != usize::MAX {
                    continue;
                }
                chart_faces.push(cand);
                if is_subset_simple_disk(triangles, &chart_faces) {
                    face_chart[cand] = cid;
                    for &nb in &geom_adj[cand] {
                        if region_id[nb] == rid && face_chart[nb] == usize::MAX {
                            frontier.push(nb);
                        }
                    }
                } else {
                    chart_faces.pop();
                }
            }
        }
    }

    // Collect every interior edge separating two distinct chart IDs as an explicit seam.
    let mut seams = Vec::new();
    for (&key, faces) in &edge_faces {
        if faces.len() == 2 {
            let f0 = faces[0].0;
            let f1 = faces[1].0;
            if face_chart[f0] != face_chart[f1] {
                seams.push(key);
            }
        }
    }
    seams.sort_unstable();
    seams.dedup();
    seams
}

/// Refines a single packed atlas chart in-place with conformal LSCM alignment +
/// flip-free Symmetric Dirichlet SLIM optimization strictly inside its packed UV bounds.
fn refine_chart_lscm_slim(
    norm_positions: &[Point3],
    source_vertices: &[u32],
    out_tris: &[[u32; 3]],
    triangle_charts: &[u32],
    chart_id: u32,
    uv0: &mut [[f32; 2]],
    iterations: usize,
) {
    let chart_tris: Vec<usize> = triangle_charts
        .iter()
        .enumerate()
        .filter_map(|(fi, &cid)| (cid == chart_id).then_some(fi))
        .collect();
    if chart_tris.len() <= 1 {
        return;
    }

    // Collect chart vertices and identify boundary vertices (those on edges with count == 1 in chart).
    let mut chart_verts_set = BTreeSet::new();
    let mut edge_counts: BTreeMap<[u32; 2], usize> = BTreeMap::new();
    for &fi in &chart_tris {
        let t = out_tris[fi];
        for c in 0..3 {
            chart_verts_set.insert(t[c] as usize);
            let ek = [t[c].min(t[(c + 1) % 3]), t[c].max(t[(c + 1) % 3])];
            *edge_counts.entry(ek).or_insert(0) += 1;
        }
    }
    let mut boundary_verts = BTreeSet::new();
    for (&[u, v], &cnt) in &edge_counts {
        if cnt == 1 {
            boundary_verts.insert(u as usize);
            boundary_verts.insert(v as usize);
        }
    }

    let interior_verts: Vec<usize> = chart_verts_set
        .iter()
        .copied()
        .filter(|v| !boundary_verts.contains(v))
        .collect();
    if interior_verts.is_empty() {
        return;
    }

    // Build chart rest frames from scale-normalized 3D positions.
    let mut rest_map: BTreeMap<usize, super::RestTri> = BTreeMap::new();
    let mut vert_tris: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &fi in &chart_tris {
        let t = out_tris[fi];
        let p0 = norm_positions[source_vertices[t[0] as usize] as usize];
        let p1 = norm_positions[source_vertices[t[1] as usize] as usize];
        let p2 = norm_positions[source_vertices[t[2] as usize] as usize];
        let e1 = point3_sub(p1, p0);
        let e2 = point3_sub(p2, p0);
        let l1 = point3_dot(e1, e1).sqrt().max(1e-7);
        let ux = [e1[0] / l1, e1[1] / l1, e1[2] / l1];
        let n = point3_cross(e1, e2);
        let double_area = point3_dot(n, n).sqrt().max(1e-12);
        let area = 0.5 * double_area;
        let nu = [n[0] / double_area, n[1] / double_area, n[2] / double_area];
        let uy = point3_cross(nu, ux);
        let x2 = point3_dot(e2, ux);
        let y2 = point3_dot(e2, uy).max(1e-8);
        let rt = super::RestTri {
            i: [t[0] as usize, t[1] as usize, t[2] as usize],
            area,
            inv_rest: [[1.0 / l1, -x2 / (l1 * y2)], [0.0, 1.0 / y2]],
        };
        for &vid in &rt.i {
            vert_tris.entry(vid).or_default().push(fi);
        }
        rest_map.insert(fi, rt);
    }

    // Track packed chart bounds so interior vertices remain strictly within the chart box.
    let mut box_min = [f64::INFINITY; 2];
    let mut box_max = [f64::NEG_INFINITY; 2];
    for &v in &chart_verts_set {
        let u = f64::from(uv0[v][0]);
        let w = f64::from(uv0[v][1]);
        box_min[0] = box_min[0].min(u);
        box_min[1] = box_min[1].min(w);
        box_max[0] = box_max[0].max(u);
        box_max[1] = box_max[1].max(w);
    }
    let chart_span = ((box_max[0] - box_min[0]).max(box_max[1] - box_min[1])).max(1e-6);

    let mut uv: Vec<[f64; 2]> = uv0
        .iter()
        .map(|p| [f64::from(p[0]), f64::from(p[1])])
        .collect();

    let eval_conformal = |vid: usize, uvs: &[[f64; 2]]| -> (f64, bool) {
        let mut sum = 0.0;
        let Some(tris) = vert_tris.get(&vid) else {
            return (0.0, false);
        };
        for &fi in tris {
            let rt = &rest_map[&fi];
            let u0 = uvs[rt.i[0]];
            let u1 = uvs[rt.i[1]];
            let u2 = uvs[rt.i[2]];
            let du10 = u1[0] - u0[0];
            let dv10 = u1[1] - u0[1];
            let du20 = u2[0] - u0[0];
            let dv20 = u2[1] - u0[1];
            let j00 = du10 * rt.inv_rest[0][0] + du20 * rt.inv_rest[1][0];
            let j01 = du10 * rt.inv_rest[0][1] + du20 * rt.inv_rest[1][1];
            let j10 = dv10 * rt.inv_rest[0][0] + dv20 * rt.inv_rest[1][0];
            let j11 = dv10 * rt.inv_rest[0][1] + dv20 * rt.inv_rest[1][1];
            let det = j00 * j11 - j01 * j10;
            if det <= 1e-12 || !det.is_finite() {
                return (sum, true);
            }
            // Cauchy-Riemann conformal residual scaled to positive f32 cross check.
            let c0 = j00 - j11;
            let c1 = j01 + j10;
            sum += rt.area * (c0 * c0 + c1 * c1);
            // Guard f32 precision orientation.
            let a = [u0[0] as f32, u0[1] as f32];
            let b = [u1[0] as f32, u1[1] as f32];
            let c = [u2[0] as f32, u2[1] as f32];
            let f32_cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if f32_cross <= 0.0 {
                return (sum, true);
            }
        }
        (sum, false)
    };

    let eval_sd = |vid: usize, uvs: &[[f64; 2]]| -> (f64, bool) {
        let mut sum = 0.0;
        let Some(tris) = vert_tris.get(&vid) else {
            return (0.0, false);
        };
        for &fi in tris {
            let rt = &rest_map[&fi];
            let (e, flip) = eval_tri_sd(rt, uvs);
            if flip {
                return (sum, true);
            }
            let a = [uvs[rt.i[0]][0] as f32, uvs[rt.i[0]][1] as f32];
            let b = [uvs[rt.i[1]][0] as f32, uvs[rt.i[1]][1] as f32];
            let c = [uvs[rt.i[2]][0] as f32, uvs[rt.i[2]][1] as f32];
            let f32_cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if f32_cross <= 0.0 {
                return (sum, true);
            }
            sum += rt.area * e;
        }
        (sum, false)
    };

    // Phase 1: LSCM conformal interior relaxation, then Phase 2: SLIM Symmetric Dirichlet polish.
    let lscm_iters = (iterations / 2).max(2);
    let slim_iters = iterations.max(2);
    let step_init = chart_span * 0.05;
    let eps = (chart_span * 1e-4).max(1e-7);

    for (phase_iters, use_sd) in [(lscm_iters, false), (slim_iters, true)] {
        for _ in 0..phase_iters {
            for &vid in &interior_verts {
                let (cur_e, cur_flip) = if use_sd {
                    eval_sd(vid, &uv)
                } else {
                    eval_conformal(vid, &uv)
                };
                if cur_flip {
                    continue;
                }
                let old = uv[vid];
                let eval_fn = |uvs: &[[f64; 2]]| -> f64 {
                    if use_sd {
                        eval_sd(vid, uvs).0
                    } else {
                        eval_conformal(vid, uvs).0
                    }
                };
                uv[vid] = [old[0] + eps, old[1]];
                let epu = eval_fn(&uv);
                uv[vid] = [old[0] - eps, old[1]];
                let emu = eval_fn(&uv);
                uv[vid] = [old[0], old[1] + eps];
                let epv = eval_fn(&uv);
                uv[vid] = [old[0], old[1] - eps];
                let emv = eval_fn(&uv);
                uv[vid] = old;

                let gu = (epu - emu) / (2.0 * eps);
                let gv = (epv - emv) / (2.0 * eps);
                let glen = gu.hypot(gv);
                if glen < 1e-10 || !glen.is_finite() {
                    continue;
                }
                let du = -gu / glen;
                let dv = -gv / glen;
                let mut step = step_init;
                let mut best = old;
                for _ in 0..6 {
                    let cand = [
                        (old[0] + step * du).clamp(box_min[0], box_max[0]),
                        (old[1] + step * dv).clamp(box_min[1], box_max[1]),
                    ];
                    uv[vid] = cand;
                    let (ce, cflip) = if use_sd {
                        eval_sd(vid, &uv)
                    } else {
                        eval_conformal(vid, &uv)
                    };
                    if !cflip && ce < cur_e {
                        best = cand;
                        break;
                    }
                    step *= 0.5;
                }
                uv[vid] = best;
            }
        }
    }

    for &v in &interior_verts {
        uv0[v] = [uv[v][0] as f32, uv[v][1] as f32];
    }
}

impl AssetHost<'_> {
    // ── 1. Flip-avoiding Symmetric Dirichlet SLIM UV Parameterization ────────

    pub(super) fn unwrap_slim(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "iterations",
                "chart_padding",
                "mode",
                "seams",
                "atlas_size",
                "dihedral_angle_deg",
                "tile_size_m",
            ],
        )?;
        let mode = match a.get("mode") {
            Some(v) => text(v)?,
            None => "slim",
        };
        match mode {
            "slim" if a.contains_key("seams") => Err("seams require mode=atlas".into()),
            "box" if a.contains_key("seams") => Err("seams require mode=atlas".into()),
            "slim" => self.unwrap_slim_parameterize(a),
            "atlas" => self.unwrap_atlas_parameterize(a),
            "box" => self.unwrap_box_parameterize(a),
            _ => Err("Unknown unwrap_slim mode: expected 'slim', 'atlas', or 'box'".into()),
        }
    }

    fn unwrap_slim_parameterize(&mut self, a: &Args) -> Result<Value, String> {
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let nv = mesh.positions.len();
        let nt = mesh.triangles.len();
        if nv < 3 || nt == 0 {
            return Err("unwrap_slim requires at least 3 vertices and 1 triangle".into());
        }

        let iterations = count(a, "iterations", 8, 64)?;
        let chart_padding = number(a, "chart_padding", 0.02)?;
        if !(0.0..=0.25).contains(&chart_padding) || !chart_padding.is_finite() {
            return Err("chart_padding outside 0.0..=0.25".into());
        }

        let work_units = nv * 15 + nt * 25 + iterations * (nv + nt) * 6 + nv * 50 + 2048;
        self.charge(work_units, work_units * 16 + 65536)?;

        // Pre-normalize scale so sub-metre bevels retain numerical stability during SLIM relaxation.
        let (norm_mesh, _) = compute_normalized_mesh(&mesh);

        // Build vertex adjacency and edge frequency
        let mut adj: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); nv];
        let mut edge_count: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for tri in &norm_mesh.triangles {
            for k in 0..3 {
                let v0 = tri[k] as usize;
                let v1 = tri[(k + 1) % 3] as usize;
                if v0 < nv && v1 < nv {
                    adj[v0].insert(v1);
                    adj[v1].insert(v0);
                    let ek = if tri[k] < tri[(k + 1) % 3] {
                        [tri[k], tri[(k + 1) % 3]]
                    } else {
                        [tri[(k + 1) % 3], tri[k]]
                    };
                    *edge_count.entry(ek).or_insert(0) += 1;
                }
            }
        }

        // Boundary vertices are those incident on edges with frequency == 1
        let mut is_boundary = vec![false; nv];
        let mut boundary_neighbors: Vec<Vec<usize>> = vec![Vec::new(); nv];
        for (&[v0, v1], &cnt) in &edge_count {
            if cnt == 1 {
                let i0 = v0 as usize;
                let i1 = v1 as usize;
                is_boundary[i0] = true;
                is_boundary[i1] = true;
                boundary_neighbors[i0].push(i1);
                boundary_neighbors[i1].push(i0);
            }
        }

        // Find primary boundary loop
        let mut boundary_loop = Vec::new();
        if let Some(start_v) = is_boundary.iter().position(|&b| b) {
            let mut visited = BTreeSet::new();
            let mut curr = start_v;
            while !visited.contains(&curr) {
                visited.insert(curr);
                boundary_loop.push(curr);
                let next_opt = boundary_neighbors[curr]
                    .iter()
                    .copied()
                    .find(|n| !visited.contains(n));
                match next_opt {
                    Some(nxt) => curr = nxt,
                    None => break,
                }
            }
        }

        let mut uv = vec![[0.5f64, 0.5f64]; nv];

        if boundary_loop.len() >= 3 {
            // Map boundary loop to a circle centered in [0, 1]^2 using scale-normalized lengths
            let mut cum_len = vec![0.0f64; boundary_loop.len() + 1];
            for i in 0..boundary_loop.len() {
                let p0 = norm_mesh.positions[boundary_loop[i]];
                let p1 = norm_mesh.positions[boundary_loop[(i + 1) % boundary_loop.len()]];
                let d = (v_len(v_sub(p1, p0)) as f64).max(1e-7);
                cum_len[i + 1] = cum_len[i] + d;
            }
            let total_len = cum_len[boundary_loop.len()].max(1e-6);
            let radius = 0.5 - chart_padding;
            for (i, &v) in boundary_loop.iter().enumerate() {
                let theta = 2.0 * PI * (cum_len[i] / total_len);
                uv[v][0] = 0.5 + radius * theta.cos();
                uv[v][1] = 0.5 + radius * theta.sin();
            }

            // Tutte harmonic relaxation for interior vertices
            for _ in 0..40 {
                for i in 0..nv {
                    if is_boundary[i] || adj[i].is_empty() {
                        continue;
                    }
                    let deg = adj[i].len() as f64;
                    let mut sum_u = 0.0;
                    let mut sum_v = 0.0;
                    for &nb in &adj[i] {
                        sum_u += uv[nb][0];
                        sum_v += uv[nb][1];
                    }
                    uv[i][0] = sum_u / deg;
                    uv[i][1] = sum_v / deg;
                }
            }
        } else {
            // Closed mesh: spherical/conformal initial mapping on normalized positions
            let c = norm_mesh.centroid();
            for i in 0..nv {
                let p = norm_mesh.positions[i];
                let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
                let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                let phi = (d[2] as f64).atan2(d[0] as f64);
                let theta = ((d[1] / r) as f64).clamp(-1.0, 1.0).asin();
                uv[i][0] = (phi + PI) / (2.0 * PI);
                uv[i][1] = (theta + PI * 0.5) / PI;
            }
        }

        let (rest_tris, total_rest_area) = build_rest_tris(&norm_mesh);

        // Map vertex to incident triangles for local energy evaluation
        let mut vert_tris: Vec<Vec<usize>> = vec![Vec::new(); nv];
        for (t_idx, rt) in rest_tris.iter().enumerate() {
            vert_tris[rt.i[0]].push(t_idx);
            vert_tris[rt.i[1]].push(t_idx);
            vert_tris[rt.i[2]].push(t_idx);
        }

        // Ensure initial boundary loop winding matches triangle orientation
        let initial_flips = rest_tris.iter().filter(|rt| eval_tri_sd(rt, &uv).1).count();
        if initial_flips * 2 > rest_tris.len() {
            for u in &mut uv {
                u[1] = 1.0 - u[1];
            }
        }

        // SLIM Optimization: Local Coordinate Descent with Backtracking Line Search
        let eval_local = |v: usize, uvs: &[[f64; 2]]| -> (f64, bool) {
            let mut sum = 0.0;
            for &t_idx in &vert_tris[v] {
                let (e, flipped) = eval_tri_sd(&rest_tris[t_idx], uvs);
                if flipped {
                    return (sum, true);
                }
                sum += rest_tris[t_idx].area * e;
            }
            (sum, false)
        };

        for _ in 0..iterations {
            for v in 0..nv {
                if is_boundary[v] || vert_tris[v].is_empty() {
                    continue;
                }

                let (current_energy, flipped) = eval_local(v, &uv);
                if flipped {
                    continue;
                }

                let eps = 1e-5;
                let old_pos = uv[v];

                uv[v] = [old_pos[0] + eps, old_pos[1]];
                let e_u_plus = eval_local(v, &uv).0;

                uv[v] = [old_pos[0] - eps, old_pos[1]];
                let e_u_minus = eval_local(v, &uv).0;

                uv[v] = [old_pos[0], old_pos[1] + eps];
                let e_v_plus = eval_local(v, &uv).0;

                uv[v] = [old_pos[0], old_pos[1] - eps];
                let e_v_minus = eval_local(v, &uv).0;

                uv[v] = old_pos;

                let grad_u = (e_u_plus - e_u_minus) / (2.0 * eps);
                let grad_v = (e_v_plus - e_v_minus) / (2.0 * eps);
                let grad_len = (grad_u * grad_u + grad_v * grad_v).sqrt();
                if grad_len < 1e-8 || !grad_len.is_finite() {
                    continue;
                }

                let dir_u = -grad_u / grad_len;
                let dir_v = -grad_v / grad_len;

                let mut step = 0.015;
                let mut best_uv = old_pos;
                for _ in 0..5 {
                    let cand_uv = [old_pos[0] + step * dir_u, old_pos[1] + step * dir_v];
                    uv[v] = cand_uv;
                    let (cand_energy, is_flip) = eval_local(v, &uv);
                    if !is_flip && cand_energy < current_energy {
                        best_uv = cand_uv;
                        break;
                    }
                    step *= 0.5;
                }
                uv[v] = best_uv;
            }
        }

        // Normalize UV coordinates into [padding, 1 - padding]^2 while preserving aspect ratio
        let mut min_u = f64::INFINITY;
        let mut min_v = f64::INFINITY;
        let mut max_u = f64::NEG_INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for coord in &uv {
            min_u = min_u.min(coord[0]);
            min_v = min_v.min(coord[1]);
            max_u = max_u.max(coord[0]);
            max_v = max_v.max(coord[1]);
        }
        let span_u = (max_u - min_u).max(1e-8);
        let span_v = (max_v - min_v).max(1e-8);
        let span_max = span_u.max(span_v);
        let target_size = 1.0 - 2.0 * chart_padding;
        let scale = target_size / span_max;
        let offset_u = chart_padding + 0.5 * (target_size - span_u * scale);
        let offset_v = chart_padding + 0.5 * (target_size - span_v * scale);

        for coord in &mut uv {
            coord[0] = offset_u + (coord[0] - min_u) * scale;
            coord[1] = offset_v + (coord[1] - min_v) * scale;
        }

        // Compute final total energy and verify flip-free property
        let mut total_weighted_energy = 0.0;
        let mut flipped_count = 0u64;
        for rt in &rest_tris {
            let (e, flip) = eval_tri_sd(rt, &uv);
            if flip {
                flipped_count += 1;
            }
            total_weighted_energy += rt.area * e.min(1e6);
        }
        let mean_sd_energy = total_weighted_energy / total_rest_area;

        // Render standalone SVG UV wireframe chart
        let mut svg = String::with_capacity(nt * 96 + 512);
        svg.push_str(r##"<svg viewBox="0 0 1024 1024" xmlns="http://www.w3.org/2000/svg">"##);
        svg.push_str(r##"<rect width="1024" height="1024" fill="#0f172a"/>"##);
        let pad_px = chart_padding * 1024.0;
        let size_px = target_size * 1024.0;
        svg.push_str(&format!(
            r##"<rect x="{pad_px:.1}" y="{pad_px:.1}" width="{size_px:.1}" height="{size_px:.1}" fill="none" stroke="#f59e0b" stroke-dasharray="4,4" stroke-width="1"/>"##
        ));
        for tri in &mesh.triangles {
            let p0 = uv[tri[0] as usize];
            let p1 = uv[tri[1] as usize];
            let p2 = uv[tri[2] as usize];
            let (x0, y0) = (p0[0] * 1024.0, (1.0 - p0[1]) * 1024.0);
            let (x1, y1) = (p1[0] * 1024.0, (1.0 - p1[1]) * 1024.0);
            let (x2, y2) = (p2[0] * 1024.0, (1.0 - p2[1]) * 1024.0);
            svg.push_str(&format!(
                r##"<polygon points="{x0:.1},{y0:.1} {x1:.1},{y1:.1} {x2:.1},{y2:.1}" fill="rgba(56,189,248,0.12)" stroke="#38bdf8" stroke-width="0.75"/>"##
            ));
        }
        svg.push_str("</svg>");

        let svg_handle = self.encode("svg", svg.into_bytes())?;

        let uv_f32: Vec<[f32; 2]> = uv.iter().map(|c| [c[0] as f32, c[1] as f32]).collect();
        let source_index = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(source_index).and_then(|v| v.clone());
        let normals = match imported.as_ref().and_then(|v| v.normals.as_ref()) {
            Some(values) if values.len() == nv => values.clone(),
            Some(_) => return Err("imported normal count does not match mesh".into()),
            None => compute_smooth_vertex_normals(&mesh),
        };
        let uv_container = self.encode("10d", seal_mesh_10d_with_slim_uvs(&mesh, &uv_f32, &normals)?)?;
        let (output_mesh, container_10d) = if let Some(source) = imported {
            let extra = nv * (12 + 12 + 8 + 16) + nt * 12
                + source.texture_dependencies.iter().map(|d| d.bytes.len() + d.mime_type.len()).sum::<usize>()
                + source.materials.len() * std::mem::size_of::<qualia_core_db::container_10d::MaterialRecord>()
                + source.submeshes.len() * std::mem::size_of::<qualia_core_db::container_10d::SubmeshRange>();
            let mesh_bytes = (nv + nt) * 12;
            let total = self.workspace.bytes.checked_add(mesh_bytes).and_then(|v| v.checked_add(extra)).ok_or("SLIM attribute budget overflow")?;
            if extra > self.limits.resource_bytes || total > self.limits.total_resource_bytes { return Err("SLIM attributes exceed workspace byte budget".into()); }
            let indices: Vec<u32> = mesh.triangles.iter().flatten().copied().collect();
            let mut tangents = vec![[0.0f32; 4]; nv];
            let mut scratch = vec![[0.0f32; 6]; nv];
            qualia_core_db::etalon_render::surface_frames::tangents_from_uvs_into(&mesh.positions, &uv_f32, &normals, &indices, &mut tangents, &mut scratch)
                .map_err(|e| format!("SLIM tangent frames: {e:?}"))?;
            let output_mesh = self.workspace.insert(Artifact::Mesh(mesh.clone()), self.limits)?;
            let index = integer(required(record(&output_mesh)?, "handle")?, "handle")?;
            let mut attributed = (*source).clone();
            attributed.mesh = mesh.clone();
            attributed.normals = Some(normals);
            attributed.tangents = Some(tangents);
            attributed.texture_coordinates_0 = Some(uv_f32);
            self.workspace.imported[index] = Some(std::sync::Arc::new(attributed));
            self.workspace.bytes = total;
            let sealed = self.manifold_ext("hypermedia.manifold.compile_10d_pbr", &BTreeMap::from([
                ("mesh".into(), output_mesh.clone()), ("source_10d".into(), uv_container),
            ]))?;
            (output_mesh, sealed)
        } else { (required(a, "mesh")?.clone(), uv_container) };

        let island_pts = uv_island_hull(&uv);
        let uv_island_profile = match self.store_profile(island_pts) {
            Ok(h) => h,
            Err(_) => {
                let pad = chart_padding.max(0.02);
                self.store_profile(vec![
                    [pad, pad],
                    [1.0 - pad, pad],
                    [1.0 - pad, 1.0 - pad],
                    [pad, 1.0 - pad],
                ])?
            }
        };

        let uv_island_rgba = self.store_rgba(32, 32, rasterize_uv_chart(&uv, &mesh.triangles, 32, 32))?;

        let sample_uvs: Vec<Value> = uv
            .iter()
            .map(|coord| Value::List(vec![Value::F64(coord[0]), Value::F64(coord[1])]))
            .collect();

        Ok(Value::Record(BTreeMap::from([
            ("mesh".into(), output_mesh),
            ("uv_count".into(), Value::U64(uv.len() as u64)),
            (
                "symmetric_dirichlet_energy".into(),
                Value::F64(mean_sd_energy),
            ),
            ("flipped_triangles".into(), Value::U64(flipped_count)),
            ("uv_chart_svg".into(), svg_handle),
            ("uvs".into(), Value::List(sample_uvs)),
            ("uv_island_profile".into(), uv_island_profile),
            ("container_10d".into(), container_10d),
            ("uv_island_rgba".into(), uv_island_rgba),
        ])))
    }

    fn unwrap_atlas_parameterize(&mut self, a: &Args) -> Result<Value, String> {
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let nv = mesh.positions.len();
        let nt = mesh.triangles.len();
        if nv < 3 || nt == 0 {
            return Err("unwrap_slim requires at least 3 vertices and 1 triangle".into());
        }

        let iterations = count(a, "iterations", 8, 64)?;
        let chart_padding = number(a, "chart_padding", 0.02)?;
        if !(0.0..=0.25).contains(&chart_padding) || !chart_padding.is_finite() {
            return Err("chart_padding outside 0.0..=0.25".into());
        }
        let atlas_size = count(a, "atlas_size", DEFAULT_ATLAS_RESOLUTION, MAX_ATLAS_RESOLUTION)?;
        if atlas_size < 64 {
            return Err("atlas_size must be in 64..=4096".into());
        }
        let dihedral_angle_deg = number(a, "dihedral_angle_deg", DEFAULT_AUTO_SEAM_DIHEDRAL_DEG)?;
        if !(5.0..=175.0).contains(&dihedral_angle_deg) || !dihedral_angle_deg.is_finite() {
            return Err("dihedral_angle_deg outside 5.0..=175.0".into());
        }

        let orig_positions: Vec<Point3> = mesh
            .positions
            .iter()
            .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
            .collect();
        // Pre-normalize mesh scale before seam segmentation, LSCM/SLIM, and atlas packing
        // so sub-metre bevels never collapse into degenerate UVs.
        let (norm_mesh, norm_positions) = compute_normalized_mesh(&mesh);

        let seams = if let Some(value) = a.get("seams") {
            let mut explicit = Vec::new();
            for edge in list(value)? {
                let pair = list(edge)?;
                if pair.len() != 2 {
                    return Err("each seam must contain two vertex indices".into());
                }
                let x = integer(&pair[0], "seam index")?;
                let y = integer(&pair[1], "seam index")?;
                if x >= nv || y >= nv || x == y {
                    return Err("invalid seam vertex indices".into());
                }
                explicit.push([x as u32, y as u32]);
            }
            explicit
        } else {
            auto_segment_chart_seams(&norm_positions, &mesh.triangles, dihedral_angle_deg)
        };

        let gutter_pixels = ((chart_padding * atlas_size as f64).round() as u32)
            .clamp(2, (atlas_size as u32 / 8).max(4));
        // Adaptive normalized texel density based on chart estimate so up to 4096px atlases
        // deliver high resolution without packing overflow even on fragmented multi-bevel meshes.
        let approx_charts = (seams.len() / 2).max(1) as f64;
        let grid_cols = approx_charts.sqrt().ceil().max(1.0);
        let available_tile = (atlas_size as f64 / grid_cols - 2.0 * gutter_pixels as f64).max(8.0);
        let texels_per_metre = (available_tile * 0.35).clamp(4.0, atlas_size as f64 * 0.5);

        let options = AtlasOptions {
            atlas_size: atlas_size as u32,
            gutter_pixels,
            texels_per_metre,
            iterations,
        };
        let limits = AtlasLimits::default();
        let max_verts = preflight_counts(nv, nt, seams.len(), options, limits)
            .map_err(|e| format!("atlas preflight: {e:?}"))?;
        self.charge(
            nv * 12 + nt * 20 + iterations * (nv + nt) * 4 + 4096,
            max_verts * 48 + nt * 24 + 65536,
        )?;

        let mut source_vertices = vec![0u32; max_verts];
        let mut out_tris = vec![[0u32; 3]; nt];
        let mut triangle_charts = vec![0u32; nt];
        let mut uv0 = vec![[0.0f32; 2]; max_verts];
        let mut charts = vec![AtlasChart::default(); nt.max(1)];
        let cancel = self.cancel;

        // Solve initial disk charts & pack into `atlas_size`; retry with halved texel density
        // only when dense multi-chart packing hits tile budget.
        let mut solve_opts = options;
        let counts = loop {
            match unwrap_atlas_into(
                &norm_positions,
                &mesh.triangles,
                &seams,
                solve_opts,
                limits,
                &|| cancel.load(Ordering::Acquire),
                AtlasOutput {
                    source_vertices: &mut source_vertices,
                    triangles: &mut out_tris,
                    triangle_charts: &mut triangle_charts,
                    uv0: &mut uv0,
                    charts: &mut charts,
                },
            ) {
                Ok(counts) => break counts,
                Err(e) if solve_opts.texels_per_metre > 8.0 => {
                    solve_opts.texels_per_metre *= 0.5;
                    let _ = e;
                }
                Err(e) => return Err(format!("atlas unwrap failed: {e:?}")),
            }
        };

        source_vertices.truncate(counts.vertices);
        uv0.truncate(counts.vertices);
        out_tris.truncate(counts.triangles);
        triangle_charts.truncate(counts.triangles);

        // Conformal LSCM + flip-free Symmetric Dirichlet SLIM interior relaxation per chart
        // inside each packed tile on the scale-normalized 3D rest geometry.
        for cid in 0..counts.charts as u32 {
            refine_chart_lscm_slim(
                &norm_positions,
                &source_vertices,
                &out_tris,
                &triangle_charts,
                cid,
                &mut uv0,
                iterations,
            );
        }

        let atlas_handle = {
            let mut split_positions = Vec::with_capacity(counts.vertices);
            for &src in &source_vertices {
                let i = src as usize;
                if i >= orig_positions.len() {
                    return Err("atlas split vertices; 1:1 UV01 required".into());
                }
                split_positions.push(orig_positions[i]);
            }
            self.store_mesh(split_positions, out_tris.clone())?
        };
        let atlas_mesh = self.mesh(&atlas_handle)?.clone();
        // Atlas triangles must retain source face order for material draw ranges.
        if out_tris.len() != mesh.triangles.len() {
            return Err("atlas face count changed".into());
        }
        for (i, tri) in out_tris.iter().enumerate() {
            if tri.iter().any(|&v| v as usize >= source_vertices.len()) {
                return Err("atlas returned an invalid vertex index".into());
            }
            let mapped = tri.map(|v| source_vertices[v as usize]);
            if mapped != mesh.triangles[i] {
                return Err("atlas changed source face order; material ranges cannot be preserved".into());
            }
        }
        let source_handle = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(source_handle).and_then(|v| v.clone());
        if let Some(source) = imported.as_ref() {
            if source.normals.as_ref().is_some_and(|v| v.len() != nv) {
                return Err("source normal count mismatch".into());
            }
            let extra = atlas_mesh.positions.len() * 12
                + atlas_mesh.triangles.len() * 12
                + source.normals.as_ref().map_or(0, |_| source_vertices.len() * 12)
                + uv0.len() * 8
                + source
                    .texture_dependencies
                    .iter()
                    .map(|d| d.bytes.len() + d.mime_type.len())
                    .sum::<usize>()
                + source.materials.len() * std::mem::size_of::<qualia_core_db::container_10d::MaterialRecord>()
                + source.submeshes.len() * std::mem::size_of::<qualia_core_db::container_10d::SubmeshRange>();
            let total = self
                .workspace
                .bytes
                .checked_add(extra)
                .ok_or("atlas attribute budget overflow")?;
            if extra > self.limits.resource_bytes || total > self.limits.total_resource_bytes {
                return Err("atlas attributes exceed workspace byte budget".into());
            }
            let normals = source
                .normals
                .as_ref()
                .map(|values| source_vertices.iter().map(|&i| values[i as usize]).collect());
            let remapped = qualia_core_db::render::assets::ImportedMesh {
                mesh: atlas_mesh.clone(),
                normals,
                tangents: None,
                texture_coordinates_0: Some(uv0.clone()),
                materials: source.materials.clone(),
                texture_dependencies: source.texture_dependencies.clone(),
                submeshes: source.submeshes.clone(),
            };
            let index = integer(required(record(&atlas_handle)?, "handle")?, "handle")?;
            self.workspace.imported[index] = Some(std::sync::Arc::new(remapped));
            self.workspace.bytes = total;
        }

        let uv: Vec<[f64; 2]> = uv0.iter().map(|c| [c[0] as f64, c[1] as f64]).collect();
        let uv_f32: Vec<[f32; 2]> = uv0.clone();
        let norm_split_mesh = Mesh {
            positions: source_vertices
                .iter()
                .map(|&idx| norm_mesh.positions[idx as usize])
                .collect(),
            triangles: out_tris.clone(),
            min: norm_mesh.min,
            max: norm_mesh.max,
        };
        let (rest_tris, total_rest_area) = build_rest_tris(&norm_split_mesh);
        let mut total_weighted_energy = 0.0;
        let mut flipped_count = 0u64;
        for rt in &rest_tris {
            let (e, flip) = eval_tri_sd(rt, &uv);
            if flip {
                flipped_count += 1;
            }
            total_weighted_energy += rt.area * e.min(1e6);
        }
        let mean_sd_energy = if total_rest_area > 0.0 {
            total_weighted_energy / total_rest_area
        } else {
            0.0
        };

        let mut svg = String::with_capacity(atlas_mesh.triangles.len() * 96 + 512);
        svg.push_str(r##"<svg viewBox="0 0 1024 1024" xmlns="http://www.w3.org/2000/svg">"##);
        svg.push_str(r##"<rect width="1024" height="1024" fill="#0f172a"/>"##);
        for tri in &atlas_mesh.triangles {
            let p0 = uv[tri[0] as usize];
            let p1 = uv[tri[1] as usize];
            let p2 = uv[tri[2] as usize];
            let (x0, y0) = (p0[0] * 1024.0, (1.0 - p0[1]) * 1024.0);
            let (x1, y1) = (p1[0] * 1024.0, (1.0 - p1[1]) * 1024.0);
            let (x2, y2) = (p2[0] * 1024.0, (1.0 - p2[1]) * 1024.0);
            svg.push_str(&format!(
                r##"<polygon points="{x0:.1},{y0:.1} {x1:.1},{y1:.1} {x2:.1},{y2:.1}" fill="rgba(56,189,248,0.12)" stroke="#38bdf8" stroke-width="0.75"/>"##
            ));
        }
        svg.push_str("</svg>");
        let svg_handle = self.encode("svg", svg.into_bytes())?;

        let normals = imported
            .as_ref()
            .and_then(|v| v.normals.as_ref())
            .map(|values| source_vertices.iter().map(|&i| values[i as usize]).collect())
            .unwrap_or_else(|| compute_smooth_vertex_normals(&atlas_mesh));
        let uv_container = self.encode("10d", seal_mesh_10d_with_slim_uvs(&atlas_mesh, &uv_f32, &normals)?)?;
        let container_10d = if imported.is_some() {
            self.manifold_ext(
                "hypermedia.manifold.compile_10d_pbr",
                &BTreeMap::from([
                    ("mesh".into(), atlas_handle.clone()),
                    ("source_10d".into(), uv_container),
                ]),
            )?
        } else {
            uv_container
        };

        let island_pts = uv_island_hull(&uv);
        let uv_island_profile = match self.store_profile(island_pts) {
            Ok(h) => h,
            Err(_) => {
                let pad = chart_padding.max(0.02);
                self.store_profile(vec![
                    [pad, pad],
                    [1.0 - pad, pad],
                    [1.0 - pad, 1.0 - pad],
                    [pad, 1.0 - pad],
                ])?
            }
        };
        let uv_island_rgba =
            self.store_rgba(32, 32, rasterize_uv_chart(&uv, &atlas_mesh.triangles, 32, 32))?;
        let sample_uvs: Vec<Value> = uv
            .iter()
            .map(|coord| Value::List(vec![Value::F64(coord[0]), Value::F64(coord[1])]))
            .collect();

        Ok(Value::Record(BTreeMap::from([
            ("mesh".into(), atlas_handle),
            (
                "source_vertices".into(),
                Value::List(source_vertices.iter().map(|&i| Value::U64(i as u64)).collect()),
            ),
            ("uv_count".into(), Value::U64(uv.len() as u64)),
            ("atlas_size".into(), Value::U64(atlas_size as u64)),
            ("chart_count".into(), Value::U64(counts.charts as u64)),
            ("seam_count".into(), Value::U64(seams.len() as u64)),
            (
                "symmetric_dirichlet_energy".into(),
                Value::F64(mean_sd_energy),
            ),
            ("flipped_triangles".into(), Value::U64(flipped_count)),
            ("uv_chart_svg".into(), svg_handle),
            ("uvs".into(), Value::List(sample_uvs)),
            ("uv_island_profile".into(), uv_island_profile),
            ("container_10d".into(), container_10d),
            ("uv_island_rgba".into(), uv_island_rgba),
        ])))
    }

    /// World-scale 6-plane box-planar UV projection (`mode = "box"`).
    /// Assigns each triangle to its dominant cardinal plane (`±X`, `±Y`, `±Z`)
    /// with right-handed positive UV Jacobian, splits shared vertices only along
    /// plane transitions while retaining smooth unsplit vertex normals, and scales
    /// UVs by `1.0 / tile_size_m` in physical metres so small props and kilometre-
    /// scale environments alike receive uniform, pinch-free texel density.
    fn unwrap_box_parameterize(&mut self, a: &Args) -> Result<Value, String> {
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let nv = mesh.positions.len();
        let nt = mesh.triangles.len();
        if nv < 3 || nt == 0 {
            return Err("unwrap_slim requires at least 3 vertices and 1 triangle".into());
        }
        let tile_size_m = number(a, "tile_size_m", 2.0)?;
        if !tile_size_m.is_finite() || tile_size_m <= 1e-4 || tile_size_m > 1e5 {
            return Err("tile_size_m must be finite and within (1e-4, 1e5]".into());
        }

        self.charge(nv * 10 + nt * 16 + 2048, nt * 96 + nv * 48 + 65536)?;

        let source_handle = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(source_handle).and_then(|v| v.clone());
        let base_normals = match imported.as_ref().and_then(|v| v.normals.as_ref()) {
            Some(values) if values.len() == nv => values.clone(),
            Some(_) => return Err("source normal count mismatch".into()),
            None => compute_smooth_vertex_normals(&mesh),
        };

        let origin = [
            mesh.min[0].floor() as f64,
            mesh.min[1].floor() as f64,
            mesh.min[2].floor() as f64,
        ];
        let project_uv = |p: [f32; 3], plane: u8| -> [f64; 2] {
            let x = p[0] as f64 - origin[0];
            let y = p[1] as f64 - origin[1];
            let z = p[2] as f64 - origin[2];
            let inv = 1.0 / tile_size_m;
            match plane {
                0 => [-z * inv, y * inv],  // +X: (-Z) x (+Y) = +X
                1 => [z * inv, y * inv],   // -X: (+Z) x (+Y) = -X
                2 => [x * inv, -z * inv],  // +Y: (+X) x (-Z) = +Y
                3 => [x * inv, z * inv],   // -Y: (+X) x (+Z) = -Y
                4 => [x * inv, y * inv],   // +Z: (+X) x (+Y) = +Z
                _ => [-x * inv, y * inv],  // -Z: (-X) x (+Y) = -Z
            }
        };

        let mut split_map: BTreeMap<(u32, u8), u32> = BTreeMap::new();
        let mut source_vertices: Vec<u32> = Vec::with_capacity(nv);
        let mut split_positions: Vec<Point3> = Vec::with_capacity(nv);
        let mut split_normals: Vec<[f32; 3]> = Vec::with_capacity(nv);
        let mut uv: Vec<[f64; 2]> = Vec::with_capacity(nv);
        let mut out_tris: Vec<[u32; 3]> = Vec::with_capacity(nt);
        let mut used_planes = [false; 6];

        for tri in &mesh.triangles {
            let p0 = mesh.positions[tri[0] as usize];
            let p1 = mesh.positions[tri[1] as usize];
            let p2 = mesh.positions[tri[2] as usize];
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let mut fn_vec = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let fn_len2 = fn_vec[0] * fn_vec[0] + fn_vec[1] * fn_vec[1] + fn_vec[2] * fn_vec[2];
            if fn_len2 <= 1e-18 {
                let n0 = base_normals[tri[0] as usize];
                let n1 = base_normals[tri[1] as usize];
                let n2 = base_normals[tri[2] as usize];
                fn_vec = [n0[0] + n1[0] + n2[0], n0[1] + n1[1] + n2[1], n0[2] + n1[2] + n2[2]];
            }
            let ax = fn_vec[0].abs();
            let ay = fn_vec[1].abs();
            let az = fn_vec[2].abs();
            let plane: u8 = if ay >= ax && ay >= az {
                if fn_vec[1] >= 0.0 { 2 } else { 3 }
            } else if ax >= az {
                if fn_vec[0] >= 0.0 { 0 } else { 1 }
            } else if fn_vec[2] >= 0.0 {
                4
            } else {
                5
            };
            used_planes[plane as usize] = true;

            let mut out_tri = [0u32; 3];
            for k in 0..3 {
                let src = tri[k];
                let new_idx = *split_map.entry((src, plane)).or_insert_with(|| {
                    let idx = source_vertices.len() as u32;
                    let pos = mesh.positions[src as usize];
                    source_vertices.push(src);
                    split_positions.push(Point3::new(pos[0] as f64, pos[1] as f64, pos[2] as f64));
                    split_normals.push(base_normals[src as usize]);
                    uv.push(project_uv(pos, plane));
                    idx
                });
                out_tri[k] = new_idx;
            }
            out_tris.push(out_tri);
        }

        let box_handle = self.store_mesh(split_positions, out_tris.clone())?;
        let box_mesh = self.mesh(&box_handle)?.clone();
        let uv_f32: Vec<[f32; 2]> = uv.iter().map(|c| [c[0] as f32, c[1] as f32]).collect();

        // Preserve smooth unsplit vertex normals plus any imported multi-part materials/submeshes.
        let materials = imported.as_ref().map(|s| s.materials.clone()).unwrap_or_default();
        let texture_dependencies = imported
            .as_ref()
            .map(|s| s.texture_dependencies.clone())
            .unwrap_or_default();
        let submeshes = imported.as_ref().map(|s| s.submeshes.clone()).unwrap_or_default();
        let extra = box_mesh.positions.len() * 12
            + box_mesh.triangles.len() * 12
            + split_normals.len() * 12
            + uv_f32.len() * 8
            + texture_dependencies
                .iter()
                .map(|d| d.bytes.len() + d.mime_type.len())
                .sum::<usize>()
            + materials.len() * std::mem::size_of::<qualia_core_db::container_10d::MaterialRecord>()
            + submeshes.len() * std::mem::size_of::<qualia_core_db::container_10d::SubmeshRange>();
        let total = self
            .workspace
            .bytes
            .checked_add(extra)
            .ok_or("box UV attribute budget overflow")?;
        if extra > self.limits.resource_bytes || total > self.limits.total_resource_bytes {
            return Err("box UV attributes exceed workspace byte budget".into());
        }
        let remapped = qualia_core_db::render::assets::ImportedMesh {
            mesh: box_mesh.clone(),
            normals: Some(split_normals.clone()),
            tangents: None,
            texture_coordinates_0: Some(uv_f32.clone()),
            materials,
            texture_dependencies,
            submeshes,
        };
        let box_index = integer(required(record(&box_handle)?, "handle")?, "handle")?;
        self.workspace.imported[box_index] = Some(std::sync::Arc::new(remapped));
        self.workspace.bytes = total;

        let (rest_tris, total_rest_area) = build_rest_tris(&box_mesh);
        let mut total_weighted_energy = 0.0;
        let mut flipped_count = 0u64;
        for rt in &rest_tris {
            let (e, flip) = eval_tri_sd(rt, &uv);
            if flip {
                flipped_count += 1;
            }
            total_weighted_energy += rt.area * e.min(1e6);
        }
        let mean_sd_energy = if total_rest_area > 0.0 {
            total_weighted_energy / total_rest_area
        } else {
            0.0
        };

        // Preview-only [0, 1] wrapped UVs for SVG/thumbnail diagnostics; UV01 retains true metre-scale UVs.
        let preview_uv: Vec<[f64; 2]> = uv
            .iter()
            .map(|c| [c[0].rem_euclid(1.0), c[1].rem_euclid(1.0)])
            .collect();
        let mut svg = String::with_capacity(box_mesh.triangles.len() * 96 + 512);
        svg.push_str(r##"<svg viewBox="0 0 1024 1024" xmlns="http://www.w3.org/2000/svg">"##);
        svg.push_str(r##"<rect width="1024" height="1024" fill="#0f172a"/>"##);
        for tri in &box_mesh.triangles {
            let p0 = preview_uv[tri[0] as usize];
            let p1 = preview_uv[tri[1] as usize];
            let p2 = preview_uv[tri[2] as usize];
            let (x0, y0) = (p0[0] * 1024.0, (1.0 - p0[1]) * 1024.0);
            let (x1, y1) = (p1[0] * 1024.0, (1.0 - p1[1]) * 1024.0);
            let (x2, y2) = (p2[0] * 1024.0, (1.0 - p2[1]) * 1024.0);
            svg.push_str(&format!(
                r##"<polygon points="{x0:.1},{y0:.1} {x1:.1},{y1:.1} {x2:.1},{y2:.1}" fill="rgba(56,189,248,0.12)" stroke="#38bdf8" stroke-width="0.75"/>"##
            ));
        }
        svg.push_str("</svg>");
        let svg_handle = self.encode("svg", svg.into_bytes())?;

        let uv_container = self.encode(
            "10d",
            seal_mesh_10d_with_slim_uvs(&box_mesh, &uv_f32, &split_normals)?,
        )?;
        let container_10d = if imported.is_some() {
            self.manifold_ext(
                "hypermedia.manifold.compile_10d_pbr",
                &BTreeMap::from([
                    ("mesh".into(), box_handle.clone()),
                    ("source_10d".into(), uv_container),
                ]),
            )?
        } else {
            uv_container
        };

        let island_pts = uv_island_hull(&preview_uv);
        let uv_island_profile = match self.store_profile(island_pts) {
            Ok(h) => h,
            Err(_) => self.store_profile(vec![[0.02, 0.02], [0.98, 0.02], [0.98, 0.98], [0.02, 0.98]])?,
        };
        let uv_island_rgba = self.store_rgba(
            32,
            32,
            rasterize_uv_chart(&preview_uv, &box_mesh.triangles, 32, 32),
        )?;
        let sample_uvs: Vec<Value> = uv
            .iter()
            .map(|coord| Value::List(vec![Value::F64(coord[0]), Value::F64(coord[1])]))
            .collect();
        let chart_count = used_planes.iter().filter(|&&used| used).count() as u64;
        let seam_count = source_vertices.len().saturating_sub(nv) as u64;

        Ok(Value::Record(BTreeMap::from([
            ("mesh".into(), box_handle),
            (
                "source_vertices".into(),
                Value::List(source_vertices.iter().map(|&i| Value::U64(i as u64)).collect()),
            ),
            ("uv_count".into(), Value::U64(uv.len() as u64)),
            ("tile_size_m".into(), Value::F64(tile_size_m)),
            ("chart_count".into(), Value::U64(chart_count)),
            ("seam_count".into(), Value::U64(seam_count)),
            (
                "symmetric_dirichlet_energy".into(),
                Value::F64(mean_sd_energy),
            ),
            ("flipped_triangles".into(), Value::U64(flipped_count)),
            ("uv_chart_svg".into(), svg_handle),
            ("uvs".into(), Value::List(sample_uvs)),
            ("uv_island_profile".into(), uv_island_profile),
            ("container_10d".into(), container_10d),
            ("uv_island_rgba".into(), uv_island_rgba),
        ])))
    }

    // ── 2. MikkTSpace-Compatible Orthogonal Tangent Space Computation ───────

    pub(super) fn compute_mikktspace(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["mesh", "uvs"])?;

        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let nv = mesh.positions.len();
        let nt = mesh.triangles.len();
        if nv == 0 || nt == 0 {
            return Err("compute_mikktspace requires non-empty mesh".into());
        }

        self.charge(nv * 12 + nt * 18, (nv + nt) * 32 + 65536)?;

        let index = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(index).and_then(|v| v.as_ref());
        let normals = match imported.and_then(|v| v.normals.as_ref()) {
            Some(values) if values.len() == nv => values.clone(),
            Some(_) => return Err("authored normal count does not match mesh".into()),
            None => compute_smooth_vertex_normals(&mesh),
        };

        // Explicit or retained UVs take priority over spherical fallback.
        let uvs = if let Some(v) = a.get("uvs") {
            parse_vertex_uvs(self, v, nv)?
        } else if let Some(uvs) = imported.and_then(|v| v.texture_coordinates_0.as_ref()) {
            if uvs.len() != nv {
                return Err("authored UV count does not match mesh".into());
            }
            uvs.iter().map(|p| [p[0] as f64, p[1] as f64]).collect()
        } else {
            let c = mesh.centroid();
            let mut generated = Vec::with_capacity(nv);
            for p in &mesh.positions {
                let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
                let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if r > 1e-6 {
                    let phi = (d[2] as f64).atan2(d[0] as f64);
                    let theta = ((d[1] / r) as f64).clamp(-1.0, 1.0).asin();
                    generated.push([(phi + PI) / (2.0 * PI), (theta + PI * 0.5) / PI]);
                } else {
                    generated.push([0.5, 0.5]);
                }
            }
            generated
        };

        let uv_f32: Vec<[f32; 2]> = uvs.iter().map(|u| [u[0] as f32, u[1] as f32]).collect();
        let indices: Vec<u32> = mesh.triangles.iter().flatten().copied().collect();
        let mut tangents = vec![[0.0f32; 4]; nv];
        let mut scratch = vec![[0.0f32; 6]; nv];
        qualia_core_db::etalon_render::surface_frames::tangents_from_uvs_into(
            &mesh.positions,
            &uv_f32,
            &normals,
            &indices,
            &mut tangents,
            &mut scratch,
        )
        .map_err(|e| format!("Etalon tangent frames: {e:?}"))?;

        let mut total_ortho_err = 0.0f64;
        for i in 0..nv {
            total_ortho_err +=
                v_dot(normals[i], [tangents[i][0], tangents[i][1], tangents[i][2]]).abs() as f64;
        }
        let mean_ortho_err = total_ortho_err / nv as f64;

        // Render 64x64 normal/tangent preview RGBA map
        let mut preview_pixels = Vec::with_capacity(64 * 64);
        for y in 0..64 {
            for x in 0..64 {
                let u = (x as f64 + 0.5) / 64.0 * 2.0 - 1.0;
                let v = 1.0 - (y as f64 + 0.5) / 64.0 * 2.0;
                let r2 = u * u + v * v;
                if r2 <= 1.0 {
                    let z = (1.0 - r2).sqrt();
                    let n = [u as f32, v as f32, z as f32];
                    let r_xy = (u * u + v * v).sqrt();
                    let t_raw = if r_xy > 1e-6 {
                        [-v as f32 / r_xy as f32, u as f32 / r_xy as f32, 0.0]
                    } else {
                        [1.0, 0.0, 0.0]
                    };
                    let nt_dot = v_dot(n, t_raw);
                    let t_ortho = v_norm([
                        t_raw[0] - nt_dot * n[0],
                        t_raw[1] - nt_dot * n[1],
                        t_raw[2] - nt_dot * n[2],
                    ]);
                    let r = ((t_ortho[0] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                    let g = ((t_ortho[1] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                    let b = ((t_ortho[2] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                    preview_pixels.push([r, g, b, 255]);
                } else {
                    preview_pixels.push([0, 0, 0, 0]);
                }
            }
        }

        let preview_handle = self.store_rgba(64, 64, preview_pixels)?;

        let sample_count = nv.min(64);
        let sample_tangents: Vec<Value> = tangents[..sample_count]
            .iter()
            .map(|t| {
                Value::List(vec![
                    Value::F64(t[0] as f64),
                    Value::F64(t[1] as f64),
                    Value::F64(t[2] as f64),
                    Value::F64(t[3] as f64),
                ])
            })
            .collect();
        let all_tangents = tangents
            .iter()
            .map(|t| Value::List(t.iter().map(|&v| Value::F64(v as f64)).collect()))
            .collect();

        Ok(Value::Record(BTreeMap::from([
            ("vertex_count".into(), Value::U64(nv as u64)),
            ("triangle_count".into(), Value::U64(nt as u64)),
            (
                "mean_orthogonality_error".into(),
                Value::F64(mean_ortho_err),
            ),
            ("tangent_preview_rgba".into(), preview_handle),
            ("sample_tangents".into(), Value::List(sample_tangents)),
            ("tangents".into(), Value::List(all_tangents)),
        ])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    fn make_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    #[test]
    fn sub_metre_bevel_box_auto_seams_to_4096_atlas_without_degenerate_uvs() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // Sub-millimetre-scale (0.005 m) closed cube with fine corner vertices (6-face box manifold)
        // to confirm scale pre-normalization prevents triangle/area underflow in UV atlas + SLIM.
        let s = 0.0025_f32;
        let positions = vec![
            [-s, -s, -s],
            [s, -s, -s],
            [s, s, -s],
            [-s, s, -s],
            [-s, -s, s],
            [s, -s, s],
            [s, s, s],
            [-s, s, s],
        ];
        let triangles = vec![
            [0, 3, 2], [0, 2, 1], // -Z
            [4, 5, 6], [4, 6, 7], // +Z
            [0, 1, 5], [0, 5, 4], // -Y
            [2, 3, 7], [2, 7, 6], // +Y
            [0, 4, 7], [0, 7, 3], // -X
            [1, 2, 6], [1, 6, 5], // +X
        ];
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &positions {
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
        let mesh_h = host
            .workspace
            .insert(
                Artifact::Mesh(Mesh {
                    positions,
                    triangles,
                    min,
                    max,
                }),
                host.limits,
            )
            .expect("insert sub-metre cube");

        let args = BTreeMap::from([
            ("mesh".into(), mesh_h),
            ("mode".into(), Value::String("atlas".into())),
            ("atlas_size".into(), Value::U64(4096)),
            ("iterations".into(), Value::U64(12)),
        ]);
        let res = host
            .surface_bsdf_uv_op("hypermedia.surface.unwrap_slim", &args)
            .expect("auto-seamed 4096 atlas on sub-metre box");
        let rec = record(&res).expect("record");
        assert_eq!(rec.get("atlas_size"), Some(&Value::U64(4096)));
        assert_eq!(rec.get("flipped_triangles"), Some(&Value::U64(0)));
        let uv_count = integer(required(rec, "uv_count").unwrap(), "uv_count").unwrap();
        assert!(uv_count >= 24, "auto-seaming cube must split seam vertices cleanly, got {uv_count}");
        let chart_count = integer(required(rec, "chart_count").unwrap(), "chart_count").unwrap();
        assert!(chart_count >= 2, "cube must partition into >=2 charts, got {chart_count}");

        // Verify no UV coordinate collapsed to NaN/0-area across triangles.
        let split_mesh = host.mesh(required(rec, "mesh").unwrap()).expect("split mesh");
        let uvs = parse_vertex_uvs(&host, required(rec, "uvs").unwrap(), split_mesh.positions.len()).unwrap();
        for t in &split_mesh.triangles {
            let a = uvs[t[0] as usize];
            let b = uvs[t[1] as usize];
            let c = uvs[t[2] as usize];
            let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert!(area2 > 1e-10, "triangle UV area collapsed: {area2}");
        }
    }

    #[test]
    fn test_unwrap_box_world_scale_uniform_density_and_zero_flips() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);
        // A 4m x 4m x 4m boulder located 1000m from world origin (corridor-scale offset).
        let (ox, oy, oz) = (-1000.0_f32, 32.0_f32, 350.0_f32);
        let s = 2.0_f32;
        let positions = vec![
            [ox - s, oy - s, oz - s],
            [ox + s, oy - s, oz - s],
            [ox + s, oy + s, oz - s],
            [ox - s, oy + s, oz - s],
            [ox - s, oy - s, oz + s],
            [ox + s, oy - s, oz + s],
            [ox + s, oy + s, oz + s],
            [ox - s, oy + s, oz + s],
        ];
        let triangles = vec![
            [0, 3, 2], [0, 2, 1], // -Z
            [4, 5, 6], [4, 6, 7], // +Z
            [0, 1, 5], [0, 5, 4], // -Y
            [2, 3, 7], [2, 7, 6], // +Y
            [0, 4, 7], [0, 7, 3], // -X
            [1, 2, 6], [1, 6, 5], // +X
        ];
        let mesh_h = host
            .workspace
            .insert(
                Artifact::Mesh(Mesh {
                    positions,
                    triangles,
                    min: [ox - s, oy - s, oz - s],
                    max: [ox + s, oy + s, oz + s],
                }),
                host.limits,
            )
            .expect("insert offset cube");

        // Invalid tile_size_m fails closed.
        let bad = host.surface_bsdf_uv_op(
            "hypermedia.surface.unwrap_slim",
            &BTreeMap::from([
                ("mesh".into(), mesh_h.clone()),
                ("mode".into(), Value::String("box".into())),
                ("tile_size_m".into(), Value::F64(0.0)),
            ]),
        );
        assert!(bad.is_err(), "zero tile_size_m must be rejected");

        // Valid 2.0m tile_size_m yields exact 2.0 x 2.0 UV tiles per 4m face with zero flips.
        let res = host
            .surface_bsdf_uv_op(
                "hypermedia.surface.unwrap_slim",
                &BTreeMap::from([
                    ("mesh".into(), mesh_h),
                    ("mode".into(), Value::String("box".into())),
                    ("tile_size_m".into(), Value::F64(2.0)),
                ]),
            )
            .expect("box unwrap succeeds");
        let rec = record(&res).expect("record");
        assert_eq!(rec.get("flipped_triangles"), Some(&Value::U64(0)));
        assert_eq!(rec.get("chart_count"), Some(&Value::U64(6)));
        assert_eq!(rec.get("uv_count"), Some(&Value::U64(24)));

        let split_h = required(rec, "mesh").unwrap().clone();
        let split_mesh = host.mesh(&split_h).expect("split mesh");
        assert_eq!(split_mesh.triangles.len(), 12);
        let uvs = parse_vertex_uvs(&host, required(rec, "uvs").unwrap(), split_mesh.positions.len())
            .expect("uvs");
        for t in &split_mesh.triangles {
            let a = uvs[t[0] as usize];
            let b = uvs[t[1] as usize];
            let c = uvs[t[2] as usize];
            let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            // Each half of a 4m x 4m face at tile_size_m = 2.0 has 2D UV triangle area2 = 4.0.
            assert!(
                (area2 - 4.0).abs() < 1e-4,
                "expected exact world-scale UV area2=4.0, got {area2}"
            );
        }

        // Verify MikkTSpace tangents compute cleanly on the box-unwrapped mesh.
        let mikkt = host
            .surface_bsdf_uv_op(
                "hypermedia.surface.compute_mikktspace",
                &BTreeMap::from([
                    ("mesh".into(), split_h),
                    ("uvs".into(), required(rec, "uvs").unwrap().clone()),
                ]),
            )
            .expect("mikktspace on box-unwrapped mesh");
        assert!(record(&mikkt).unwrap().contains_key("tangents"));
    }
}
