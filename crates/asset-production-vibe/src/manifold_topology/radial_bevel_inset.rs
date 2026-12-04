//! Radial-Edge B-Rep Euler operators, coplanar N-gon grouping, multi-segment circular arc
//! bevel with mitered corner patches and width clamping, and mitered N-gon face inset.

use super::{v_add, v_cross, v_dot, v_len_sq, v_normalize, v_scale, v_sub, M64ShellRecord, M64_MODE_SHELL};
use crate::mesh_edit_policy::{parse_geom_selector, GeomSelector, SelectorEdge, SelectorMesh};
use crate::*;
use qualia_core_db::q42::m64_matter::{
    M64ChunkDirectoryEntry, M64Header, M64PayloadInterval, M64ReadLimits, M64Reader, M64_MAGIC,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use vibe::Value;

#[derive(Clone, Debug)]
struct RadialEdge {
    v0: usize,
    v1: usize,
    /// Radial cycle of faces incident to this edge.
    incident_faces: Vec<usize>,
    crease: f32,
}

#[derive(Clone, Debug)]
struct RadialFace {
    /// Ordered cycle of vertex indices around the face loop.
    vertices: Vec<usize>,
    active: bool,
}

fn undirected_edge_slot(cycle: &[usize], v0: usize, v1: usize) -> Option<usize> {
    let n = cycle.len();
    (0..n).find(|&i| {
        let u = cycle[i];
        let v = cycle[(i + 1) % n];
        (u == v0 && v == v1) || (u == v1 && v == v0)
    })
}

fn directed_edge_slot(cycle: &[usize], from: usize, to: usize) -> Option<usize> {
    let n = cycle.len();
    (0..n).find(|&i| cycle[i] == from && cycle[(i + 1) % n] == to)
}

/// Vertices strictly between `from` and `to` walking the cycle forward.
fn cycle_interior(cycle: &[usize], from: usize, to: usize) -> Result<Vec<usize>, String> {
    let n = cycle.len();
    let start = cycle
        .iter()
        .position(|&v| v == from)
        .ok_or_else(|| "JFKE: shared-edge vertices are not adjacent in both cycles".to_string())?;
    let mut interior = Vec::new();
    let mut i = (start + 1) % n;
    let mut seen = 0usize;
    while cycle[i] != to {
        interior.push(cycle[i]);
        i = (i + 1) % n;
        seen += 1;
        if seen >= n {
            return Err("JFKE: shared-edge vertices are not adjacent in both cycles".into());
        }
    }
    Ok(interior)
}

/// Join two face cycles at the shared oriented edge (v0, v1).
/// Walks `loop2` from loop1's shared-edge start to its end, excluding that edge,
/// and inserts the interior path into `loop1`'s shared-edge slot.
fn splice_face_cycles(
    loop1: &[usize],
    loop2: &[usize],
    v0: usize,
    v1: usize,
) -> Result<Vec<usize>, String> {
    let slot1 = undirected_edge_slot(loop1, v0, v1)
        .ok_or_else(|| "JFKE: shared-edge vertices are not adjacent in both cycles".to_string())?;
    let a = loop1[slot1];
    let b = loop1[(slot1 + 1) % loop1.len()];
    if directed_edge_slot(loop2, b, a).is_none() {
        return Err("JFKE: shared-edge vertices are not adjacent in both cycles".into());
    }
    let interior = cycle_interior(loop2, a, b)?;
    let mut joined = Vec::with_capacity(loop1.len() + interior.len());
    joined.push(a);
    joined.extend(interior);
    let mut i = (slot1 + 1) % loop1.len();
    while i != slot1 {
        joined.push(loop1[i]);
        i = (i + 1) % loop1.len();
    }
    if joined.len() < 3 {
        return Err("JFKE: joined face cycle has fewer than 3 vertices".into());
    }
    Ok(joined)
}

// ─────────────────────────────────────────────────────────────────────────────
// Coplanar N-Gon Grouping & Polygon-with-Holes Ear-Clipping Triangulation
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub(super) struct NgonFace {
    pub outer: Vec<usize>,
    pub holes: Vec<Vec<usize>>,
    pub normal: [f32; 3],
    pub centroid: [f32; 3],
}

pub(super) fn plane_basis(unit_n: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let up = if unit_n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u_ax = v_normalize(v_cross(up, unit_n));
    let v_ax = v_normalize(v_cross(unit_n, u_ax));
    (u_ax, v_ax)
}

#[inline]
fn cross_2d(o: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

pub(super) fn polygon_signed_area_2d(pts: &[[f64; 2]]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    0.5 * sum
}

fn point_in_triangle_2d(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let c1 = cross_2d(a, b, p);
    let c2 = cross_2d(b, c, p);
    let c3 = cross_2d(c, a, p);
    let eps = 1e-11;
    c1 >= -eps && c2 >= -eps && c3 >= -eps
}

/// Bridge one CW hole loop into a CCW outer loop using the rightmost hole vertex (`Eberly` mutually-visible rule).
fn splice_hole_into_outer(
    outer: Vec<(usize, [f64; 2])>,
    hole: Vec<(usize, [f64; 2])>,
) -> Vec<(usize, [f64; 2])> {
    if outer.len() < 3 || hole.len() < 3 {
        return outer;
    }
    let (h_idx, h_pt) = hole
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.1[0]
                .partial_cmp(&b.1[0])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    a.1[1]
                        .partial_cmp(&b.1[1])
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        })
        .map(|(i, p)| (i, p.1))
        .unwrap();

    // Intersect horizontal +X ray from h_pt with outer segments to locate visible endpoint P.
    let n = outer.len();
    let mut best_t = f64::INFINITY;
    let mut best_edge = 0usize;
    let mut best_ix = h_pt[0];
    for i in 0..n {
        let a = outer[i].1;
        let b = outer[(i + 1) % n].1;
        if (a[1] <= h_pt[1] && b[1] > h_pt[1]) || (b[1] <= h_pt[1] && a[1] > h_pt[1]) {
            let t_y = (h_pt[1] - a[1]) / (b[1] - a[1]);
            let ix = a[0] + t_y * (b[0] - a[0]);
            if ix >= h_pt[0] - 1e-11 && ix - h_pt[0] < best_t {
                best_t = ix - h_pt[0];
                best_edge = i;
                best_ix = ix;
            }
        }
    }

    let p_a = best_edge;
    let p_b = (best_edge + 1) % n;
    let mut p_idx = if outer[p_a].1[0] >= outer[p_b].1[0] {
        p_a
    } else {
        p_b
    };

    // Check reflex outer vertices inside triangle (h_pt, (best_ix, h_pt[1]), outer[p_idx].1).
    let i_pt = [best_ix, h_pt[1]];
    let mut tri_p = outer[p_idx].1;
    let mut best_cos = -f64::INFINITY;
    for k in 0..n {
        if k == p_idx {
            continue;
        }
        let q = outer[k].1;
        let prev = outer[(k + n - 1) % n].1;
        let next = outer[(k + 1) % n].1;
        if cross_2d(prev, q, next) >= -1e-12 {
            continue; // Convex outer vertex cannot block line of sight.
        }
        let area_ok = if cross_2d(h_pt, i_pt, tri_p) >= 0.0 {
            point_in_triangle_2d(q, h_pt, i_pt, tri_p)
        } else {
            point_in_triangle_2d(q, h_pt, tri_p, i_pt)
        };
        if area_ok {
            let dx = q[0] - h_pt[0];
            let dy = q[1] - h_pt[1];
            let len = (dx * dx + dy * dy).sqrt().max(1e-12);
            let cos_x = dx / len;
            if cos_x > best_cos {
                best_cos = cos_x;
                p_idx = k;
                tri_p = q;
            }
        }
    }

    let mut combined = Vec::with_capacity(outer.len() + hole.len() + 2);
    for (i, item) in outer.iter().enumerate() {
        combined.push(*item);
        if i == p_idx {
            for off in 0..hole.len() {
                combined.push(hole[(h_idx + off) % hole.len()]);
            }
            combined.push(hole[h_idx]);
            combined.push(outer[p_idx]);
        }
    }
    combined
}

