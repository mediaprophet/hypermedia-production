//! Bounded fabrication analysis (BVH raycast & self-intersection up to 400k faces),
//! lattice geometry, and print artifact adapters.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod bed;
mod cam_preview;
mod flux_network;
mod joinery;
mod lattice;
mod metrology;
mod package;
mod slice;
mod thermal;

use crate::{
    artifact::AttributedMesh, fields, num, required, text, vector, Args, AssetHost, TypedArtifact,
    Value,
};
use qualia_core_db::{
    render::assets::{ImportedMesh, Mesh},
    specialized_libs::computational_geometry::{
        ray_triangle_intersect_3d,
        surface_topology_qualification::{
            qualify_surface_topology_budgeted_into, surface_qualification_storage_bounds,
        },
        tri_tri_intersect_3, EdgeSlot, HalfEdge, Point3, RayTriangleResult,
    },
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    mem::size_of,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

const MAX_MESH_VERTICES: usize = 200_000;
const MAX_MESH_FACES: usize = 400_000;
const MAX_DFM_FACES: usize = 400_000;

#[derive(Clone, Copy)]
struct DfmAabb {
    min: [f64; 3],
    max: [f64; 3],
}

impl DfmAabb {
    #[inline]
    fn from_tri(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Self {
        Self {
            min: [
                a[0].min(b[0]).min(c[0]),
                a[1].min(b[1]).min(c[1]),
                a[2].min(b[2]).min(c[2]),
            ],
            max: [
                a[0].max(b[0]).max(c[0]),
                a[1].max(b[1]).max(c[1]),
                a[2].max(b[2]).max(c[2]),
            ],
        }
    }

    #[inline]
    fn empty() -> Self {
        Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        }
    }

    #[inline]
    fn union(&self, other: &Self) -> Self {
        Self {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    #[inline]
    fn overlaps(&self, other: &Self) -> bool {
        self.min[0] <= other.max[0]
            && self.max[0] >= other.min[0]
            && self.min[1] <= other.max[1]
            && self.max[1] >= other.min[1]
            && self.min[2] <= other.max[2]
            && self.max[2] >= other.min[2]
    }

    #[inline]
    fn extent(&self) -> f64 {
        let dx = (self.max[0] - self.min[0]).max(0.0);
        let dy = (self.max[1] - self.min[1]).max(0.0);
        let dz = (self.max[2] - self.min[2]).max(0.0);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    #[inline]
    fn ray_hit(&self, orig: [f64; 3], inv_dir: [f64; 3], t_max: f64) -> Option<f64> {
        let mut tmin = 0.0f64;
        let mut tmax = t_max;
        for k in 0..3 {
            let t0 = (self.min[k] - orig[k]) * inv_dir[k];
            let t1 = (self.max[k] - orig[k]) * inv_dir[k];
            let (t_near, t_far) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
            tmin = tmin.max(t_near);
            tmax = tmax.min(t_far);
            if tmin > tmax {
                return None;
            }
        }
        Some(tmin)
    }
}

struct DfmBvhNode {
    bbox: DfmAabb,
    center: [f64; 3],
    radius_sq: f64,
    area_vec: [f64; 3],
    left_or_first: usize,
    right_or_count: usize,
    is_leaf: bool,
}

struct DfmBvh {
    boxes: Vec<DfmAabb>,
    tris: Vec<[Point3; 3]>,
    indices: Vec<usize>,
    nodes: Vec<DfmBvhNode>,
}

impl DfmBvh {
    fn build(vertices: &[[f64; 3]], points: &[Point3], triangles: &[[u32; 3]]) -> Self {
        let nf = triangles.len();
        let mut boxes = Vec::with_capacity(nf);
        let mut tris = Vec::with_capacity(nf);
        let mut centroids = Vec::with_capacity(nf);
        for tri in triangles {
            let [a, b, c] = tri.map(|id| vertices[id as usize]);
            boxes.push(DfmAabb::from_tri(a, b, c));
            tris.push(tri.map(|id| points[id as usize]));
            centroids.push([
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ]);
        }
        let mut indices: Vec<usize> = (0..nf).collect();
        let mut nodes = Vec::with_capacity(nf * 2 + 1);
        if nf > 0 {
            Self::build_rec(vertices, triangles, &boxes, &centroids, &mut indices, 0, nf, &mut nodes);
        }
        Self {
            boxes,
            tris,
            indices,
            nodes,
        }
    }

    fn build_rec(
        vertices: &[[f64; 3]],
        triangles: &[[u32; 3]],
        boxes: &[DfmAabb],
        centroids: &[[f64; 3]],
        indices: &mut [usize],
        start: usize,
        count: usize,
        nodes: &mut Vec<DfmBvhNode>,
    ) -> usize {
        let my_idx = nodes.len();
        let mut bbox = DfmAabb::empty();
        let mut cmin = [f64::INFINITY; 3];
        let mut cmax = [f64::NEG_INFINITY; 3];
        for &ti in &indices[start..start + count] {
            bbox = bbox.union(&boxes[ti]);
            let c = centroids[ti];
            for k in 0..3 {
                cmin[k] = cmin[k].min(c[k]);
                cmax[k] = cmax[k].max(c[k]);
            }
        }
        let center = [
            0.5 * (bbox.min[0] + bbox.max[0]),
            0.5 * (bbox.min[1] + bbox.max[1]),
            0.5 * (bbox.min[2] + bbox.max[2]),
        ];
        let h = [
            0.5 * (bbox.max[0] - bbox.min[0]),
            0.5 * (bbox.max[1] - bbox.min[1]),
            0.5 * (bbox.max[2] - bbox.min[2]),
        ];
        let radius_sq = dot(h, h);

        if count <= 4 {
            let mut area_vec = [0.0; 3];
            for &ti in &indices[start..start + count] {
                let [a, b, c] = triangles[ti].map(|id| vertices[id as usize]);
                area_vec = add(area_vec, mul(cross(sub(b, a), sub(c, a)), 0.5));
            }
            nodes.push(DfmBvhNode {
                bbox,
                center,
                radius_sq,
                area_vec,
                left_or_first: start,
                right_or_count: count,
                is_leaf: true,
            });
            return my_idx;
        }

        let ext = [cmax[0] - cmin[0], cmax[1] - cmin[1], cmax[2] - cmin[2]];
        let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        let mid_off = count / 2;
        indices[start..start + count].select_nth_unstable_by(mid_off, |&a, &b| {
            centroids[a][axis]
                .partial_cmp(&centroids[b][axis])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        nodes.push(DfmBvhNode {
            bbox,
            center,
            radius_sq,
            area_vec: [0.0; 3],
            left_or_first: 0,
            right_or_count: 0,
            is_leaf: false,
        });
        let left = Self::build_rec(
            vertices, triangles, boxes, centroids, indices, start, mid_off, nodes,
        );
        let right = Self::build_rec(
            vertices,
            triangles,
            boxes,
            centroids,
            indices,
            start + mid_off,
            count - mid_off,
            nodes,
        );
        let area_vec = add(nodes[left].area_vec, nodes[right].area_vec);
        nodes[my_idx].left_or_first = left;
        nodes[my_idx].right_or_count = right;
        nodes[my_idx].area_vec = area_vec;
        my_idx
    }

    fn disjoint_self_intersections(
        &self,
        triangles: &[[u32; 3]],
        max_recorded: usize,
        cancel: &AtomicBool,
    ) -> Result<(usize, Vec<[u32; 2]>), String> {
        if self.nodes.is_empty() {
            return Ok((0, Vec::new()));
        }
        let mut count = 0usize;
        let mut recorded = Vec::new();
        let mut stack = Vec::with_capacity(256);
        stack.push((0usize, 0usize));

        while let Some((ia, ib)) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                return Err("Production cancelled".into());
            }
            let na = &self.nodes[ia];
            let nb = &self.nodes[ib];
            if ia != ib && !na.bbox.overlaps(&nb.bbox) {
                continue;
            }
            if na.is_leaf && nb.is_leaf {
                let ra = na.left_or_first..na.left_or_first + na.right_or_count;
                let rb = nb.left_or_first..nb.left_or_first + nb.right_or_count;
                for &ti in &self.indices[ra] {
                    let ta = triangles[ti];
                    let [a0, a1, a2] = self.tris[ti];
                    for &tj in &self.indices[rb.clone()] {
                        if ti >= tj {
                            continue;
                        }
                        let tb = triangles[tj];
                        if ta.iter().any(|va| tb.contains(va)) {
                            continue;
                        }
                        if !self.boxes[ti].overlaps(&self.boxes[tj]) {
                            continue;
                        }
                        let [b0, b1, b2] = self.tris[tj];
                        if tri_tri_intersect_3(a0, a1, a2, b0, b1, b2).0 {
                            count += 1;
                            if recorded.len() < max_recorded {
                                let lo = ti.min(tj) as u32;
                                let hi = ti.max(tj) as u32;
                                recorded.push([lo, hi]);
                            }
                        }
                    }
                }
            } else if ia == ib {
                let l = na.left_or_first;
                let r = na.right_or_count;
                stack.push((r, r));
                stack.push((l, r));
                stack.push((l, l));
            } else if !na.is_leaf && (nb.is_leaf || na.bbox.extent() >= nb.bbox.extent()) {
                stack.push((na.right_or_count, ib));
                stack.push((na.left_or_first, ib));
            } else {
                stack.push((ia, nb.right_or_count));
                stack.push((ia, nb.left_or_first));
            }
        }
        recorded.sort_unstable();
        Ok((count, recorded))
    }

    fn raycast_closest(&self, origin: [f64; 3], dir: [f64; 3], skip_face: usize, eps: f64) -> Option<f64> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv_dir = [
            if dir[0].abs() > 1e-18 { 1.0 / dir[0] } else { f64::INFINITY.copysign(dir[0]) },
            if dir[1].abs() > 1e-18 { 1.0 / dir[1] } else { f64::INFINITY.copysign(dir[1]) },
            if dir[2].abs() > 1e-18 { 1.0 / dir[2] } else { f64::INFINITY.copysign(dir[2]) },
        ];
        let mut best_t = f64::INFINITY;
        let orig_pt = point(origin);
        let dir_pt = point(dir);
        let mut stack = Vec::with_capacity(64);
        if let Some(t0) = self.nodes[0].bbox.ray_hit(origin, inv_dir, best_t) {
            stack.push((0usize, t0));
        }
        while let Some((idx, t_enter)) = stack.pop() {
            if t_enter >= best_t {
                continue;
            }
            let n = &self.nodes[idx];
            if n.is_leaf {
                for &ti in &self.indices[n.left_or_first..n.left_or_first + n.right_or_count] {
                    if ti == skip_face || self.boxes[ti].ray_hit(origin, inv_dir, best_t).is_none() {
                        continue;
                    }
                    let [a, b, c] = self.tris[ti];
                    if let RayTriangleResult::Hit(hit) = ray_triangle_intersect_3d(orig_pt, dir_pt, a, b, c) {
                        if hit.t > eps && hit.t < best_t {
                            best_t = hit.t;
                        }
                    }
                }
            } else {
                let l = n.left_or_first;
                let r = n.right_or_count;
                let hl = self.nodes[l].bbox.ray_hit(origin, inv_dir, best_t);
                let hr = self.nodes[r].bbox.ray_hit(origin, inv_dir, best_t);
                match (hl, hr) {
                    (Some(tl), Some(tr)) if tl <= tr => {
                        stack.push((r, tr));
                        stack.push((l, tl));
                    }
                    (Some(tl), Some(tr)) => {
                        stack.push((l, tl));
                        stack.push((r, tr));
                    }
                    (Some(tl), None) => stack.push((l, tl)),
                    (None, Some(tr)) => stack.push((r, tr)),
                    (None, None) => {}
                }
            }
        }
        best_t.is_finite().then_some(best_t)
    }

    fn winding_number(&self, p: [f64; 3], vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
        if self.nodes.is_empty() {
            return 0.0;
        }
        const BETA_SQ: f64 = 9.0;
        let mut total = 0.0f64;
        let mut stack = Vec::with_capacity(64);
        stack.push(0usize);
        while let Some(idx) = stack.pop() {
            let n = &self.nodes[idx];
            let d = sub(n.center, p);
            let d2 = dot(d, d);
            if n.radius_sq > 0.0 && d2 > BETA_SQ * n.radius_sq && d2 > 1e-18 {
                let dist = d2.sqrt();
                total += dot(d, n.area_vec) / (d2 * dist);
                continue;
            }
            if n.is_leaf {
                for &ti in &self.indices[n.left_or_first..n.left_or_first + n.right_or_count] {
                    let [a, b, c] = triangles[ti].map(|id| sub(vertices[id as usize], p));
                    let (la, lb, lc) = (norm(a), norm(b), norm(c));
                    if la < 1e-13 || lb < 1e-13 || lc < 1e-13 {
                        continue;
                    }
                    let det = dot(a, cross(b, c));
                    let denom = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
                    total += 2.0 * det.atan2(denom);
                }
            } else {
                stack.push(n.right_or_count);
                stack.push(n.left_or_first);
            }
        }
        total / (4.0 * std::f64::consts::PI)
    }
}

fn count_trapped_cavities(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> usize {
    let nf = triangles.len();
    if nf < 4 {
        return 0;
    }
    let mut edge_to_faces: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (fi, tri) in triangles.iter().enumerate() {
        for k in 0..3 {
            let u = tri[k];
            let v = tri[(k + 1) % 3];
            edge_to_faces.entry((u.min(v), u.max(v))).or_default().push(fi);
        }
    }
    let mut visited = vec![false; nf];
    let mut shells: Vec<Vec<usize>> = Vec::new();
    let mut queue = VecDeque::new();
    for seed in 0..nf {
        if visited[seed] {
            continue;
        }
        visited[seed] = true;
        queue.push_back(seed);
        let mut comp = Vec::new();
        while let Some(fi) = queue.pop_front() {
            comp.push(fi);
            let tri = triangles[fi];
            for k in 0..3 {
                let u = tri[k];
                let v = tri[(k + 1) % 3];
                if let Some(nbrs) = edge_to_faces.get(&(u.min(v), u.max(v))) {
                    for &nbr in nbrs {
                        if !visited[nbr] {
                            visited[nbr] = true;
                            queue.push_back(nbr);
                        }
                    }
                }
            }
        }
        shells.push(comp);
    }
    if shells.len() <= 1 {
        return 0;
    }

    let points: Vec<Point3> = vertices.iter().copied().map(point).collect();
    let bvh = DfmBvh::build(vertices, &points, triangles);
    let mut trapped = 0usize;
    for shell in &shells {
        // Closed check: boundary edges inside shell.
        let mut shell_edge_counts: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        let mut vol = 0.0f64;
        let origin = vertices[triangles[shell[0]][0] as usize];
        let mut probe_sum = [0.0; 3];
        for &fi in shell {
            let tri = triangles[fi];
            let [a, b, c] = tri.map(|id| vertices[id as usize]);
            probe_sum = add(probe_sum, add(add(a, b), c));
            vol += dot(sub(a, origin), cross(sub(b, origin), sub(c, origin))) / 6.0;
            for k in 0..3 {
                let u = tri[k];
                let v = tri[(k + 1) % 3];
                *shell_edge_counts.entry((u.min(v), u.max(v))).or_default() += 1;
            }
        }
        let closed = shell_edge_counts.values().all(|&c| c == 2);
        if !closed {
            continue;
        }
        // Negative signed volume (inward shell) or enclosed within outer positive shell => trapped cavity.
        let centroid = mul(probe_sum, 1.0 / (shell.len() * 3) as f64);
        if vol < 0.0 && bvh.winding_number(centroid, vertices, triangles) > -0.25 {
            trapped += 1;
        }
    }
    trapped
}

impl AssetHost<'_> {
    pub(crate) fn certify_dfm_manifold(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "process",
                "minimum_wall_mm",
                "max_overhang_deg",
                "build_envelope_mm",
            ],
        )?;
        let process = text(required(args, "process")?)?;
        if !matches!(process, "fff" | "sla" | "sls") {
            return Err("DFM process must be fff, sla, or sls".into());
        }
        let minimum_wall_mm = bounded_number(args, "minimum_wall_mm", None, 0.01, 1000.0)?;
        let max_overhang_deg = bounded_number(args, "max_overhang_deg", None, 0.0, 90.0)?;
        let envelope = positive_vector(args, "build_envelope_mm", 0.01, 10_000.0)?;
        let mesh = mesh_handle(self, required(args, "mesh")?)?;
        let face_count = mesh.surface.mesh.triangles.len();
        if face_count > MAX_DFM_FACES {
            return Err(format!(
                "DFM analysis supports at most {MAX_DFM_FACES} faces"
            ));
        }
        let vertex_count = mesh.surface.mesh.positions.len();
        let (min, max) = bounds(&mesh.surface.mesh.positions);
        let extent_mm = std::array::from_fn::<_, 3, _>(|i| f64::from(max[i] - min[i]) * 1000.0);
        let envelope_passed = (0..3).all(|i| extent_mm[i] <= envelope[i]);
        let capacity = surface_qualification_storage_bounds(vertex_count as u32, face_count)
            .map_err(|error| format!("DFM topology scratch: {error:?}"))?;
        let mut topo_work = capacity.fixed_work + capacity.half_edges * 128;
        let log_n = (face_count.max(2) as f64).log2().ceil() as usize;
        // O(N log N) BVH budget replaces quadratic O(N^2) charge so 400k meshes fit inside limits.
        self.charge(
            topo_work + face_count * log_n * 32,
            face_count * 384 + vertex_count * 48,
        )?;

        let triangles = &mesh.surface.mesh.triangles;
        let positions = &mesh.surface.mesh.positions;
        let topology = qualify_surface_topology_budgeted_into(
            vertex_count as u32,
            triangles,
            &mut topo_work,
            &mut vec![HalfEdge::default(); capacity.half_edges],
            &mut vec![EdgeSlot::default(); capacity.edge_slots],
            &mut vec![0; capacity.vertex_starts],
            &mut vec![false; capacity.visited_half_edges],
            &mut vec![0; capacity.face_labels],
            &mut vec![0; capacity.face_queue],
        );
        let vertices: Vec<_> = positions.iter().map(|p| p.map(f64::from)).collect();
        let points: Vec<_> = vertices.iter().copied().map(point).collect();
        let mut edge_set = BTreeSet::new();
        let mut degenerate = Vec::new();
        let mut overhangs = Vec::new();
        let mut faces = Vec::with_capacity(face_count);
        let mut volume = 0.0;
        let origin = vertices[0];
        let scale = extent_mm.into_iter().fold(0.0_f64, f64::max) / 1000.0;
        let floor_tol = 1e-9 * scale.max(0.001);
        for (i, tri) in triangles.iter().enumerate() {
            let [a, b, c] = tri.map(|id| vertices[id as usize]);
            for [left, right] in [[tri[0], tri[1]], [tri[1], tri[2]], [tri[2], tri[0]]] {
                edge_set.insert((left.min(right), left.max(right)));
            }
            let area_vector = cross(sub(b, a), sub(c, a));
            let area = norm(area_vector);
            let normal = if area > 0.0 {
                mul(area_vector, area.recip())
            } else {
                [0.0; 3]
            };
            if area == 0.0 {
                degenerate.push(i);
            }
            let touching_floor = [a, b, c]
                .iter()
                .all(|v| v[2] - f64::from(min[2]) <= floor_tol);
            if !touching_floor
                && normal[2] < 0.0
                && (-normal[2]).clamp(0.0, 1.0).asin().to_degrees() > max_overhang_deg
            {
                overhangs.push(i);
            }
            volume += dot(sub(a, origin), cross(sub(b, origin), sub(c, origin))) / 6.0;
            faces.push((mul(add(add(a, b), c), 1.0 / 3.0), normal));
        }

        let bvh = DfmBvh::build(&vertices, &points, triangles);
        let pair_result = if degenerate.is_empty() {
            let (cnt, recorded) = bvh.disjoint_self_intersections(triangles, 128, self.cancel)?;
            Some((
                cnt,
                if cnt == recorded.len() {
                    Some(recorded)
                } else {
                    None
                },
            ))
        } else {
            None
        };
        let trapped_cavities = count_trapped_cavities(&vertices, triangles);
        let solid_candidate = (topology.is_ok() || trapped_cavities > 0)
            && volume > 0.0
            && pair_result.as_ref().is_some_and(|(count, _)| *count == 0);
        let (sample_min, missing_probes) = if solid_candidate {
            thickness_probes_bvh(&faces, &bvh, floor_tol, self.cancel)?
        } else {
            (None, face_count)
        };
        let sample_passed = sample_min.is_some_and(|v| v >= minimum_wall_mm) && missing_probes == 0;
        let report = json!({
            "schema": "qualia.dfm-indexed-surface-audit/v1",
            "process": process,
            "certified": false,
            "dfm_kernel": "bvh_raycast_v2",
            "indexed_closed_connected_oriented_vertex_manifold": topology.is_ok(),
            "topology_error": topology.err().map(|v| format!("{v:?}")),
            "euler_characteristic": vertex_count as i64 - edge_set.len() as i64 + face_count as i64,
            "signed_volume_mm3": volume * 1e9,
            "degenerate_faces": degenerate,
            "disjoint_vertex_intersection_count": pair_result.as_ref().map(|p| p.0),
            "disjoint_vertex_intersection_pairs": pair_result.and_then(|p| p.1),
            "minimum_wall_mm_requested": minimum_wall_mm,
            "minimum_inward_centroid_ray_mm": sample_min,
            "missing_wall_probes": missing_probes,
            "sampled_wall_gate_passed": sample_passed,
            "trapped_cavity_count": trapped_cavities,
            "overhang_faces": overhangs,
            "max_overhang_deg_from_vertical": max_overhang_deg,
            "dimensions_mm": extent_mm,
            "build_envelope_mm": envelope,
            "build_envelope_passed": envelope_passed,
            "scoped_geometry_checks_passed": solid_candidate && envelope_passed && sample_passed && overhangs.is_empty() && trapped_cavities == 0,
        });
        let receipt = self.admit_encoded(
            "json",
            serde_json::to_vec(&report).map_err(|e| e.to_string())?,
        )?;
        Ok(Value::Record([("receipt".into(), receipt)].into()))
    }
}

fn thickness_probes_bvh(
    faces: &[([f64; 3], [f64; 3])],
    bvh: &DfmBvh,
    epsilon: f64,
    cancel: &AtomicBool,
) -> Result<(Option<f64>, usize), String> {
    let mut min = f64::INFINITY;
    let mut missing = 0;
    for (i, &(center, normal)) in faces.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Production cancelled".into());
        }
        let direction = mul(normal, -1.0);
        if let Some(nearest) = bvh.raycast_closest(center, direction, i, epsilon) {
            min = min.min(nearest * 1000.0);
        } else {
            missing += 1;
        }
    }
    Ok((min.is_finite().then_some(min), missing))
}

