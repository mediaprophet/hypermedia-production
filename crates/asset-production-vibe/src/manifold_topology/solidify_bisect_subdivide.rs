//! Two-sided shell solidification with even-thickness mitered corner offset,
//! planar bisection with oriented closed-polyloop chaining & ear-clipping caps (concave & holes),
//! and Catmull-Clark subdivision with semi-sharp creases.

use super::radial_bevel_inset::{ear_clip_polygon_with_holes, plane_basis, polygon_signed_area_2d};
use super::{v_add, v_cross, v_dot, v_len_sq, v_normalize, v_scale, v_sub};
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
use vibe::Value;

/// Angle-weighted smooth vertex normals + per-vertex incident face unit normals for miter scaling.
fn compute_angle_weighted_normals(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
) -> (Vec<[f32; 3]>, Vec<Vec<[f32; 3]>>) {
    let nv = positions.len();
    let mut accum = vec![[0.0f32; 3]; nv];
    let mut vert_face_normals: Vec<Vec<[f32; 3]>> = vec![Vec::new(); nv];
    for tri in triangles {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= nv || i1 >= nv || i2 >= nv {
            continue;
        }
        let p = [positions[i0], positions[i1], positions[i2]];
        let cross = v_cross(v_sub(p[1], p[0]), v_sub(p[2], p[0]));
        if v_len_sq(cross) <= 1e-16 {
            continue;
        }
        let fn_unit = v_normalize(cross);
        for k in 0..3 {
            let e1 = v_normalize(v_sub(p[(k + 1) % 3], p[k]));
            let e2 = v_normalize(v_sub(p[(k + 2) % 3], p[k]));
            let angle = v_dot(e1, e2).clamp(-1.0, 1.0).acos();
            let vi = tri[k] as usize;
            accum[vi] = v_add(accum[vi], v_scale(fn_unit, angle));
            vert_face_normals[vi].push(fn_unit);
        }
    }
    let unit_norms = accum
        .into_iter()
        .map(|a| {
            if v_len_sq(a) > 1e-16 {
                v_normalize(a)
            } else {
                [0.0, 1.0, 0.0]
            }
        })
        .collect();
    (unit_norms, vert_face_normals)
}