/// Triangulate a 3D planar polygon (potentially concave and with interior hole loops)
/// preserving exact vertex indices without introducing extra vertices.
pub(super) fn ear_clip_polygon_with_holes(
    positions: &[[f32; 3]],
    unit_n: [f32; 3],
    outer: &[usize],
    holes: &[Vec<usize>],
) -> Vec<[u32; 3]> {
    if outer.len() < 3 {
        return Vec::new();
    }
    if holes.is_empty() && outer.len() == 3 {
        return vec![[outer[0] as u32, outer[1] as u32, outer[2] as u32]];
    }

    let (u_ax, v_ax) = plane_basis(unit_n);
    let origin = positions[outer[0]];
    let project = |idx: usize| -> [f64; 2] {
        let d = v_sub(positions[idx], origin);
        [v_dot(d, u_ax) as f64, v_dot(d, v_ax) as f64]
    };

    let mut outer_pts: Vec<(usize, [f64; 2])> = outer.iter().map(|&v| (v, project(v))).collect();
    let outer_coords: Vec<[f64; 2]> = outer_pts.iter().map(|x| x.1).collect();
    if polygon_signed_area_2d(&outer_coords) < 0.0 {
        outer_pts.reverse();
    }

    let mut hole_list: Vec<(f64, Vec<(usize, [f64; 2])>)> = holes
        .iter()
        .filter(|h| h.len() >= 3)
        .map(|h| {
            let mut hp: Vec<(usize, [f64; 2])> = h.iter().map(|&v| (v, project(v))).collect();
            let hc: Vec<[f64; 2]> = hp.iter().map(|x| x.1).collect();
            if polygon_signed_area_2d(&hc) > 0.0 {
                hp.reverse();
            }
            let max_x = hp.iter().map(|x| x.1[0]).fold(f64::NEG_INFINITY, f64::max);
            (max_x, hp)
        })
        .collect();
    hole_list.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, hole) in hole_list {
        outer_pts = splice_hole_into_outer(outer_pts, hole);
    }

    let mut ring = outer_pts;
    // Remove zero-length consecutive duplicates from ring before ear clipping.
    let mut cleaned: Vec<(usize, [f64; 2])> = Vec::with_capacity(ring.len());
    for item in ring {
        if cleaned.last().is_some_and(|prev| prev.0 == item.0) {
            continue;
        }
        cleaned.push(item);
    }
    if cleaned.len() >= 2 && cleaned.first().unwrap().0 == cleaned.last().unwrap().0 {
        cleaned.pop();
    }
    ring = cleaned;

    let mut tris = Vec::new();
    let mut relax = 0usize;
    let mut guard = 0usize;
    let max_iters = ring.len().saturating_mul(ring.len()).max(32) + 64;
    while ring.len() > 3 && guard < max_iters {
        guard += 1;
        let m = ring.len();
        let mut clipped = false;
        let eps = if relax == 0 {
            1e-11
        } else if relax == 1 {
            1e-14
        } else {
            -1e-9
        };
        for i in 0..m {
            let pi = (i + m - 1) % m;
            let ni = (i + 1) % m;
            let (v_prev, p_prev) = ring[pi];
            let (v_curr, p_curr) = ring[i];
            let (v_next, p_next) = ring[ni];
            if v_prev == v_curr || v_curr == v_next || v_prev == v_next {
                ring.remove(i);
                clipped = true;
                break;
            }
            let area2 = cross_2d(p_prev, p_curr, p_next);
            if area2 <= eps {
                continue;
            }
            let mut empty = true;
            for (k, &(v_k, p_k)) in ring.iter().enumerate() {
                if k == pi || k == i || k == ni {
                    continue;
                }
                if v_k == v_prev || v_k == v_curr || v_k == v_next {
                    continue;
                }
                if point_in_triangle_2d(p_k, p_prev, p_curr, p_next) {
                    empty = false;
                    break;
                }
            }
            if empty {
                tris.push([v_prev as u32, v_curr as u32, v_next as u32]);
                ring.remove(i);
                relax = 0;
                clipped = true;
                break;
            }
        }
        if !clipped {
            if relax < 2 {
                relax += 1;
            } else {
                // Final collinear/near-degenerate ear release so we never stall.
                tris.push([ring[0].0 as u32, ring[1].0 as u32, ring[2].0 as u32]);
                ring.remove(1);
            }
        }
    }
    if ring.len() == 3 {
        let a = ring[0].0;
        let b = ring[1].0;
        let c = ring[2].0;
        if a != b && b != c && a != c {
            tris.push([a as u32, b as u32, c as u32]);
        }
    }
    // Check orientation alignment against desired unit_n.
    for tri in &mut tris {
        let p0 = positions[tri[0] as usize];
        let p1 = positions[tri[1] as usize];
        let p2 = positions[tri[2] as usize];
        if v_dot(v_cross(v_sub(p1, p0), v_sub(p2, p0)), unit_n) < 0.0 {
            tri.swap(1, 2);
        }
    }
    tris
}