fn check_closed_shell(host: &mut AssetHost<'_>, mesh: &Mesh) -> Result<(), String> {
    let capacity =
        surface_qualification_storage_bounds(mesh.positions.len() as u32, mesh.triangles.len())
            .map_err(|error| format!("Closed mesh scratch: {error:?}"))?;
    let mut budget = capacity.fixed_work + capacity.half_edges * 256;
    host.charge(
        budget,
        capacity.half_edges * size_of::<HalfEdge>()
            + capacity.edge_slots * size_of::<EdgeSlot>()
            + capacity.vertex_starts * 4
            + capacity.visited_half_edges
            + 4 * (capacity.face_labels + capacity.face_queue),
    )?;
    qualify_surface_topology_budgeted_into(
        mesh.positions.len() as u32,
        &mesh.triangles,
        &mut budget,
        &mut vec![HalfEdge::default(); capacity.half_edges],
        &mut vec![EdgeSlot::default(); capacity.edge_slots],
        &mut vec![0; capacity.vertex_starts],
        &mut vec![false; capacity.visited_half_edges],
        &mut vec![0; capacity.face_labels],
        &mut vec![0; capacity.face_queue],
    )
    .map_err(|error| format!("Expected one closed indexed vertex-manifold surface: {error:?}"))?;
    Ok(())
}