fn point_in_poly_2d(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        if ((a[1] > p[1]) != (b[1] > p[1]))
            && (p[0] < (b[0] - a[0]) * (p[1] - a[1]) / ((b[1] - a[1]) + 1e-30) + a[0])
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn chain_cut_boundary_loops(
    directed_edges: &[(u32, u32)],
    positions: &[[f32; 3]],
    desired_n: [f32; 3],
) -> Vec<Vec<usize>> {
    if directed_edges.is_empty() {
        return Vec::new();
    }
    let mut adj: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &(u, v) in directed_edges {
        adj.entry(u).or_default().push(v);
    }
    let (u_ax, v_ax) = plane_basis(desired_n);
    let mut loops = Vec::new();

    while let Some((&start, nexts)) = adj.iter().find(|(_, vs)| !vs.is_empty()) {
        let first_next = nexts[0];
        adj.get_mut(&start).unwrap().remove(0);
        let mut cycle = vec![start as usize];
        let mut prev = start;
        let mut curr = first_next;
        let mut closed = false;
        let mut guard = 0usize;

        while guard <= directed_edges.len() + 2 {
            guard += 1;
            if curr == start {
                closed = true;
                break;
            }
            cycle.push(curr as usize);
            let Some(cands) = adj.get_mut(&curr) else {
                break;
            };
            if cands.is_empty() {
                break;
            }
            let pick = if cands.len() == 1 {
                0
            } else {
                let in_dir = v_normalize(v_sub(positions[curr as usize], positions[prev as usize]));
                let in_ang = v_dot(in_dir, v_ax).atan2(v_dot(in_dir, u_ax));
                let mut best_i = 0usize;
                let mut best_turn = f32::INFINITY;
                for (ci, &nxt) in cands.iter().enumerate() {
                    let out_dir =
                        v_normalize(v_sub(positions[nxt as usize], positions[curr as usize]));
                    let mut diff =
                        v_dot(out_dir, v_ax).atan2(v_dot(out_dir, u_ax)) - in_ang;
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
            let next = cands.remove(pick);
            prev = curr;
            curr = next;
        }

        if closed && cycle.len() >= 3 {
            loops.push(cycle);
        }
    }
    loops
}

impl AssetHost<'_> {
    // ─────────────────────────────────────────────────────────────────────────
    // 4. Two-Sided Shell Solidification with Even-Thickness Mitered Corner Offset
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_solidify(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["mesh", "thickness", "offset", "even_thickness"])?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let thickness = number(a, "thickness", 0.1)?;
        if !(-10.0..=10.0).contains(&thickness) || thickness.abs() < 1e-6 {
            return Err("thickness outside non-zero -10.0..=10.0 range".into());
        }
        let offset = number(a, "offset", -1.0)?;
        if !(-1.0..=1.0).contains(&offset) {
            return Err("offset outside -1.0..=1.0 range".into());
        }
        let even_thickness = boolean(a, "even_thickness", true)?;

        let d_outer = (thickness * (1.0 + offset) * 0.5) as f32;
        let d_inner = (thickness * (offset - 1.0) * 0.5) as f32;

        let (normals, vert_face_normals) =
            compute_angle_weighted_normals(&mesh.positions, &mesh.triangles);
        let nv = mesh.positions.len();

        // Even-thickness miter scale: 1 / max(min_f(n_v . n_f), epsilon) keeps orthogonal CAD walls exact thickness.
        let eps_miter = 0.25f32;
        let miter_scales: Vec<f32> = (0..nv)
            .map(|i| {
                if !even_thickness || vert_face_normals[i].is_empty() {
                    return 1.0;
                }
                let nv_i = normals[i];
                let min_cos = vert_face_normals[i]
                    .iter()
                    .map(|nf| v_dot(nv_i, *nf))
                    .fold(1.0f32, f32::min);
                1.0 / min_cos.max(eps_miter)
            })
            .collect();

        let mut out_positions: Vec<[f32; 3]> = Vec::with_capacity(nv * 2);
        // Outer surface vertices
        for i in 0..nv {
            out_positions.push(v_add(
                mesh.positions[i],
                v_scale(normals[i], d_outer * miter_scales[i]),
            ));
        }
        // Inner surface vertices
        for i in 0..nv {
            out_positions.push(v_add(
                mesh.positions[i],
                v_scale(normals[i], d_inner * miter_scales[i]),
            ));
        }

        let mut out_triangles: Vec<[u32; 3]> = Vec::with_capacity(mesh.triangles.len() * 2 + 32);

        // Outer surface triangles (original winding)
        for tri in &mesh.triangles {
            out_triangles.push(*tri);
        }

        // Inner surface triangles (reversed winding)
        let nv_u32 = nv as u32;
        for tri in &mesh.triangles {
            out_triangles.push([nv_u32 + tri[0], nv_u32 + tri[2], nv_u32 + tri[1]]);
        }

        // Identify boundary edges (incident to exactly 1 triangle)
        let mut edge_counts: BTreeMap<(u32, u32), (usize, u32, u32)> = BTreeMap::new();
        for tri in &mesh.triangles {
            for i in 0..3 {
                let u = tri[i];
                let v = tri[(i + 1) % 3];
                let key = if u < v { (u, v) } else { (v, u) };
                let entry = edge_counts.entry(key).or_insert((0, u, v));
                entry.0 += 1;
            }
        }

        // Stitch boundary rim quads
        for (_, (cnt, u, v)) in edge_counts {
            if cnt == 1 {
                let u_inner = nv_u32 + u;
                let v_inner = nv_u32 + v;
                out_triangles.push([v, u, u_inner]);
                out_triangles.push([v, u_inner, v_inner]);
            }
        }

        self.store_mesh_artifact(out_positions, out_triangles)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // 5. Planar Bisection with Oriented Loop Chaining & Ear-Clipping Cap
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_bisect_plane(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "plane_origin",
                "plane_normal",
                "clear_inner",
                "clear_outer",
                "fill_cap",
            ],
        )?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let plane_origin = a
            .get("plane_origin")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or([0.0, 0.0, 0.0]);
        let plane_normal = a
            .get("plane_normal")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or([0.0, 0.0, 1.0]);

        let clear_inner = boolean(a, "clear_inner", false)?;
        let clear_outer = boolean(a, "clear_outer", true)?;
        let fill_cap = boolean(a, "fill_cap", true)?;

        let n = [
            plane_normal[0] as f32,
            plane_normal[1] as f32,
            plane_normal[2] as f32,
        ];
        if v_len_sq(n) < 1e-12 {
            return Err("plane_normal must be non-zero".into());
        }
        let unit_n = v_normalize(n);
        let p0 = [
            plane_origin[0] as f32,
            plane_origin[1] as f32,
            plane_origin[2] as f32,
        ];

        let mut out_positions: Vec<[f32; 3]> = mesh.positions.clone();
        let mut out_triangles: Vec<[u32; 3]> = Vec::new();
        let mut cut_edge_cache: BTreeMap<(u32, u32), u32> = BTreeMap::new();

        let diag = v_len_sq(v_sub(mesh.max, mesh.min)).sqrt().max(1.0);
        let eps = 1e-5f32 * diag;

        let dists: Vec<f32> = mesh
            .positions
            .iter()
            .map(|p| v_dot(v_sub(*p, p0), unit_n))
            .collect();

        let is_kept = |d: f32| -> bool {
            let on_pos = d > eps;
            let on_neg = d < -eps;
            if clear_outer && on_pos {
                false
            } else if clear_inner && on_neg {
                false
            } else {
                true
            }
        };

        for tri in &mesh.triangles {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;
            if i0 >= dists.len() || i1 >= dists.len() || i2 >= dists.len() {
                return Err("triangle index out of range".into());
            }
            let d_a = dists[i0];
            let d_b = dists[i1];
            let d_c = dists[i2];
            let k_a = is_kept(d_a);
            let k_b = is_kept(d_b);
            let k_c = is_kept(d_c);

            if k_a && k_b && k_c {
                out_triangles.push(*tri);
            } else if !k_a && !k_b && !k_c {
                // Completely culled.
            } else {
                // Clip triangle against planar half-space, sharing edge cut vertices deterministically.
                let verts = [
                    (tri[0], mesh.positions[i0], d_a, k_a),
                    (tri[1], mesh.positions[i1], d_b, k_b),
                    (tri[2], mesh.positions[i2], d_c, k_c),
                ];
                let mut kept_loop: Vec<u32> = Vec::with_capacity(4);
                for i in 0..3 {
                    let cur = verts[i];
                    let next = verts[(i + 1) % 3];
                    if cur.3 {
                        kept_loop.push(cur.0);
                    }
                    if cur.3 != next.3 {
                        let key = (cur.0.min(next.0), cur.0.max(next.0));
                        let cut_idx = if let Some(&cached) = cut_edge_cache.get(&key) {
                            cached
                        } else {
                            let denom = next.2 - cur.2;
                            let t = if denom.abs() > 1e-12 {
                                (-cur.2 / denom).clamp(0.0, 1.0)
                            } else {
                                0.5
                            };
                            let cut_p = v_add(cur.1, v_scale(v_sub(next.1, cur.1), t));
                            let idx = out_positions.len() as u32;
                            out_positions.push(cut_p);
                            cut_edge_cache.insert(key, idx);
                            idx
                        };
                        if kept_loop.last().copied() != Some(cut_idx) {
                            kept_loop.push(cut_idx);
                        }
                    }
                }
                if kept_loop.len() >= 2 && kept_loop.first() == kept_loop.last() {
                    kept_loop.pop();
                }
                if kept_loop.len() == 3 {
                    out_triangles.push([kept_loop[0], kept_loop[1], kept_loop[2]]);
                } else if kept_loop.len() == 4 {
                    out_triangles.push([kept_loop[0], kept_loop[1], kept_loop[2]]);
                    out_triangles.push([kept_loop[0], kept_loop[2], kept_loop[3]]);
                }
            }
        }

        // Oriented closed-polyloop chaining + ear-clipping triangulation supporting concave caps & holes.
        if fill_cap && (clear_outer || clear_inner) && !(clear_outer && clear_inner) {
            let desired_n = if clear_outer {
                unit_n
            } else {
                v_scale(unit_n, -1.0)
            };
            let mut dir_edge_set: BTreeSet<(u32, u32)> = BTreeSet::new();
            for tri in &out_triangles {
                for k in 0..3 {
                    dir_edge_set.insert((tri[k], tri[(k + 1) % 3]));
                }
            }

            let plane_tol = 4.0 * eps.max(1e-5);
            // Reverse open half-edges lying on the cut plane to orient the cap opposite to adjacent side walls.
            let mut cap_edges: Vec<(u32, u32)> = Vec::new();
            for &(u, v) in &dir_edge_set {
                if dir_edge_set.contains(&(v, u)) {
                    continue;
                }
                let du = v_dot(v_sub(out_positions[u as usize], p0), unit_n).abs();
                let dv = v_dot(v_sub(out_positions[v as usize], p0), unit_n).abs();
                if du <= plane_tol && dv <= plane_tol {
                    cap_edges.push((v, u));
                }
            }

            if cap_edges.len() >= 3 {
                let loops = chain_cut_boundary_loops(&cap_edges, &out_positions, desired_n);
                if let Some(first_loop) = loops.first() {
                    let (u_ax, v_ax) = plane_basis(desired_n);
                    let origin = out_positions[first_loop[0]];
                    let mut outer_loops: Vec<(Vec<usize>, Vec<[f64; 2]>, f64)> = Vec::new();
                    let mut hole_loops: Vec<(Vec<usize>, Vec<[f64; 2]>)> = Vec::new();

                    for lp in loops {
                        let pts: Vec<[f64; 2]> = lp
                            .iter()
                            .map(|&idx| {
                                let d = v_sub(out_positions[idx], origin);
                                [v_dot(d, u_ax) as f64, v_dot(d, v_ax) as f64]
                            })
                            .collect();
                        let area = polygon_signed_area_2d(&pts);
                        if area >= 0.0 {
                            outer_loops.push((lp, pts, area));
                        } else {
                            hole_loops.push((lp, pts));
                        }
                    }

                    // Assign each CW hole loop to its tightest enclosing CCW outer island.
                    let mut holes_for_outer: Vec<Vec<Vec<usize>>> =
                        vec![Vec::new(); outer_loops.len()];
                    for (hole_v, hole_pts) in hole_loops {
                        let probe = hole_pts[0];
                        let mut best_oi = None;
                        let mut best_area = f64::INFINITY;
                        for (oi, (_, o_pts, o_area)) in outer_loops.iter().enumerate() {
                            if point_in_poly_2d(probe, o_pts) && *o_area < best_area {
                                best_area = *o_area;
                                best_oi = Some(oi);
                            }
                        }
                        if let Some(oi) = best_oi {
                            holes_for_outer[oi].push(hole_v);
                        }
                    }

                    for (oi, (outer_v, _, _)) in outer_loops.into_iter().enumerate() {
                        let cap_tris = ear_clip_polygon_with_holes(
                            &out_positions,
                            desired_n,
                            &outer_v,
                            &holes_for_outer[oi],
                        );
                        out_triangles.extend(cap_tris);
                    }
                }
            }
        }

        // Compact unreferenced vertices from culled half-space
        let mut remap: BTreeMap<u32, u32> = BTreeMap::new();
        let mut compacted_positions: Vec<[f32; 3]> = Vec::new();
        let mut compacted_triangles: Vec<[u32; 3]> = Vec::with_capacity(out_triangles.len());
        for tri in out_triangles {
            let mut new_tri = [0u32; 3];
            for k in 0..3 {
                let old_idx = tri[k];
                let new_idx = *remap.entry(old_idx).or_insert_with(|| {
                    let idx = compacted_positions.len() as u32;
                    compacted_positions.push(out_positions[old_idx as usize]);
                    idx
                });
                new_tri[k] = new_idx;
            }
            compacted_triangles.push(new_tri);
        }

        self.store_mesh_artifact(compacted_positions, compacted_triangles)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // 6. Produce-safe Catmull-Clark with semi-sharp crease blend
    // ─────────────────────────────────────────────────────────────────────────
    pub(super) fn manifold_subdivide_catmull_clark(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["mesh", "levels", "crease"])?;
        let mesh = self.mesh(required(a, "mesh")?)?.clone();
        let levels = count(a, "levels", 1, 3)?;
        let crease = number(a, "crease", 0.0)?;
        if !(0.0..=1.0).contains(&crease) {
            return Err("crease outside 0.0..=1.0 range".into());
        }

        let blend_sharp = crease as f32;

        let mut current_positions: Vec<[f32; 3]> = mesh.positions.clone();
        let mut current_triangles: Vec<[u32; 3]> = mesh.triangles.clone();

        for _lvl in 0..levels {
            if current_triangles.len().saturating_mul(6) > 200_000 {
                return Err("Subdivided mesh exceeds 200,000 triangle limit".into());
            }

            struct EdgeInfo {
                u: usize,
                v: usize,
                faces: Vec<usize>,
            }

            let orig_nv = current_positions.len();
            let orig_pos = current_positions.clone();
            for tri in &current_triangles {
                if (tri[0] as usize) >= orig_nv
                    || (tri[1] as usize) >= orig_nv
                    || (tri[2] as usize) >= orig_nv
                {
                    return Err("triangle index out of range".into());
                }
            }
            let mut edge_map: BTreeMap<(usize, usize), usize> = BTreeMap::new();
            let mut edge_list: Vec<EdgeInfo> = Vec::new();
            let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); orig_nv];

            for (fi, tri) in current_triangles.iter().enumerate() {
                let indices = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                for &idx in &indices {
                    if idx < orig_nv {
                        vert_faces[idx].push(fi);
                    }
                }
                for i in 0..3 {
                    let u = indices[i];
                    let v = indices[(i + 1) % 3];
                    let key = if u < v { (u, v) } else { (v, u) };
                    if let Some(&e_idx) = edge_map.get(&key) {
                        edge_list[e_idx].faces.push(fi);
                    } else {
                        let e_idx = edge_list.len();
                        edge_map.insert(key, e_idx);
                        edge_list.push(EdgeInfo {
                            u: key.0,
                            v: key.1,
                            faces: vec![fi],
                        });
                    }
                }
            }

            let mut face_points: Vec<[f32; 3]> = Vec::with_capacity(current_triangles.len());
            for tri in &current_triangles {
                let p0 = orig_pos[tri[0] as usize];
                let p1 = orig_pos[tri[1] as usize];
                let p2 = orig_pos[tri[2] as usize];
                face_points.push(v_scale(v_add(v_add(p0, p1), p2), 1.0 / 3.0));
            }

            let mut edge_points: Vec<[f32; 3]> = Vec::with_capacity(edge_list.len());
            for edge in &edge_list {
                let pa = orig_pos[edge.u];
                let pb = orig_pos[edge.v];
                let p_sharp = v_scale(v_add(pa, pb), 0.5);
                let p_smooth = if edge.faces.len() >= 2 {
                    let f0 = face_points[edge.faces[0]];
                    let f1 = face_points[edge.faces[1]];
                    v_scale(v_add(v_add(pa, pb), v_add(f0, f1)), 0.25)
                } else {
                    p_sharp
                };
                edge_points.push(v_add(
                    v_scale(p_smooth, 1.0 - blend_sharp),
                    v_scale(p_sharp, blend_sharp),
                ));
            }

            let mut vertex_neighbors: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); orig_nv];
            let mut boundary_neighbors: Vec<Vec<usize>> = vec![Vec::new(); orig_nv];
            for edge in &edge_list {
                vertex_neighbors[edge.u].insert(edge.v);
                vertex_neighbors[edge.v].insert(edge.u);
                if edge.faces.len() == 1 {
                    boundary_neighbors[edge.u].push(edge.v);
                    boundary_neighbors[edge.v].push(edge.u);
                }
            }

            let mut new_positions: Vec<[f32; 3]> =
                Vec::with_capacity(orig_nv + edge_list.len() + face_points.len());
            for i in 0..orig_nv {
                let p_sharp = orig_pos[i];
                let p_smooth = if boundary_neighbors[i].len() >= 2 {
                    let b1 = orig_pos[boundary_neighbors[i][0]];
                    let b2 = orig_pos[boundary_neighbors[i][1]];
                    v_add(v_scale(p_sharp, 0.75), v_scale(v_add(b1, b2), 0.125))
                } else {
                    let n = vertex_neighbors[i].len();
                    if n >= 3 {
                        let mut q = [0.0f32; 3];
                        let incident = &vert_faces[i];
                        for &fi in incident {
                            q = v_add(q, face_points[fi]);
                        }
                        q = v_scale(q, 1.0 / incident.len().max(1) as f32);
                        let mut r = [0.0f32; 3];
                        for &nbr in &vertex_neighbors[i] {
                            r = v_add(r, v_scale(v_add(p_sharp, orig_pos[nbr]), 0.5));
                        }
                        r = v_scale(r, 1.0 / n as f32);
                        let nf = n as f32;
                        v_scale(
                            v_add(v_add(q, v_scale(r, 2.0)), v_scale(p_sharp, nf - 3.0)),
                            1.0 / nf,
                        )
                    } else {
                        p_sharp
                    }
                };
                new_positions.push(v_add(
                    v_scale(p_smooth, 1.0 - blend_sharp),
                    v_scale(p_sharp, blend_sharp),
                ));
            }

            let edge_base = new_positions.len() as u32;
            new_positions.extend_from_slice(&edge_points);
            let face_base = new_positions.len() as u32;
            new_positions.extend_from_slice(&face_points);

            let mut next_triangles: Vec<[u32; 3]> =
                Vec::with_capacity(current_triangles.len() * 6);
            for (fi, tri) in current_triangles.iter().enumerate() {
                let v0 = tri[0] as usize;
                let v1 = tri[1] as usize;
                let v2 = tri[2] as usize;
                let e01 = edge_base + edge_map[&(v0.min(v1), v0.max(v1))] as u32;
                let e12 = edge_base + edge_map[&(v1.min(v2), v1.max(v2))] as u32;
                let e20 = edge_base + edge_map[&(v2.min(v0), v2.max(v0))] as u32;
                let f = face_base + fi as u32;
                next_triangles.push([tri[0], e01, f]);
                next_triangles.push([tri[0], f, e20]);
                next_triangles.push([tri[1], e12, f]);
                next_triangles.push([tri[1], f, e01]);
                next_triangles.push([tri[2], e20, f]);
                next_triangles.push([tri[2], f, e12]);
            }

            current_positions = new_positions;
            current_triangles = next_triangles;
        }

        self.store_mesh_artifact(current_positions, current_triangles)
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
    fn solidify_even_thickness_maintains_exact_wall_offset_on_orthogonal_l_corner() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // Two orthogonal walls meeting at X=0 / Y=0 fold edge (Z from 0 to 1).
        let positions = vec![
            [1.0, 0.0, 0.0], // 0
            [0.0, 0.0, 0.0], // 1 (corner)
            [0.0, 1.0, 0.0], // 2
            [1.0, 0.0, 1.0], // 3
            [0.0, 0.0, 1.0], // 4 (corner)
            [0.0, 1.0, 1.0], // 5
        ];
        // Wall 1 (y=0, +Y normal -> wait: (0-1)x(3-1)?):
        // p0=(1,0,0), p1=(0,0,0), p4=(0,0,1): (p1-p0)x(p4-p0) = (-1,0,0)x(-1,0,1) = (0, +1, 0) = +Y.
        // Wall 2 (x=0, +X normal): p1=(0,0,0), p2=(0,1,0), p5=(0,1,1): (0,1,0)x(0,1,1) = (+1, 0, 0) = +X.
        let triangles = vec![[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]];
        let sheet = host.store_mesh_artifact(positions, triangles).unwrap();

        let mut args = Args::new();
        args.insert("mesh".into(), sheet);
        args.insert("thickness".into(), Value::F64(0.2));
        args.insert("offset".into(), Value::F64(1.0)); // pure +0.2 outward
        let res = host
            .manifold_topology_op("hypermedia.manifold.solidify", &args)
            .unwrap();
        let out = host.mesh(&res).unwrap();
        // Corner vertex 1 at (0,0,0) must shift to exact (0.2, 0.2, 0.0), not (0.1414, 0.1414, 0).
        let corner_shifted = out.positions[1];
        assert!(
            (corner_shifted[0] - 0.2).abs() < 1e-4 && (corner_shifted[1] - 0.2).abs() < 1e-4,
            "expected even-thickness mitered corner (0.2, 0.2, 0), got {corner_shifted:?}"
        );
    }

    #[test]
    fn bisect_plane_ear_clips_concave_l_prism_and_hollow_tube_with_hole() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_host(&limits, &cancel);

        // Build closed concave L-prism from Z=0 to Z=2 and bisect at Z=1.
        let footprint = vec![
            [0.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 2.0],
            [0.0, 2.0],
        ];
        let mut pos = Vec::new();
        for p in &footprint {
            pos.push([p[0], p[1], 0.0]);
        }
        for p in &footprint {
            pos.push([p[0], p[1], 2.0]);
        }
        let mut tris = Vec::new();
        // Bottom cap (CCW from -Z) + Top cap (CCW from +Z) + 6 vertical wall quads
        for t in ear_clip_polygon_with_holes(&pos, [0.0, 0.0, -1.0], &[0, 5, 4, 3, 2, 1], &[]) {
            tris.push(t);
        }
        for t in ear_clip_polygon_with_holes(&pos, [0.0, 0.0, 1.0], &[6, 7, 8, 9, 10, 11], &[]) {
            tris.push(t);
        }
        for i in 0..6 {
            let ni = (i + 1) % 6;
            tris.push([i as u32, ni as u32, (6 + ni) as u32]);
            tris.push([i as u32, (6 + ni) as u32, (6 + i) as u32]);
        }

        let l_mesh = host.store_mesh_artifact(pos, tris).unwrap();
        let mut args = Args::new();
        args.insert("mesh".into(), l_mesh);
        args.insert(
            "plane_origin".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
        );
        args.insert(
            "plane_normal".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
        );
        args.insert("clear_outer".into(), Value::Bool(true));
        args.insert("clear_inner".into(), Value::Bool(false));
        args.insert("fill_cap".into(), Value::Bool(true));

        let res = host
            .manifold_topology_op("hypermedia.manifold.bisect_plane", &args)
            .unwrap();
        let out = host.mesh(&res).unwrap();
        // Every cap triangle on Z=1 must stay strictly inside L footprint (no notch crossover!).
        for tri in &out.triangles {
            let p0 = out.positions[tri[0] as usize];
            let p1 = out.positions[tri[1] as usize];
            let p2 = out.positions[tri[2] as usize];
            if (p0[2] - 1.0).abs() < 1e-3
                && (p1[2] - 1.0).abs() < 1e-3
                && (p2[2] - 1.0).abs() < 1e-3
            {
                let cx = (p0[0] + p1[0] + p2[0]) / 3.0;
                let cy = (p0[1] + p1[1] + p2[1]) / 3.0;
                assert!(
                    !(cx > 1.01 && cy > 1.01),
                    "bisect cap leaked across concave notch at ({cx}, {cy})"
                );
            }
        }

        // Hollow square tube (outer [-2,2]^2, inner hole [-1,1]^2) from Z=0 to Z=2 cut at Z=1.
        let mut tpos = Vec::new();
        let outer = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]];
        let hole = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]]; // CW from +Z
        for p in outer.iter().chain(hole.iter()) {
            tpos.push([p[0], p[1], 0.0]);
        }
        for p in outer.iter().chain(hole.iter()) {
            tpos.push([p[0], p[1], 2.0]);
        }
        let mut ttris = Vec::new();
        ttris.extend(ear_clip_polygon_with_holes(
            &tpos,
            [0.0, 0.0, -1.0],
            &[0, 3, 2, 1],
            &[vec![4, 7, 6, 5]],
        ));
        ttris.extend(ear_clip_polygon_with_holes(
            &tpos,
            [0.0, 0.0, 1.0],
            &[8, 9, 10, 11],
            &[vec![12, 13, 14, 15]],
        ));
        for i in 0..4 {
            let ni = (i + 1) % 4;
            ttris.push([i as u32, ni as u32, (8 + ni) as u32]);
            ttris.push([i as u32, (8 + ni) as u32, (8 + i) as u32]);
            let hi = 4 + i;
            let hni = 4 + ni;
            ttris.push([hi as u32, hni as u32, (8 + hni) as u32]);
            ttris.push([hi as u32, (8 + hni) as u32, (8 + hi) as u32]);
        }
        let tube = host.store_mesh_artifact(tpos, ttris).unwrap();
        let mut targs = Args::new();
        targs.insert("mesh".into(), tube);
        targs.insert(
            "plane_origin".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
        );
        targs.insert(
            "plane_normal".into(),
            Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(1.0)]),
        );
        targs.insert("clear_outer".into(), Value::Bool(true));
        targs.insert("fill_cap".into(), Value::Bool(true));

        let tres = host
            .manifold_topology_op("hypermedia.manifold.bisect_plane", &targs)
            .unwrap();
        let tout = host.mesh(&tres).unwrap();
        // Verify Z=1 cap preserves the open [-1,1]^2 hole (no cap triangle centroid in [-0.5, 0.5]^2).
        let mut z1_cap_tris = 0usize;
        for tri in &tout.triangles {
            let p0 = tout.positions[tri[0] as usize];
            let p1 = tout.positions[tri[1] as usize];
            let p2 = tout.positions[tri[2] as usize];
            if (p0[2] - 1.0).abs() < 1e-3
                && (p1[2] - 1.0).abs() < 1e-3
                && (p2[2] - 1.0).abs() < 1e-3
            {
                z1_cap_tris += 1;
                let cx = (p0[0] + p1[0] + p2[0]) / 3.0;
                let cy = (p0[1] + p1[1] + p2[1]) / 3.0;
                assert!(
                    cx.abs() >= 0.99 || cy.abs() >= 0.99,
                    "hollow tube cap filled interior hole at ({cx}, {cy})"
                );
            }
        }
        assert!(z1_cap_tris >= 8, "expected annulus cap triangles on Z=1");
    }
}