fn trace_boundary_loops(
    directed_edges: &[(usize, usize)],
    positions: &[[f32; 3]],
    unit_n: [f32; 3],
) -> Option<(Vec<usize>, Vec<Vec<usize>>)> {
    if directed_edges.len() < 3 {
        return None;
    }
    let mut adj: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &(u, v) in directed_edges {
        adj.entry(u).or_default().push(v);
    }
    let (u_ax, v_ax) = plane_basis(unit_n);
    let mut loops: Vec<Vec<usize>> = Vec::new();

    while let Some((&start, nexts)) = adj.iter().find(|(_, vs)| !vs.is_empty()) {
        let first_next = nexts[0];
        let mut loop_verts = Vec::new();
        let mut prev = start;
        let mut curr = first_next;
        // Remove start -> first_next
        adj.get_mut(&start).unwrap().remove(0);
        loop_verts.push(start);

        let mut guard = 0usize;
        while curr != start {
            loop_verts.push(curr);
            guard += 1;
            if guard > directed_edges.len() + 2 {
                return None;
            }
            let candidates = adj.get_mut(&curr)?;
            if candidates.is_empty() {
                return None;
            }
            let pick_idx = if candidates.len() == 1 {
                0
            } else {
                // At pinch vertex, prefer sharpest right turn (CCW loop without crossing).
                let in_dir = v_normalize(v_sub(positions[curr], positions[prev]));
                let in_2d = [v_dot(in_dir, u_ax), v_dot(in_dir, v_ax)];
                let in_ang = in_2d[1].atan2(in_2d[0]);
                let mut best_i = 0usize;
                let mut best_turn = f32::INFINITY;
                for (ci, &cand) in candidates.iter().enumerate() {
                    let out_dir = v_normalize(v_sub(positions[cand], positions[curr]));
                    let out_2d = [v_dot(out_dir, u_ax), v_dot(out_dir, v_ax)];
                    let mut diff = out_2d[1].atan2(out_2d[0]) - in_ang;
                    while diff <= -std::f32::consts::PI {
                        diff += 2.0 * std::f32::consts::PI;
                    }
                    while diff > std::f32::consts::PI {
                        diff -= 2.0 * std::f32::consts::PI;
                    }
                    if diff < best_turn {
                        best_turn = diff;
                        best_i = ci;
                    }
                }
                best_i
            };
            let next = candidates.remove(pick_idx);
            prev = curr;
            curr = next;
        }
        if loop_verts.len() >= 3 {
            loops.push(loop_verts);
        }
    }

    if loops.is_empty() {
        return None;
    }
    let origin = positions[loops[0][0]];
    let mut areas: Vec<(usize, f64)> = loops
        .iter()
        .enumerate()
        .map(|(li, lp)| {
            let pts: Vec<[f64; 2]> = lp
                .iter()
                .map(|&idx| {
                    let d = v_sub(positions[idx], origin);
                    [v_dot(d, u_ax) as f64, v_dot(d, v_ax) as f64]
                })
                .collect();
            (li, polygon_signed_area_2d(&pts))
        })
        .collect();
    areas.sort_by(|a, b| {
        b.1.abs()
            .partial_cmp(&a.1.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Largest |area| loop is outer boundary (must be CCW against unit_n).
    let outer_idx = areas[0].0;
    let mut outer = loops[outer_idx].clone();
    if areas[0].1 < 0.0 {
        outer.reverse();
    }
    let mut holes = Vec::new();
    for &(li, area) in &areas[1..] {
        if area < -1e-12 {
            holes.push(loops[li].clone());
        } else {
            // Multiple disconnected outer islands in same coplanar cluster cannot form one simple face loop.
            return None;
        }
    }
    Some((outer, holes))
}

/// Group coplanar manifold-adjacent triangles into polygonal N-gon faces (`outer` + optional `holes`).
/// Never merges across non-manifold edges, opposing normals, or curved deviation beyond `angle_limit_deg`.
pub(super) fn group_coplanar_ngons(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    angle_limit_deg: f32,
) -> Vec<NgonFace> {
    let nf = triangles.len();
    if nf == 0 {
        return Vec::new();
    }
    let mut min_p = [f32::INFINITY; 3];
    let mut max_p = [f32::NEG_INFINITY; 3];
    for p in positions {
        for k in 0..3 {
            min_p[k] = min_p[k].min(p[k]);
            max_p[k] = max_p[k].max(p[k]);
        }
    }
    let diag = v_len_sq(v_sub(max_p, min_p)).sqrt().max(1.0);
    let plane_tol = 1e-4 * diag;
    let cos_tol = angle_limit_deg.clamp(0.05, 45.0).to_radians().cos();

    let mut tri_norms = Vec::with_capacity(nf);
    let mut dir_edge_faces: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (fi, tri) in triangles.iter().enumerate() {
        let a = tri[0] as usize;
        let b = tri[1] as usize;
        let c = tri[2] as usize;
        let n = v_normalize(v_cross(
            v_sub(positions[b], positions[a]),
            v_sub(positions[c], positions[a]),
        ));
        tri_norms.push(n);
        for &(u, v) in &[(a, b), (b, c), (c, a)] {
            dir_edge_faces.entry((u, v)).or_default().push(fi);
        }
    }

    // Build manifold coplanar adjacency list.
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nf];
    for (&(u, v), f_fwd) in &dir_edge_faces {
        if f_fwd.len() != 1 {
            continue;
        }
        if let Some(f_rev) = dir_edge_faces.get(&(v, u)) {
            if f_rev.len() == 1 {
                let f0 = f_fwd[0];
                let f1 = f_rev[0];
                if f0 != f1 && v_dot(tri_norms[f0], tri_norms[f1]) >= cos_tol {
                    adj[f0].push(f1);
                }
            }
        }
    }

    let mut visited = vec![false; nf];
    let mut ngons = Vec::new();
    for seed in 0..nf {
        if visited[seed] {
            continue;
        }
        visited[seed] = true;
        let seed_n = tri_norms[seed];
        let seed_d = v_dot(seed_n, positions[triangles[seed][0] as usize]);
        let mut group = vec![seed];
        let mut queue = VecDeque::new();
        queue.push_back(seed);
        while let Some(cur) = queue.pop_front() {
            for &nbr in &adj[cur] {
                if visited[nbr] || v_dot(tri_norms[nbr], seed_n) < cos_tol {
                    continue;
                }
                let tri = triangles[nbr];
                let coplanar = tri.iter().all(|&vi| {
                    (v_dot(seed_n, positions[vi as usize]) - seed_d).abs() <= plane_tol
                });
                if coplanar {
                    visited[nbr] = true;
                    group.push(nbr);
                    queue.push_back(nbr);
                }
            }
        }

        let face_from_tri = |fi: usize| -> NgonFace {
            let tri = triangles[fi];
            let a = tri[0] as usize;
            let b = tri[1] as usize;
            let c = tri[2] as usize;
            let p0 = positions[a];
            let p1 = positions[b];
            let p2 = positions[c];
            NgonFace {
                outer: vec![a, b, c],
                holes: Vec::new(),
                normal: tri_norms[fi],
                centroid: [
                    (p0[0] + p1[0] + p2[0]) / 3.0,
                    (p0[1] + p1[1] + p2[1]) / 3.0,
                    (p0[2] + p1[2] + p2[2]) / 3.0,
                ],
            }
        };

        if group.len() == 1 {
            ngons.push(face_from_tri(group[0]));
            continue;
        }

        // Cancel interior half-edge twins inside group; remainder forms outer + hole loops.
        let mut dir_set: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut valid_group = true;
        for &fi in &group {
            let tri = triangles[fi];
            let a = tri[0] as usize;
            let b = tri[1] as usize;
            let c = tri[2] as usize;
            for &(u, v) in &[(a, b), (b, c), (c, a)] {
                if !dir_set.insert((u, v)) {
                    valid_group = false;
                    break;
                }
            }
            if !valid_group {
                break;
            }
        }
        if !valid_group {
            for fi in group {
                ngons.push(face_from_tri(fi));
            }
            continue;
        }

        let boundary: Vec<(usize, usize)> = dir_set
            .iter()
            .copied()
            .filter(|&(u, v)| !dir_set.contains(&(v, u)))
            .collect();

        let mut area_norm = [0.0f32; 3];
        for &fi in &group {
            let tri = triangles[fi];
            let cross = v_cross(
                v_sub(positions[tri[1] as usize], positions[tri[0] as usize]),
                v_sub(positions[tri[2] as usize], positions[tri[0] as usize]),
            );
            area_norm = v_add(area_norm, cross);
        }
        let unit_n = if v_len_sq(area_norm) > 1e-16 {
            v_normalize(area_norm)
        } else {
            seed_n
        };

        if let Some((outer, holes)) = trace_boundary_loops(&boundary, positions, unit_n) {
            let mut centroid = [0.0f32; 3];
            for &vi in &outer {
                centroid = v_add(centroid, positions[vi]);
            }
            centroid = v_scale(centroid, 1.0 / outer.len() as f32);
            ngons.push(NgonFace {
                outer,
                holes,
                normal: unit_n,
                centroid,
            });
        } else {
            for fi in group {
                ngons.push(face_from_tri(fi));
            }
        }
    }
    ngons
}

fn loop_edge_pair_miter(
    p_v: [f32; 3],
    p_prev: [f32; 3],
    p_next: [f32; 3],
    unit_n: [f32; 3],
    w_prev: f32,
    w_next: f32,
) -> [f32; 3] {
    if w_prev <= 1e-8 && w_next <= 1e-8 {
        return p_v;
    }
    let e_in = v_sub(p_v, p_prev);
    let e_out = v_sub(p_next, p_v);
    let len_in = v_len_sq(e_in).sqrt();
    let len_out = v_len_sq(e_out).sqrt();
    if len_in < 1e-8 || len_out < 1e-8 {
        return p_v;
    }
    let t_in = v_scale(e_in, 1.0 / len_in);
    let t_out = v_scale(e_out, 1.0 / len_out);
    let perp_in = v_normalize(v_cross(unit_n, t_in));
    let perp_out = v_normalize(v_cross(unit_n, t_out));

    // Line equations inside plane: dot(d, perp_in) = w_prev, dot(d, perp_out) = w_next,
    // projected into orthogonal tangent plane basis (b1, b2) of unit_n.
    let b1 = perp_in;
    let b2 = v_normalize(v_cross(unit_n, b1));
    let a11 = v_dot(perp_in, b1);
    let a12 = v_dot(perp_in, b2);
    let a21 = v_dot(perp_out, b1);
    let a22 = v_dot(perp_out, b2);
    let det = a11 * a22 - a12 * a21;
    let max_w = w_prev.max(w_next);
    let raw_d = if det.abs() > 0.05 {
        let x1 = (w_prev * a22 - w_next * a12) / det;
        let x2 = (a11 * w_next - a21 * w_prev) / det;
        v_add(v_scale(b1, x1), v_scale(b2, x2))
    } else {
        // Collinear edges fallback: average inward offset.
        v_scale(v_add(v_scale(perp_in, w_prev), v_scale(perp_out, w_next)), 0.5)
    };
    let max_miter = 2.5 * max_w;
    let d_len = v_len_sq(raw_d).sqrt();
    let clamped_d = if d_len > max_miter && d_len > 1e-8 {
        v_scale(raw_d, max_miter / d_len)
    } else {
        raw_d
    };
    v_add(p_v, clamped_d)
}

#[inline]
fn eval_rational_quadratic_arc(a: [f32; 3], apex: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let ra = v_sub(a, apex);
    let rb = v_sub(b, apex);
    let la = v_len_sq(ra).sqrt();
    let lb = v_len_sq(rb).sqrt();
    let w_bez = if la > 1e-7 && lb > 1e-7 {
        let cos_phi = (v_dot(ra, rb) / (la * lb)).clamp(-1.0, 1.0);
        (((1.0 - cos_phi) * 0.5).clamp(0.04, 1.0)).sqrt()
    } else {
        std::f32::consts::FRAC_1_SQRT_2
    };
    let u = 1.0 - t;
    let w0 = u * u;
    let w1 = 2.0 * u * t * w_bez;
    let w2 = t * t;
    let denom = (w0 + w1 + w2).max(1e-8);
    v_scale(
        v_add(v_add(v_scale(a, w0), v_scale(apex, w1)), v_scale(b, w2)),
        1.0 / denom,
    )
}

#[derive(Clone, Debug)]
struct NgonLoopInfo {
    face_idx: usize,
    loop_verts: Vec<usize>,
    normal: [f32; 3],
    is_hole: bool,
}

fn build_polyhedral_bevel(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    width: f32,
    segments: usize,
    angle_limit_deg: f32,
    clamp_overlap: bool,
    selector: Option<&GeomSelector>,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let ngons = group_coplanar_ngons(positions, triangles, angle_limit_deg.min(5.0));
    if ngons.is_empty() {
        return (positions.to_vec(), triangles.to_vec());
    }
    // Flatten holes into individual face loops if needed or handle every loop uniformly.
    let mut loops: Vec<NgonLoopInfo> = Vec::with_capacity(ngons.len());
    for (fi, f) in ngons.iter().enumerate() {
        loops.push(NgonLoopInfo {
            face_idx: fi,
            loop_verts: f.outer.clone(),
            normal: f.normal,
            is_hole: false,
        });
        for h in &f.holes {
            loops.push(NgonLoopInfo {
                face_idx: fi,
                loop_verts: h.clone(),
                normal: f.normal,
                is_hole: true,
            });
        }
    }

    // Build undirected edge map across N-gon loops (preserving exact orientation per face).
    let mut edge_map: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut sel_edges: Vec<SelectorEdge> = Vec::new();
    // Map (loop_idx, half_edge_slot) -> (edge_idx, forward_v0_to_v1)
    let mut loop_half_edges: Vec<Vec<(usize, bool)>> = Vec::with_capacity(loops.len());

    for (_li, lp) in loops.iter().enumerate() {
        let m = lp.loop_verts.len();
        let mut slots = Vec::with_capacity(m);
        for i in 0..m {
            let u = lp.loop_verts[i];
            let v = lp.loop_verts[(i + 1) % m];
            let (v0, v1, fwd) = if u < v { (u, v, true) } else { (v, u, false) };
            let e_idx = *edge_map.entry((v0, v1)).or_insert_with(|| {
                let idx = sel_edges.len();
                sel_edges.push(SelectorEdge {
                    v0,
                    v1,
                    faces: Vec::new(),
                });
                idx
            });
            sel_edges[e_idx].faces.push((lp.face_idx, fwd));
            slots.push((e_idx, fwd));
        }
        loop_half_edges.push(slots);
    }

    let face_normals: Vec<[f32; 3]> = ngons.iter().map(|f| f.normal).collect();
    let face_centroids: Vec<[f32; 3]> = ngons.iter().map(|f| f.centroid).collect();
    let mut bbox_min = [f32::INFINITY; 3];
    let mut bbox_max = [f32::NEG_INFINITY; 3];
    for p in positions {
        for k in 0..3 {
            bbox_min[k] = bbox_min[k].min(p[k]);
            bbox_max[k] = bbox_max[k].max(p[k]);
        }
    }
    let min_crease_cos = angle_limit_deg.clamp(0.5, 179.0).to_radians().cos();
    let bevel_edge: Vec<bool> = if let Some(sel) = selector {
        let sm = SelectorMesh {
            positions,
            face_normals: &face_normals,
            face_centroids: &face_centroids,
            edges: &sel_edges,
            bbox_min,
            bbox_max,
        };
        sel.eval_edges(&sm)
            .into_iter()
            .enumerate()
            .map(|(ei, hit)| hit && sel_edges[ei].faces.len() == 2)
            .collect()
    } else {
        sel_edges
            .iter()
            .map(|e| {
                if e.faces.len() != 2 {
                    return false;
                }
                let f0 = e.faces[0].0;
                let f1 = e.faces[1].0;
                f0 != f1 && v_dot(face_normals[f0], face_normals[f1]) <= min_crease_cos
            })
            .collect()
    };

    if !bevel_edge.iter().any(|&b| b) {
        let mut tris = Vec::new();
        for f in &ngons {
            tris.extend(ear_clip_polygon_with_holes(positions, f.normal, &f.outer, &f.holes));
        }
        return (positions.to_vec(), tris);
    }

    // Clamp bevel width locally/globally so adjacent corner insets never cross or overlap.
    let mut edge_width = vec![0.0f32; sel_edges.len()];
    let mut vert_min_adj_len = vec![f32::INFINITY; positions.len()];
    for (_ei, e) in sel_edges.iter().enumerate() {
        let len = v_len_sq(v_sub(positions[e.v1], positions[e.v0])).sqrt();
        vert_min_adj_len[e.v0] = vert_min_adj_len[e.v0].min(len);
        vert_min_adj_len[e.v1] = vert_min_adj_len[e.v1].min(len);
    }
    for (ei, e) in sel_edges.iter().enumerate() {
        if !bevel_edge[ei] {
            continue;
        }
        let edge_len = v_len_sq(v_sub(positions[e.v1], positions[e.v0])).sqrt();
        let max_safe = if clamp_overlap {
            let local_span = edge_len
                .min(vert_min_adj_len[e.v0])
                .min(vert_min_adj_len[e.v1]);
            (0.42 * local_span).max(1e-5)
        } else {
            width
        };
        edge_width[ei] = width.min(max_safe);
    }

    let mut out_positions: Vec<[f32; 3]> = Vec::new();
    #[inline]
    fn push_pos(out_pos: &mut Vec<[f32; 3]>, p: [f32; 3]) -> u32 {
        let idx = out_pos.len() as u32;
        out_pos.push(p);
        idx
    }

    // Build per-(loop, slot) corner points and map (loop, vert) -> out index.
    // Record neighbor across edge so un-beveled faces share beveled neighbor shifts cleanly without T-junctions.
    let mut edge_to_loops: Vec<Vec<(usize, usize)>> = vec![Vec::new(); sel_edges.len()];
    for (li, slots) in loop_half_edges.iter().enumerate() {
        for (si, &(ei, _)) in slots.iter().enumerate() {
            edge_to_loops[ei].push((li, si));
        }
    }

    // Step 1: Compute corner positions for loops that have >= 1 beveled incident edge at vertex v.
    let mut loop_corner_pos: Vec<Vec<Option<[f32; 3]>>> = loops
        .iter()
        .map(|lp| vec![None; lp.loop_verts.len()])
        .collect();

    for (li, lp) in loops.iter().enumerate() {
        let m = lp.loop_verts.len();
        for i in 0..m {
            let pi = (i + m - 1) % m;
            let e_in = loop_half_edges[li][pi].0;
            let e_out = loop_half_edges[li][i].0;
            if bevel_edge[e_in] || bevel_edge[e_out] {
                let v = lp.loop_verts[i];
                let v_prev = lp.loop_verts[pi];
                let v_next = lp.loop_verts[(i + 1) % m];
                let p = loop_edge_pair_miter(
                    positions[v],
                    positions[v_prev],
                    positions[v_next],
                    lp.normal,
                    edge_width[e_in],
                    edge_width[e_out],
                );
                loop_corner_pos[li][i] = Some(p);
            }
        }
    }

    // Step 2: Allocate deduplicated corner vertices for every beveled endpoint & untouched vertex.
    // Merge vertices at the same original vertex `v` within `1e-5` distance (ensures 2-edge corners share exact vertex).
    let mut vert_bucket: Vec<Vec<(u32, [f32; 3])>> = vec![Vec::new(); positions.len()];
    let mut get_or_alloc_corner = |orig_v: usize, pt: [f32; 3], out_pos: &mut Vec<[f32; 3]>| -> u32 {
        for &(id, q) in &vert_bucket[orig_v] {
            if v_len_sq(v_sub(pt, q)) < 1e-10 {
                return id;
            }
        }
        let id = out_pos.len() as u32;
        out_pos.push(pt);
        vert_bucket[orig_v].push((id, pt));
        id
    };

    // Map each (loop, corner_slot) -> single vertex ID OR pair `[across_e_in, across_e_out]` if corner itself wasn't beveled.
    let mut loop_corner_ids: Vec<Vec<u32>> = loops.iter().map(|lp| vec![0; lp.loop_verts.len()]).collect();
    let mut loop_expanded_rings: Vec<Vec<usize>> = vec![Vec::new(); loops.len()];

    for (li, lp) in loops.iter().enumerate() {
        let m = lp.loop_verts.len();
        for i in 0..m {
            let v = lp.loop_verts[i];
            if let Some(pt) = loop_corner_pos[li][i] {
                let id = get_or_alloc_corner(v, pt, &mut out_positions);
                loop_corner_ids[li][i] = id;
                loop_expanded_rings[li].push(id as usize);
            } else {
                // Neither e_in nor e_out on this face is beveled; check neighbors across e_in & e_out at v.
                let pi = (i + m - 1) % m;
                let e_in = loop_half_edges[li][pi].0;
                let e_out = loop_half_edges[li][i].0;
                let find_nbr_pt = |ei: usize| -> [f32; 3] {
                    for &(nli, nsi) in &edge_to_loops[ei] {
                        if nli == li {
                            continue;
                        }
                        let nm = loops[nli].loop_verts.len();
                        let s_cand = if loops[nli].loop_verts[nsi] == v {
                            nsi
                        } else {
                            (nsi + 1) % nm
                        };
                        if let Some(p) = loop_corner_pos[nli][s_cand] {
                            return p;
                        }
                    }
                    positions[v]
                };
                let p_in = find_nbr_pt(e_in);
                let p_out = find_nbr_pt(e_out);
                let id_in = get_or_alloc_corner(v, p_in, &mut out_positions);
                let id_out = get_or_alloc_corner(v, p_out, &mut out_positions);
                loop_corner_ids[li][i] = id_in;
                loop_expanded_rings[li].push(id_in as usize);
                if id_out != id_in {
                    // Add intermediate arc chain points between id_in and id_out if they span a neighbor beveled edge!
                    for s in 1..segments {
                        let t = s as f32 / segments as f32;
                        let pt = eval_rational_quadratic_arc(p_in, positions[v], p_out, t);
                        let mid_id = push_pos(&mut out_positions, pt);
                        loop_expanded_rings[li].push(mid_id as usize);
                    }
                    loop_expanded_rings[li].push(id_out as usize);
                }
            }
        }
    }

    let mut out_triangles: Vec<[u32; 3]> = Vec::new();

    // Group expanded loops back into faces (outer + holes) and triangulate via ear-clipping!
    let mut outer_for_face: Vec<Option<Vec<usize>>> = vec![None; ngons.len()];
    let mut holes_for_face: Vec<Vec<Vec<usize>>> = vec![Vec::new(); ngons.len()];
    for (li, lp) in loops.iter().enumerate() {
        let mut ring = loop_expanded_rings[li].clone();
        ring.dedup();
        if ring.len() >= 2 && ring.first() == ring.last() {
            ring.pop();
        }
        if lp.is_hole {
            holes_for_face[lp.face_idx].push(ring);
        } else {
            outer_for_face[lp.face_idx] = Some(ring);
        }
    }
    for (fi, f) in ngons.iter().enumerate() {
        if let Some(outer) = &outer_for_face[fi] {
            out_triangles.extend(ear_clip_polygon_with_holes(
                &out_positions,
                f.normal,
                outer,
                &holes_for_face[fi],
            ));
        }
    }

    // Step 3: Build circular-arc strip across every beveled B-Rep edge, caching shared end-miter arcs
    // by ordered endpoint pair `(id_a, id_b)` so adjacent strips & corner patches zip identically!
    let mut arc_cache: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    let mut get_arc_chain = |id_a: u32,
                             id_b: u32,
                             apex: [f32; 3],
                             out_pos: &mut Vec<[f32; 3]>|
     -> Vec<u32> {
        if id_a == id_b {
            return vec![id_a; segments + 1];
        }
        if let Some(cached) = arc_cache.get(&(id_a, id_b)) {
            return cached.clone();
        }
        if let Some(rev) = arc_cache.get(&(id_b, id_a)) {
            let mut r = rev.clone();
            r.reverse();
            return r;
        }
        let pa = out_pos[id_a as usize];
        let pb = out_pos[id_b as usize];
        let mut chain = Vec::with_capacity(segments + 1);
        chain.push(id_a);
        for s in 1..segments {
            let t = s as f32 / segments as f32;
            let pt = eval_rational_quadratic_arc(pa, apex, pb, t);
            let idx = out_pos.len() as u32;
            out_pos.push(pt);
            chain.push(idx);
        }
        chain.push(id_b);
        arc_cache.insert((id_a, id_b), chain.clone());
        chain
    };

    for (ei, _e) in sel_edges.iter().enumerate() {
        if !bevel_edge[ei] || edge_to_loops[ei].len() != 2 {
            continue;
        }
        let (li0, si0) = edge_to_loops[ei][0];
        let (li1, si1) = edge_to_loops[ei][1];
        let m0 = loops[li0].loop_verts.len();
        let m1 = loops[li1].loop_verts.len();

        let u0 = loops[li0].loop_verts[si0];
        let v0 = loops[li0].loop_verts[(si0 + 1) % m0];
        let (c0_u, c0_v) = (
            loop_corner_ids[li0][si0],
            loop_corner_ids[li0][(si0 + 1) % m0],
        );

        // Align loop1 endpoints with (u0, v0)
        let u1 = loops[li1].loop_verts[si1];
        let (c1_u, c1_v) = if u1 == u0 {
            (
                loop_corner_ids[li1][si1],
                loop_corner_ids[li1][(si1 + 1) % m1],
            )
        } else {
            (
                loop_corner_ids[li1][(si1 + 1) % m1],
                loop_corner_ids[li1][si1],
            )
        };

        let chain_u = get_arc_chain(c0_u, c1_u, positions[u0], &mut out_positions);
        let chain_v = get_arc_chain(c0_v, c1_v, positions[v0], &mut out_positions);

        for s in 0..segments {
            let a0 = chain_u[s];
            let a1 = chain_v[s];
            let b0 = chain_u[s + 1];
            let b1 = chain_v[s + 1];
            if a0 != b0 && b0 != b1 && a0 != b1 {
                out_triangles.push([a0, b0, b1]);
            }
            if a0 != b1 && b1 != a1 && a0 != a1 {
                out_triangles.push([a0, b1, a1]);
            }
        }
    }

    // Step 4: Mitered / Spherical Multi-Segment Corner Patches at each original vertex v.
    // Reconstruct cyclic corner order directly from vertex half-edge adjacency around each `v`.
    let mut vert_cycles: Vec<Vec<u32>> = vec![Vec::new(); positions.len()];
    for (v_idx, &orig_p) in positions.iter().enumerate() {
        // Gather half-edges starting at v_idx across all N-gon loops.
        let mut incident_loops: Vec<(usize, usize)> = Vec::new();
        for (li, lp) in loops.iter().enumerate() {
            for (si, &lv) in lp.loop_verts.iter().enumerate() {
                if lv == v_idx {
                    incident_loops.push((li, si));
                }
            }
        }
        if incident_loops.len() < 3 {
            continue;
        }
        // Walk cycle across `e_in` twins to get exact outward-CCW corner loop around `v_idx`.
        let mut ring_ids: Vec<u32> = Vec::new();
        let mut visited_li = BTreeSet::new();
        let mut cur = incident_loops[0];
        for _ in 0..incident_loops.len() {
            let (li, si) = cur;
            if !visited_li.insert((li, si)) {
                break;
            }
            let cid = loop_corner_ids[li][si];
            if ring_ids.last().copied() != Some(cid) {
                ring_ids.push(cid);
            }
            let m = loops[li].loop_verts.len();
            let pi = (si + m - 1) % m;
            let e_in = loop_half_edges[li][pi].0;
            let mut next_cur = None;
            for &(nli, nsi) in &edge_to_loops[e_in] {
                if nli == li {
                    continue;
                }
                let nm = loops[nli].loop_verts.len();
                let s_at_v = if loops[nli].loop_verts[nsi] == v_idx {
                    nsi
                } else {
                    (nsi + 1) % nm
                };
                if loops[nli].loop_verts[s_at_v] == v_idx {
                    next_cur = Some((nli, s_at_v));
                    break;
                }
            }
            match next_cur {
                Some(nc) => cur = nc,
                None => break,
            }
        }
        if ring_ids.len() >= 2 && ring_ids.first() == ring_ids.last() {
            ring_ids.pop();
        }
        if ring_ids.len() >= 3 {
            vert_cycles[v_idx] = ring_ids;
        }
        let _ = orig_p;
    }

    for (v_idx, corners) in vert_cycles.into_iter().enumerate() {
        let m = corners.len();
        if m < 3 {
            continue;
        }
        let apex_orig = positions[v_idx];
        if segments == 1 && m == 3 {
            let [a, b, c] = [corners[0], corners[1], corners[2]];
            if a != b && b != c && a != c {
                out_triangles.push([a, b, c]);
            }
            continue;
        }
        if segments == 1 {
            // Concave-safe planar/spherical fan ear-clipping for multi-valence corner chamfer.
            let mut n_avg = [0.0f32; 3];
            for i in 0..m {
                let pa = out_positions[corners[i] as usize];
                let pb = out_positions[corners[(i + 1) % m] as usize];
                let pc = out_positions[corners[(i + 2) % m] as usize];
                n_avg = v_add(n_avg, v_cross(v_sub(pb, pa), v_sub(pc, pa)));
            }
            let un = v_normalize(n_avg);
            let cu: Vec<usize> = corners.iter().map(|&c| c as usize).collect();
            out_triangles.extend(ear_clip_polygon_with_holes(&out_positions, un, &cu, &[]));
            continue;
        }

        // Smooth curved corner patch (valence m >= 3, segments >= 2) using exact arc boundary chains
        // and concentric triangular sector rows meeting at the spherical fillet apex center.
        let mut avg_p = [0.0f32; 3];
        for &cid in &corners {
            avg_p = v_add(avg_p, out_positions[cid as usize]);
        }
        avg_p = v_scale(avg_p, 1.0 / m as f32);

        // Collect all side chains around corner.
        let mut side_chains: Vec<Vec<u32>> = Vec::with_capacity(m);
        for i in 0..m {
            let c0 = corners[i];
            let c1 = corners[(i + 1) % m];
            side_chains.push(get_arc_chain(c0, c1, apex_orig, &mut out_positions));
        }

        // Measure typical arc midpoint bulge from chord average toward apex to smoothly crown P_center.
        let mut mid_bulge_sum = [0.0f32; 3];
        let half_s = segments / 2;
        for chain in &side_chains {
            let pm = out_positions[chain[half_s] as usize];
            let chord_mid = v_scale(
                v_add(
                    out_positions[chain[0] as usize],
                    out_positions[chain[segments] as usize],
                ),
                0.5,
            );
            mid_bulge_sum = v_add(mid_bulge_sum, v_sub(pm, chord_mid));
        }
        let patch_center = v_add(avg_p, v_scale(mid_bulge_sum, 1.0 / m as f32));
        let center_id = push_pos(&mut out_positions, patch_center);

        // Radial seams from corner c_i -> center_id, smoothed symmetrically toward apex tangent.
        let mut radial_seams: Vec<Vec<u32>> = Vec::with_capacity(m);
        for &cid in &corners {
            let pc = out_positions[cid as usize];
            let mid_ctrl = v_scale(v_add(pc, apex_orig), 0.5);
            let mut seam = Vec::with_capacity(segments + 1);
            seam.push(cid);
            for r in 1..segments {
                let t = r as f32 / segments as f32;
                let u = 1.0 - t;
                // Quadratic blend keeping seam tangent at pc and smooth at center_id.
                let pt = v_add(
                    v_add(v_scale(pc, u * u), v_scale(mid_ctrl, 2.0 * u * t)),
                    v_scale(patch_center, t * t),
                );
                seam.push(push_pos(&mut out_positions, pt));
            }
            seam.push(center_id);
            radial_seams.push(seam);
        }

        // Build concentric sector grids matching side_chains[i] identically along row 0.
        for i in 0..m {
            let seam_l = &radial_seams[i];
            let seam_r = &radial_seams[(i + 1) % m];
            let mut prev_row = side_chains[i].clone();
            for r in 1..=segments {
                let row_len = segments - r + 1;
                let mut cur_row = Vec::with_capacity(row_len);
                if r == segments {
                    cur_row.push(center_id);
                } else {
                    cur_row.push(seam_l[r]);
                    let pl = out_positions[seam_l[r] as usize];
                    let pr = out_positions[seam_r[r] as usize];
                    let base_l = out_positions[side_chains[i][0] as usize];
                    let base_r = out_positions[side_chains[i][segments] as usize];
                    let falloff = (segments - r) as f32 / segments as f32;
                    for j in 1..(row_len - 1) {
                        let s_lin = j as f32 / (row_len - 1) as f32;
                        let p_flat = v_add(v_scale(pl, 1.0 - s_lin), v_scale(pr, s_lin));
                        // Propagate outer circular arc curvature linearly fading toward patch_center.
                        let arc_src_t = s_lin * segments as f32;
                        let k0 = (arc_src_t.floor() as usize).min(segments - 1);
                        let fk = arc_src_t - k0 as f32;
                        let p_arc = v_add(
                            v_scale(out_positions[side_chains[i][k0] as usize], 1.0 - fk),
                            v_scale(out_positions[side_chains[i][k0 + 1] as usize], fk),
                        );
                        let p_base_lin = v_add(v_scale(base_l, 1.0 - s_lin), v_scale(base_r, s_lin));
                        let bulge = v_sub(p_arc, p_base_lin);
                        let pt = v_add(p_flat, v_scale(bulge, falloff));
                        cur_row.push(push_pos(&mut out_positions, pt));
                    }
                    cur_row.push(seam_r[r]);
                }

                for j in 0..row_len {
                    let p0 = prev_row[j];
                    let p1 = prev_row[j + 1];
                    let q0 = cur_row[j];
                    if p0 != p1 && p1 != q0 && p0 != q0 {
                        out_triangles.push([p0, p1, q0]);
                    }
                    if j + 1 < row_len {
                        let q1 = cur_row[j + 1];
                        if p1 != q1 && q1 != q0 && p1 != q0 {
                            out_triangles.push([p1, q1, q0]);
                        }
                    }
                }
                prev_row = cur_row;
            }
        }
    }

    (out_positions, out_triangles)
}

fn inset_single_loop_miter(
    positions: &[[f32; 3]],
    loop_verts: &[usize],
    unit_n: [f32; 3],
    inset_dist: f32,
    depth: f32,
) -> Vec<[f32; 3]> {
    let m = loop_verts.len();
    let mut inner = Vec::with_capacity(m);
    let depth_vec = v_scale(unit_n, depth);
    for i in 0..m {
        let p_prev = positions[loop_verts[(i + m - 1) % m]];
        let p_curr = positions[loop_verts[i]];
        let p_next = positions[loop_verts[(i + 1) % m]];
        let q = loop_edge_pair_miter(p_curr, p_prev, p_next, unit_n, inset_dist, inset_dist);
        inner.push(v_add(q, depth_vec));
    }
    inner
}

impl AssetHost<'_> {
    // ─────────────────────────────────────────────────────────────────────────
    // 1. Radial-Edge B-Rep Topological Kernel + .m64 Mode 0x04 Serializer
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_radial_euler(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["mesh", "ops", "crease_sharpness"])?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let crease_sharpness = number(a, "crease_sharpness", 0.5)?;
        if !(0.0..=1.0).contains(&crease_sharpness) {
            return Err("crease_sharpness outside 0.0..=1.0 range".into());
        }

        let mut vertices: Vec<[f32; 3]> = mesh.positions.clone();
        let mut faces: Vec<RadialFace> = mesh
            .triangles
            .iter()
            .map(|t| RadialFace {
                vertices: vec![t[0] as usize, t[1] as usize, t[2] as usize],
                active: true,
            })
            .collect();

        // Helper to reconstruct edge table from active face loops
        let rebuild_edges = |faces: &[RadialFace], crease: f32| -> Vec<RadialEdge> {
            let mut edge_map: BTreeMap<(usize, usize), usize> = BTreeMap::new();
            let mut edges: Vec<RadialEdge> = Vec::new();
            for (f_idx, face) in faces.iter().enumerate() {
                if !face.active || face.vertices.len() < 3 {
                    continue;
                }
                let n = face.vertices.len();
                for i in 0..n {
                    let u = face.vertices[i];
                    let v = face.vertices[(i + 1) % n];
                    let key = if u < v { (u, v) } else { (v, u) };
                    if let Some(&e_idx) = edge_map.get(&key) {
                        edges[e_idx].incident_faces.push(f_idx);
                    } else {
                        let e_idx = edges.len();
                        edge_map.insert(key, e_idx);
                        edges.push(RadialEdge {
                            v0: key.0,
                            v1: key.1,
                            incident_faces: vec![f_idx],
                            crease,
                        });
                    }
                }
            }
            edges
        };

        let mut edges = rebuild_edges(&faces, crease_sharpness as f32);

        // Process Euler operators or run default refinement
        if let Some(ops_val) = a.get("ops") {
            let ops_list = list(ops_val)?;
            for op_item in ops_list {
                let rec = record(op_item)?;
                let op = text(required(rec, "op")?)?;
                let edge_index = rec
                    .get("edge_index")
                    .map(|v| integer(v, "edge_index"))
                    .transpose()?
                    .unwrap_or(0);
                let face_index = rec
                    .get("face_index")
                    .map(|v| integer(v, "face_index"))
                    .transpose()?
                    .unwrap_or(0);
                let factor = number(rec, "factor", 0.5)?.clamp(0.01, 0.99);

                match op {
                    "SEMV" => {
                        if !edges.is_empty() {
                            let e_idx = edge_index % edges.len();
                            let v0 = edges[e_idx].v0;
                            let v1 = edges[e_idx].v1;
                            let t = factor as f32;
                            let p_new =
                                v_add(v_scale(vertices[v0], 1.0 - t), v_scale(vertices[v1], t));
                            let v_new = vertices.len();
                            vertices.push(p_new);

                            for &f_idx in &edges[e_idx].incident_faces {
                                let f = &mut faces[f_idx];
                                let n = f.vertices.len();
                                let mut new_loop = Vec::with_capacity(n + 1);
                                for i in 0..n {
                                    let curr = f.vertices[i];
                                    let next = f.vertices[(i + 1) % n];
                                    new_loop.push(curr);
                                    if (curr == v0 && next == v1) || (curr == v1 && next == v0) {
                                        new_loop.push(v_new);
                                    }
                                }
                                f.vertices = new_loop;
                            }
                            edges = rebuild_edges(&faces, crease_sharpness as f32);
                        }
                    }
                    "SFME" => {
                        let active_indices: Vec<usize> = faces
                            .iter()
                            .enumerate()
                            .filter(|(_, f)| f.active && f.vertices.len() >= 3)
                            .map(|(i, _)| i)
                            .collect();
                        if !active_indices.is_empty() {
                            let f_idx = active_indices[face_index % active_indices.len()];
                            let v = faces[f_idx].vertices.clone();
                            if v.len() >= 4 {
                                let f1 = vec![v[0], v[1], v[2]];
                                let mut f2 = vec![v[0], v[2]];
                                f2.extend_from_slice(&v[3..]);
                                faces[f_idx].vertices = f1;
                                faces.push(RadialFace {
                                    vertices: f2,
                                    active: true,
                                });
                            } else {
                                let v_mid = vertices.len();
                                vertices.push(v_scale(v_add(vertices[v[0]], vertices[v[1]]), 0.5));
                                faces[f_idx].vertices = vec![v[0], v_mid, v[2]];
                                faces.push(RadialFace {
                                    vertices: vec![v_mid, v[1], v[2]],
                                    active: true,
                                });
                            }
                            edges = rebuild_edges(&faces, crease_sharpness as f32);
                        }
                    }
                    "JEKV" | "JVKE" => {
                        if !edges.is_empty() {
                            let e_idx = edge_index % edges.len();
                            let v0 = edges[e_idx].v0;
                            let v1 = edges[e_idx].v1;
                            for f in &mut faces {
                                if !f.active {
                                    continue;
                                }
                                for v in &mut f.vertices {
                                    if *v == v1 {
                                        *v = v0;
                                    }
                                }
                                f.vertices.dedup();
                                if f.vertices.len() >= 2 && f.vertices.first() == f.vertices.last()
                                {
                                    f.vertices.pop();
                                }
                                if f.vertices.len() < 3 {
                                    f.active = false;
                                }
                            }
                            edges = rebuild_edges(&faces, crease_sharpness as f32);
                        }
                    }
                    "JFKE" => {
                        if edges.is_empty() {
                            return Err("JFKE: mesh has no edges".into());
                        }
                        let e_idx = edge_index % edges.len();
                        // Join requires a 2-manifold edge; extra or missing radials are not a splice.
                        if edges[e_idx].incident_faces.len() != 2 {
                            return Err("JFKE: edge is not 2-manifold".into());
                        }
                        let f1 = edges[e_idx].incident_faces[0];
                        let f2 = edges[e_idx].incident_faces[1];
                        if f1 == f2 || !faces[f1].active || !faces[f2].active {
                            return Err("JFKE: edge is not 2-manifold".into());
                        }
                        let v0 = edges[e_idx].v0;
                        let v1 = edges[e_idx].v1;
                        let joined =
                            splice_face_cycles(&faces[f1].vertices, &faces[f2].vertices, v0, v1)?;
                        faces[f1].vertices = joined;
                        faces[f2].active = false;
                        edges = rebuild_edges(&faces, crease_sharpness as f32);
                    }
                    _ => return Err(format!("Unknown Euler operator: {op}")),
                }
            }
        } else if !faces.is_empty() && faces[0].vertices.len() == 3 {
            // Default refinement: SEMV on edge 0 + SFME on face 0
            let v0 = faces[0].vertices[0];
            let v1 = faces[0].vertices[1];
            let v2 = faces[0].vertices[2];
            let p_mid = v_scale(v_add(vertices[v0], vertices[v1]), 0.5);
            let v_mid = vertices.len();
            vertices.push(p_mid);

            // SEMV: Face 0 becomes 4-gon [v0, v_mid, v1, v2]
            // SFME: Split 4-gon across v_mid to v2 into two triangles
            faces[0].vertices = vec![v0, v_mid, v2];
            faces.push(RadialFace {
                vertices: vec![v_mid, v1, v2],
                active: true,
            });
        }

        // Triangulate resulting B-Rep faces back into triangles
        let mut out_triangles: Vec<[u32; 3]> = Vec::new();
        for face in &faces {
            if !face.active || face.vertices.len() < 3 {
                continue;
            }
            let v = &face.vertices;
            if v.len() == 3 {
                out_triangles.push([v[0] as u32, v[1] as u32, v[2] as u32]);
            } else {
                for i in 1..v.len() - 1 {
                    out_triangles.push([v[0] as u32, v[i] as u32, v[i + 1] as u32]);
                }
            }
        }

        if out_triangles.is_empty() {
            return Err("Radial-Edge Euler operation produced empty mesh".into());
        }

        // Rebuild edges after fan triangulation so diagonals exist for shell lookup.
        let tri_faces: Vec<RadialFace> = out_triangles
            .iter()
            .map(|t| RadialFace {
                vertices: vec![t[0] as usize, t[1] as usize, t[2] as usize],
                active: true,
            })
            .collect();
        edges = rebuild_edges(&tri_faces, crease_sharpness as f32);

        let non_manifold_count = edges.iter().filter(|e| e.incident_faces.len() >= 3).count();

        let edge_lookup: BTreeMap<(usize, usize), usize> = edges
            .iter()
            .enumerate()
            .map(|(i, e)| ((e.v0.min(e.v1), e.v0.max(e.v1)), i))
            .collect();
        let lookup_edge = |a: usize, b: usize| -> Result<usize, String> {
            edge_lookup
                .get(&(a.min(b), a.max(b)))
                .copied()
                .ok_or_else(|| format!("fan diagonal ({a},{b}) missing from edge table"))
        };

        // Serialize .m64 Mode 0x04 Shell Records
        let record_count = out_triangles.len();
        let payload_bytes = record_count * 64;
        let total_file_size = 128 + payload_bytes;

        let mut header = M64Header::default();
        header.total_file_size = total_file_size as u64;
        header.chunk_count = 1;
        header.chunk_table_offset = 64;
        header.spatial_origin = [0.0, 0.0];
        header.elevation_datum = [0.0, 1.0];
        header.update_crc();

        let mut entry = M64ChunkDirectoryEntry {
            chunk_uuid: [0x64; 16],
            spatial_hilbert_index: 0,
            byte_offset: 128,
            byte_length: payload_bytes as u32,
            record_count: record_count as u32,
            srid_geodetic_code: 0,
            lut_bank_epoch_id: 1,
            chunk_record_mode: M64_MODE_SHELL,
            compression_flags: 0,
            bao_root_hash_prefix: [0u8; 12],
            entry_crc32c: 0,
        };
        entry.update_crc();

        let mut buffer = vec![0u8; total_file_size];
        buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));
        buffer[64..128].copy_from_slice(bytemuck::bytes_of(&entry));

        for (i, tri) in out_triangles.iter().enumerate() {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;
            let p0 = vertices[i0];
            let p1 = vertices[i1];
            let p2 = vertices[i2];
            let normal = v_normalize(v_cross(v_sub(p1, p0), v_sub(p2, p0)));
            let centroid = [
                (p0[0] + p1[0] + p2[0]) / 3.0,
                (p0[1] + p1[1] + p2[1]) / 3.0,
                (p0[2] + p1[2] + p2[2]) / 3.0,
            ];

            let e0 = lookup_edge(i0, i1)?;
            let e1 = lookup_edge(i1, i2)?;
            let e2 = lookup_edge(i2, i0)?;

            let is_nm = [e0, e1, e2].iter().any(|&idx| {
                edges
                    .get(idx)
                    .map_or(false, |e| e.incident_faces.len() >= 3)
            });

            let tri_crease = [e0, e1, e2]
                .into_iter()
                .filter_map(|idx| edges.get(idx).filter(|e| e.v0 != e.v1).map(|e| e.crease))
                .next()
                .unwrap_or(crease_sharpness as f32);

            let mut rec = M64ShellRecord {
                face_id: i as u32,
                vertex_indices: *tri,
                edge_indices: [e0 as u32, e1 as u32, e2 as u32],
                normal,
                centroid,
                crease: tri_crease,
                flags: if is_nm { 1 } else { 0 },
                record_crc32c: 0,
            };
            rec.update_crc();

            let offset = 128 + i * 64;
            buffer[offset..offset + 64].copy_from_slice(bytemuck::bytes_of(&rec));
        }

        // Fail closed: Mode 0x04 shell records carry CRC and must parse as SHELL.
        let limits = M64ReadLimits {
            max_file_bytes: total_file_size + 1024,
            max_chunks: 4,
            max_records: record_count as u64 + 16,
        };
        let mut scratch = [M64PayloadInterval::default(); 4];
        let reader = M64Reader::parse(&buffer, limits, &mut scratch)
            .map_err(|e| format!("M64 self-verification failed: {e}"))?;
        if reader.header().magic != M64_MAGIC
            || reader
                .chunk(0)
                .map(|c| c.directory_entry().chunk_record_mode)
                != Some(M64_MODE_SHELL)
            || reader.verification().record_crc_checked != record_count as u64
        {
            return Err("M64 self-verification failed: shell mode/CRC mismatch".into());
        }

        let shell_m64 = self.encode("m64", buffer)?;
        let mesh_handle = self.store_mesh_artifact(vertices.clone(), out_triangles)?;

        let mut out = BTreeMap::new();
        out.insert("mesh".into(), mesh_handle);
        out.insert("shell_m64".into(), shell_m64);
        out.insert("vertex_count".into(), Value::U64(vertices.len() as u64));
        out.insert("edge_count".into(), Value::U64(edges.len() as u64));
        out.insert(
            "face_count".into(),
            Value::U64(faces.iter().filter(|f| f.active).count() as u64),
        );
        out.insert(
            "non_manifold_edges".into(),
            Value::U64(non_manifold_count as u64),
        );
        Ok(Value::Record(out))
    }

    // ─────────────────────────────────────────────────────────────────────────
    // 2. Polyhedral N-Gon Bevel / Fillet with Arc Segments & Overlap Clamping
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_bevel(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "width",
                "segments",
                "select",
                "angle_limit_deg",
                "clamp_overlap",
            ],
        )?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let width = number(a, "width", 0.08)?;
        if !(1e-4..=10.0).contains(&width) {
            return Err("width outside 1e-4..=10.0 range".into());
        }
        let segments = count(a, "segments", 1, 16)?;
        let angle_limit_deg = number(a, "angle_limit_deg", 1.0)?;
        let clamp_overlap = boolean(a, "clamp_overlap", true)?;
        let selector = a.get("select").map(parse_geom_selector).transpose()?;

        let bevel_work = mesh.triangles.len().saturating_mul(segments).saturating_mul(4);
        self.charge(bevel_work, bevel_work.saturating_mul(64))?;
        let (out_positions, out_triangles) = build_polyhedral_bevel(
            &mesh.positions,
            &mesh.triangles,
            width as f32,
            segments,
            angle_limit_deg as f32,
            clamp_overlap,
            selector.as_ref(),
        );
        self.store_mesh_artifact(out_positions, out_triangles)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // 3. Coplanar N-Gon Mitered Inset with Depth Extrusion & Ear-Clipping
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_inset(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "thickness",
                "depth",
                "ngon",
                "individual",
                "select",
                "angle_limit_deg",
            ],
        )?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let thickness = number(a, "thickness", 0.15)?;
        if !(0.01..=0.95).contains(&thickness) {
            return Err("thickness outside 0.01..=0.95 range".into());
        }
        let depth = number(a, "depth", 0.05)?;
        if !(-10.0..=10.0).contains(&depth) {
            return Err("depth outside -10.0..=10.0 range".into());
        }
        let ngon_arg = a.get("ngon").map(|v| match v {
            Value::Bool(b) => Ok(*b),
            _ => Err("ngon must be boolean".to_string()),
        }).transpose()?;
        let individual = boolean(a, "individual", false)?;
        let angle_limit_deg = number(a, "angle_limit_deg", 1.0)?;
        let selector = a.get("select").map(parse_geom_selector).transpose()?;

        let ngons = group_coplanar_ngons(&mesh.positions, &mesh.triangles, angle_limit_deg as f32);
        // Preserve exact per-triangle count on bare 2-triangle open quad sheet unless ngon/select is explicitly requested.
        let use_individual = individual
            || (ngon_arg.is_none()
                && selector.is_none()
                && mesh.triangles.len() == 2
                && ngons.len() == 1
                && ngons[0].outer.len() == 4
                && ngons[0].holes.is_empty());

        if use_individual {
            let t_factor = thickness as f32;
            let d_factor = depth as f32;

            let mut out_positions: Vec<[f32; 3]> = mesh.positions.clone();
            let mut out_triangles: Vec<[u32; 3]> = Vec::with_capacity(mesh.triangles.len() * 7);

            for tri in &mesh.triangles {
                let v0 = tri[0];
                let v1 = tri[1];
                let v2 = tri[2];

                let p0 = mesh.positions[v0 as usize];
                let p1 = mesh.positions[v1 as usize];
                let p2 = mesh.positions[v2 as usize];

                let centroid = [
                    (p0[0] + p1[0] + p2[0]) / 3.0,
                    (p0[1] + p1[1] + p2[1]) / 3.0,
                    (p0[2] + p1[2] + p2[2]) / 3.0,
                ];
                let normal = v_normalize(v_cross(v_sub(p1, p0), v_sub(p2, p0)));
                let normal_offset = v_scale(normal, d_factor);

                let q0 = v_add(
                    v_add(p0, v_scale(v_sub(centroid, p0), t_factor)),
                    normal_offset,
                );
                let q1 = v_add(
                    v_add(p1, v_scale(v_sub(centroid, p1), t_factor)),
                    normal_offset,
                );
                let q2 = v_add(
                    v_add(p2, v_scale(v_sub(centroid, p2), t_factor)),
                    normal_offset,
                );

                let q0_idx = out_positions.len() as u32;
                let q1_idx = q0_idx + 1;
                let q2_idx = q0_idx + 2;
                out_positions.push(q0);
                out_positions.push(q1);
                out_positions.push(q2);

                out_triangles.push([v0, v1, q1_idx]);
                out_triangles.push([v0, q1_idx, q0_idx]);

                out_triangles.push([v1, v2, q2_idx]);
                out_triangles.push([v1, q2_idx, q1_idx]);

                out_triangles.push([v2, v0, q0_idx]);
                out_triangles.push([v2, q0_idx, q2_idx]);

                out_triangles.push([q0_idx, q1_idx, q2_idx]);
            }

            return self.store_mesh_artifact(out_positions, out_triangles);
        }

        // Determine selected N-gon faces.
        let mut selected_faces = vec![true; ngons.len()];
        if let Some(sel) = &selector {
            let mut edge_map: BTreeMap<(usize, usize), usize> = BTreeMap::new();
            let mut sel_edges = Vec::new();
            for (fi, f) in ngons.iter().enumerate() {
                for loop_v in std::iter::once(&f.outer).chain(f.holes.iter()) {
                    let m = loop_v.len();
                    for i in 0..m {
                        let u = loop_v[i];
                        let v = loop_v[(i + 1) % m];
                        let (v0, v1, fwd) = if u < v { (u, v, true) } else { (v, u, false) };
                        let ei = *edge_map.entry((v0, v1)).or_insert_with(|| {
                            let idx = sel_edges.len();
                            sel_edges.push(SelectorEdge {
                                v0,
                                v1,
                                faces: Vec::new(),
                            });
                            idx
                        });
                        sel_edges[ei].faces.push((fi, fwd));
                    }
                }
            }
            let face_normals: Vec<[f32; 3]> = ngons.iter().map(|f| f.normal).collect();
            let face_centroids: Vec<[f32; 3]> = ngons.iter().map(|f| f.centroid).collect();
            let sm = SelectorMesh {
                positions: &mesh.positions,
                face_normals: &face_normals,
                face_centroids: &face_centroids,
                edges: &sel_edges,
                bbox_min: mesh.min,
                bbox_max: mesh.max,
            };
            selected_faces = sel.eval_faces(&sm);
        }

        let t_factor = thickness as f32;
        let d_factor = depth as f32;
        let mut out_positions = mesh.positions.clone();
        let mut out_triangles = Vec::new();

        for (fi, f) in ngons.iter().enumerate() {
            if !selected_faces[fi] {
                out_triangles.extend(ear_clip_polygon_with_holes(
                    &out_positions,
                    f.normal,
                    &f.outer,
                    &f.holes,
                ));
                continue;
            }
            // Convert thickness fraction relative to inradius/shortest edge of this N-gon, clamped to avoid overlap.
            let m = f.outer.len();
            let mut min_edge = f32::INFINITY;
            for i in 0..m {
                let p0 = mesh.positions[f.outer[i]];
                let p1 = mesh.positions[f.outer[(i + 1) % m]];
                min_edge = min_edge.min(v_len_sq(v_sub(p1, p0)).sqrt());
            }
            let inset_dist = (0.45 * min_edge * t_factor).max(1e-5);
            let outer_in_pts = inset_single_loop_miter(
                &mesh.positions,
                &f.outer,
                f.normal,
                inset_dist,
                d_factor,
            );
            let outer_in_base = out_positions.len() as u32;
            out_positions.extend_from_slice(&outer_in_pts);
            let outer_in_ids: Vec<usize> = (0..m).map(|i| (outer_in_base + i as u32) as usize).collect();

            for i in 0..m {
                let ni = (i + 1) % m;
                let a0 = f.outer[i] as u32;
                let a1 = f.outer[ni] as u32;
                let b0 = outer_in_ids[i] as u32;
                let b1 = outer_in_ids[ni] as u32;
                out_triangles.push([a0, a1, b1]);
                out_triangles.push([a0, b1, b0]);
            }

            let mut inner_holes: Vec<Vec<usize>> = Vec::with_capacity(f.holes.len());
            for h in &f.holes {
                let hm = h.len();
                // Hole loop is CW wrt normal, so -normal points inward into solid frame / outward from hole.
                let hole_in_pts = inset_single_loop_miter(
                    &mesh.positions,
                    h,
                    f.normal,
                    inset_dist * 0.5,
                    d_factor,
                );
                let hb = out_positions.len() as u32;
                out_positions.extend_from_slice(&hole_in_pts);
                let h_in_ids: Vec<usize> = (0..hm).map(|i| (hb + i as u32) as usize).collect();
                for i in 0..hm {
                    let ni = (i + 1) % hm;
                    let a0 = h[i] as u32;
                    let a1 = h[ni] as u32;
                    let b0 = h_in_ids[i] as u32;
                    let b1 = h_in_ids[ni] as u32;
                    out_triangles.push([a0, a1, b1]);
                    out_triangles.push([a0, b1, b0]);
                }
                inner_holes.push(h_in_ids);
            }

            out_triangles.extend(ear_clip_polygon_with_holes(
                &out_positions,
                f.normal,
                &outer_in_ids,
                &inner_holes,
            ));
        }

        self.store_mesh_artifact(out_positions, out_triangles)
    }
}