fn mesh_handle(host: &AssetHost<'_>, handle: &Value) -> Result<Arc<AttributedMesh>, String> {
    let TypedArtifact::AttributedMesh(mesh) = host.workspace.typed(handle)? else {
        return Err("Fabrication requires an AttributedMesh handle".into());
    };
    let surface = &mesh.surface.mesh;
    if surface.positions.is_empty()
        || surface.triangles.is_empty()
        || surface.positions.len() > MAX_MESH_VERTICES
        || surface.triangles.len() > MAX_MESH_FACES
        || surface
            .positions
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() > 100.0)
        || surface
            .triangles
            .iter()
            .flatten()
            .any(|&id| id as usize >= surface.positions.len())
        || (!mesh.protected_faces.is_empty()
            && mesh.protected_faces.len() != surface.triangles.len())
    {
        return Err("Fabrication needs bounded metre coordinates, valid indexed faces, and aligned protection masks".into());
    }
    Ok(Arc::clone(mesh))
}

fn mesh_output(
    host: &mut AssetHost<'_>,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
) -> Result<Value, String> {
    let (min, max) = bounds(&positions);
    let imported = ImportedMesh {
        mesh: Mesh {
            positions,
            triangles,
            min,
            max,
        },
        normals: None,
        tangents: None,
        texture_coordinates_0: None,
        materials: Vec::new(),
        texture_dependencies: Vec::new(),
        submeshes: Vec::new(),
    };
    host.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(AttributedMesh {
        surface: imported,
        uv1: Vec::new(),
        vertex_colors: Vec::new(),
        skin_weights: Vec::new(),
        morph_targets: Arc::from(Vec::new()),
        protected_faces: Vec::new(),
    })))
}