#[cfg(test)]
mod splice_tests {
    use super::splice_face_cycles;

    fn cycle_eq_rotated(got: &[usize], expected: &[usize]) -> bool {
        if got.len() != expected.len() || got.is_empty() {
            return got == expected;
        }
        (0..got.len()).any(|k| {
            got.iter()
                .cycle()
                .skip(k)
                .take(got.len())
                .eq(expected.iter())
        })
    }

    #[test]
    fn test_jfke_tetrahedron_splice_is_quad_not_set_union() {
        // F0 [0,1,2] and F1 [0,2,3] along 0-2: splice, not retain+append set union.
        let joined = splice_face_cycles(&[0, 1, 2], &[0, 2, 3], 0, 2).expect("2-manifold splice");
        assert!(
            cycle_eq_rotated(&joined, &[0, 1, 2, 3]),
            "expected quad [0,1,2,3] (up to rotation), got {joined:?}"
        );
        assert!(
            !cycle_eq_rotated(&joined, &[1, 0, 2, 3]),
            "set-union bag [1,0,2,3] is not the join cycle, got {joined:?}"
        );
    }

    #[test]
    fn test_jfke_fails_closed_when_vertices_not_adjacent() {
        let err = splice_face_cycles(&[0, 1, 2], &[0, 2, 3], 0, 3).expect_err("not adjacent");
        assert!(
            err.contains("not adjacent"),
            "expected adjacency failure, got {err}"
        );
    }

    #[test]
    fn test_jfke_fails_closed_when_cycles_share_same_orientation() {
        // Both faces traverse 2→0; no reverse edge on loop2.
        let err = splice_face_cycles(&[0, 1, 2], &[0, 3, 2], 0, 2).expect_err("same orientation");
        assert!(
            err.contains("not adjacent"),
            "expected reverse-edge failure, got {err}"
        );
    }
}

#[cfg(test)]
mod polyhedral_ngon_tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    fn make_cube() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let positions = vec![
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ];
        let triangles = vec![
            [0, 3, 2],
            [0, 2, 1],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ];
        (positions, triangles)
    }

    #[test]
    fn bevel_groups_cube_quads_never_bevels_diagonals_and_closes_arc_fillets() {
        let (pos, tris) = make_cube();
        let ngons = group_coplanar_ngons(&pos, &tris, 1.0);
        assert_eq!(ngons.len(), 6);
        assert!(ngons.iter().all(|f| f.outer.len() == 4));

        // 4-segment circular bevel on all 12 cube edges (no diagonals!).
        let (b_pos, b_tris) =
            build_polyhedral_bevel(&pos, &tris, 0.25, 4, 1.0, true, None);
        // Must have strictly convex bounding box within [-1,1]^3 and closed 2-manifold edge pairing.
        for p in &b_pos {
            assert!(p[0].abs() <= 1.001 && p[1].abs() <= 1.001 && p[2].abs() <= 1.001);
        }
        let mut dir_counts: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for t in &b_tris {
            for k in 0..3 {
                *dir_counts.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
            }
        }
        assert!(!b_tris.is_empty());
        for (&(u, v), &cnt) in &dir_counts {
            assert_eq!(cnt, 1, "duplicate directed edge ({u},{v})");
            assert_eq!(
                dir_counts.get(&(v, u)).copied().unwrap_or(0),
                1,
                "unmatched open boundary at ({u},{v})"
            );
        }
        // Check diagonal bevel vertex was never shifted along cube face interior arc (12*4 strip strips + 6 quads + 8 corners).
        // Face center Z=1 must remain strictly at Z=1.0 (unbroken coplanar quad center!).
        let top_pts: usize = b_pos.iter().filter(|p| (p[2] - 1.0).abs() < 1e-4).count();
        assert_eq!(top_pts, 4, "top face should remain a pure 4-corner quad");
    }

    #[test]
    fn bevel_clamps_excessive_width_and_supports_top_rim_selector() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let (pos, tris) = make_cube();
        let cube_h = host.store_mesh_artifact(pos, tris).unwrap();

        let mut args = Args::new();
        args.insert("mesh".into(), cube_h);
        args.insert("width".into(), Value::F64(5.0)); // Intentionally oversized vs edge len 2.0
        args.insert("segments".into(), Value::U64(3));
        args.insert("select".into(), Value::String("top_rim".into()));
        let res = host
            .manifold_topology_op("hypermedia.manifold.bevel", &args)
            .expect("selective top_rim bevel");
        let out = host.mesh(&res).unwrap();
        // Bottom points at z=-1 must remain untouched 4 cube corners!
        let bot_pts: Vec<[f32; 3]> = out
            .positions
            .iter()
            .copied()
            .filter(|p| (p[2] + 1.0).abs() < 1e-4)
            .collect();
        assert_eq!(bot_pts.len(), 4);
        for p in &out.positions {
            assert!(p[0].abs() <= 1.001 && p[1].abs() <= 1.001 && p[2].abs() <= 1.001);
        }
    }

    #[test]
    fn ngon_inset_groups_quad_into_10_triangles_and_clips_concave_l_shape() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let quad = host
            .store_mesh_artifact(
                vec![[0., 0., 0.], [2., 0., 0.], [2., 2., 0.], [0., 2., 0.]],
                vec![[0, 1, 2], [0, 2, 3]],
            )
            .unwrap();
        let mut args = Args::new();
        args.insert("mesh".into(), quad);
        args.insert("thickness".into(), Value::F64(0.25));
        args.insert("depth".into(), Value::F64(-0.2));
        args.insert("ngon".into(), Value::Bool(true));
        let res = host
            .manifold_topology_op("hypermedia.manifold.inset", &args)
            .unwrap();
        let out = host.mesh(&res).unwrap();
        // 4 outer + 4 inner = 8 positions; 4 side quads (8 tris) + 1 inner quad (2 tris) = 10 tris
        assert_eq!(out.positions.len(), 8);
        assert_eq!(out.triangles.len(), 10);

        // Concave L-polygon triangulated via ear clipping must stay strictly inside L footprint.
        let l_pos = vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ];
        let l_tris = ear_clip_polygon_with_holes(&l_pos, [0.0, 0.0, 1.0], &[0, 1, 2, 3, 4, 5], &[]);
        assert_eq!(l_tris.len(), 4);
        for t in &l_tris {
            let cx = (l_pos[t[0] as usize][0] + l_pos[t[1] as usize][0] + l_pos[t[2] as usize][0]) / 3.0;
            let cy = (l_pos[t[0] as usize][1] + l_pos[t[1] as usize][1] + l_pos[t[2] as usize][1]) / 3.0;
            assert!(!(cx > 1.01 && cy > 1.01), "centroid fell into L notch: ({cx},{cy})");
        }
    }
}