fn bounded_number(
    args: &Args,
    key: &str,
    default: Option<f64>,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    let value = args
        .get(key)
        .map(num)
        .transpose()?
        .or(default)
        .ok_or_else(|| format!("Missing {key}"))?;
    if !(min..=max).contains(&value) {
        return Err(format!("{key} must be between {min} and {max}"));
    }
    Ok(value)
}

fn positive_vector(args: &Args, key: &str, min: f64, max: f64) -> Result<[f64; 3], String> {
    let values = vector::<3>(required(args, key)?)?;
    if values.iter().any(|x| !(min..=max).contains(x)) {
        return Err(format!("{key} components must be between {min} and {max}"));
    }
    Ok(values)
}

fn bounds(positions: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    positions.iter().fold(
        ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]),
        |(min, max), p| {
            (
                std::array::from_fn(|axis| min[axis].min(p[axis])),
                std::array::from_fn(|axis| max[axis].max(p[axis])),
            )
        },
    )
}

fn point(v: [f64; 3]) -> Point3 {
    Point3::new(v[0], v[1], v[2])
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mul(a: [f64; 3], s: f64) -> [f64; 3] {
    a.map(|v| v * s)
}
fn cross([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

#[cfg(test)]
mod dfm_bvh_tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    fn append_octa_sphere_subdiv(
        verts: &mut Vec<[f32; 3]>,
        tris: &mut Vec<[u32; 3]>,
        subdivs: usize,
        radius: f32,
        center: [f32; 3],
        invert: bool,
    ) {
        let mut p = vec![
            [1.0f32, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        let mut f = vec![
            [0u32, 2, 4],
            [2, 1, 4],
            [1, 3, 4],
            [3, 0, 4],
            [2, 0, 5],
            [1, 2, 5],
            [3, 1, 5],
            [0, 3, 5],
        ];
        for _ in 0..subdivs {
            let mut mid_map = BTreeMap::new();
            let mut next_f = Vec::with_capacity(f.len() * 4);
            for tri in &f {
                let mut m = [0u32; 3];
                for k in 0..3 {
                    let u = tri[k];
                    let v = tri[(k + 1) % 3];
                    let key = (u.min(v), u.max(v));
                    m[k] = *mid_map.entry(key).or_insert_with(|| {
                        let a = p[u as usize];
                        let b = p[v as usize];
                        let s = [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
                        let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
                        let idx = p.len() as u32;
                        p.push([s[0] / l, s[1] / l, s[2] / l]);
                        idx
                    });
                }
                next_f.push([tri[0], m[0], m[2]]);
                next_f.push([tri[1], m[1], m[0]]);
                next_f.push([tri[2], m[2], m[1]]);
                next_f.push([m[0], m[1], m[2]]);
            }
            f = next_f;
        }
        let base = verts.len() as u32;
        for pt in p {
            verts.push([
                center[0] + pt[0] * radius,
                center[1] + pt[1] * radius,
                center[2] + pt[2] * radius,
            ]);
        }
        for tri in f {
            if invert {
                tris.push([base + tri[0], base + tri[2], base + tri[1]]);
            } else {
                tris.push([base + tri[0], base + tri[1], base + tri[2]]);
            }
        }
    }

    #[test]
    fn certify_dfm_manifold_scales_above_2048_faces_via_bvh_and_detects_cavities() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // 8 * 4^4 = 2048 -> 8 * 4^5 = 8192 triangles (> 2048 cap!)
        let mut verts = Vec::new();
        let mut tris = Vec::new();
        append_octa_sphere_subdiv(&mut verts, &mut tris, 5, 0.02, [0.0, 0.0, 0.02], false);
        assert_eq!(tris.len(), 8192);
        let sphere_h = mesh_output(&mut host, verts, tris).unwrap();

        let mut args = Args::new();
        args.insert("mesh".into(), sphere_h);
        args.insert("process".into(), Value::String("sls".into()));
        args.insert("minimum_wall_mm".into(), Value::F64(5.0));
        args.insert("max_overhang_deg".into(), Value::F64(90.0));
        args.insert(
            "build_envelope_mm".into(),
            Value::List(vec![Value::F64(100.0), Value::F64(100.0), Value::F64(100.0)]),
        );
        let res = host.certify_dfm_manifold(&args).unwrap();
        let receipt_val = crate::record(&res).unwrap().get("receipt").unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&host.workspace.encoded(receipt_val).unwrap().bytes).unwrap();
        assert_eq!(json["trapped_cavity_count"], 0);
        assert_eq!(json["disjoint_vertex_intersection_count"], 0);
        assert!(json["minimum_inward_centroid_ray_mm"].as_f64().unwrap() > 35.0);

        // Now add an internal inverted spherical trapped cavity inside outer shell.
        let mut hollow_v = Vec::new();
        let mut hollow_t = Vec::new();
        append_octa_sphere_subdiv(&mut hollow_v, &mut hollow_t, 2, 0.02, [0.0, 0.0, 0.02], false);
        append_octa_sphere_subdiv(&mut hollow_v, &mut hollow_t, 2, 0.01, [0.0, 0.0, 0.02], true);
        let hollow_h = mesh_output(&mut host, hollow_v, hollow_t).unwrap();
        args.insert("mesh".into(), hollow_h);
        let h_res = host.certify_dfm_manifold(&args).unwrap();
        let h_rec_val = crate::record(&h_res).unwrap().get("receipt").unwrap();
        let h_json: serde_json::Value =
            serde_json::from_slice(&host.workspace.encoded(h_rec_val).unwrap().bytes).unwrap();
        assert_eq!(h_json["trapped_cavity_count"], 1);
    }
}
