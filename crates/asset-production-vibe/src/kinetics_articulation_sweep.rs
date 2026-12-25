//! Bounded engineering verification of revolute (`swing_clear`) and prismatic (`slide_clear`)
//! articulation between concave/convex manifold HMC leaf solids, plus `.10d` `AREF`/`INST`
//! assembly clearance auditing (`INTERSECTING`, `CONTACT`, `NEAR_GAP`, `DISJOINT`).

use crate::{fields, integer, list, num, record, required, text, vector, Args, Artifact, AssetHost, Value};
use qualia_core_db::{
    bundle::{
        semantic_model::{open_semantic_model, SemanticModelBuilder},
        BundleReadLimits, BundleReader,
    },
    container_10d::{
        self as ten, decode_archetype_ref_record, decode_instance_batch_into, InstanceBatchRecord,
        SectionType, SubmeshRange, TypedFieldRecord, TypedPayloadResolver,
        FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_INSTANCE_BATCH, FIELD_KIND_INSTANCE_OVERRIDES,
        MANIFOLD_IDENTITY_V2_MAX_FIELDS, MAX_INSTANCE_SSM_COEFFS,
    },
    q_hash,
    query::resolver::INLINE_TAG_FLOAT,
    render::{
        portal_load_10d::{admit_leaf_assembly, AdmittedAssemblyLeaf},
        skeletal::{valid_motor, Motor},
    },
    specialized_libs::computational_geometry::{
        point_segment_distance_sq_3d, point_triangle_distance_sq_3d, tri_tri_intersect_3, Point3,
    },
    NQuin,
};
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const MAX_SOLID_TRIANGLES: usize = 400_000;
const MAX_SOLID_VERTICES: usize = 200_000;
const MAX_POSES: usize = 64;
const MAX_VOIDS: usize = 8;
const MAX_AUDIT_PARTS: usize = 4096;
const Q42_BUDGET: usize = 4 * 1024 * 1024;
const PIVOT_DRIFT_LIMIT_M: f64 = 1e-12;
const NS: &str = "https://qualiadb.org/ns/kinematics#";

type V3 = [f64; 3];

#[derive(Clone, Copy, PartialEq, Eq)]
enum JointKind {
    Revolute,
    Prismatic,
}

struct Solid {
    vertices: Vec<V3>,
    faces: Vec<[u32; 3]>,
    surface_ids: Vec<u64>,
    rest: Motor,
    scale: f64,
    slot: usize,
}

impl Solid {
    fn world(&self, delta: &Motor) -> Vec<V3> {
        self.vertices
            .iter()
            .map(|&point| {
                self.rest
                    .transform_point(delta.transform_point(point).map(|coord| coord * self.scale))
            })
            .collect()
    }
}

struct Geometry {
    fixed: Solid,
    moving: Solid,
    protected: Vec<Solid>,
    digest: String,
}

#[derive(Clone, Copy)]
struct Anchor<'a> {
    face: usize,
    barycentric: V3,
    iri: &'a str,
}

#[derive(Clone, Copy)]
struct Pose {
    seconds: f64,
    value: f64,
}

struct Separation {
    gap: f64,
    tolerance: f64,
    distance: f64,
    overlap_bound: f64,
    intersecting: bool,
    allowed_hits: usize,
    forbidden_hits: usize,
}

// ─────────────────────────────────────────────────────────────────────────────
// Concave Triangle BVH with Exact Surface Distance & GWN Containment Dipoles
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct BvhBox {
    min: V3,
    max: V3,
}

impl BvhBox {
    #[inline]
    fn from_tri(a: V3, b: V3, c: V3) -> Self {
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

    #[cfg(test)]
    #[inline]
    fn overlaps_tol(&self, other: &Self, tol: f64) -> bool {
        self.min[0] <= other.max[0] + tol
            && self.max[0] + tol >= other.min[0]
            && self.min[1] <= other.max[1] + tol
            && self.max[1] + tol >= other.min[1]
            && self.min[2] <= other.max[2] + tol
            && self.max[2] + tol >= other.min[2]
    }

    #[inline]
    fn dist_sq_box(&self, other: &Self) -> f64 {
        let mut s = 0.0;
        for k in 0..3 {
            let d = if self.max[k] < other.min[k] {
                other.min[k] - self.max[k]
            } else if other.max[k] < self.min[k] {
                self.min[k] - other.max[k]
            } else {
                0.0
            };
            s += d * d;
        }
        s
    }

    #[inline]
    fn dist_sq_point(&self, p: V3) -> f64 {
        let mut s = 0.0;
        for k in 0..3 {
            let d = if p[k] < self.min[k] {
                self.min[k] - p[k]
            } else if p[k] > self.max[k] {
                p[k] - self.max[k]
            } else {
                0.0
            };
            s += d * d;
        }
        s
    }

    #[inline]
    fn overlap_volume(&self, other: &Self, eps: f64) -> f64 {
        let mut vol = 1.0;
        for k in 0..3 {
            vol *= (self.max[k].min(other.max[k]) - self.min[k].max(other.min[k]) + eps).max(0.0);
        }
        vol
    }

    #[inline]
    fn extent(&self) -> f64 {
        let dx = (self.max[0] - self.min[0]).max(0.0);
        let dy = (self.max[1] - self.min[1]).max(0.0);
        let dz = (self.max[2] - self.min[2]).max(0.0);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

struct BvhNodeLocal {
    bbox: BvhBox,
    center: V3,
    radius_sq: f64,
    area_vec: V3,
    first_or_left: usize,
    count_or_right: usize,
    is_leaf: bool,
}

struct LocalTriBvh {
    tris: Vec<[V3; 3]>,
    tri_boxes: Vec<BvhBox>,
    indices: Vec<usize>,
    nodes: Vec<BvhNodeLocal>,
}

impl LocalTriBvh {
    fn build(verts: &[V3], faces: &[[u32; 3]]) -> Self {
        let nf = faces.len();
        let mut tris = Vec::with_capacity(nf);
        let mut tri_boxes = Vec::with_capacity(nf);
        let mut centroids = Vec::with_capacity(nf);
        for f in faces {
            let a = verts[f[0] as usize];
            let b = verts[f[1] as usize];
            let c = verts[f[2] as usize];
            tris.push([a, b, c]);
            tri_boxes.push(BvhBox::from_tri(a, b, c));
            centroids.push([
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ]);
        }
        let mut indices: Vec<usize> = (0..nf).collect();
        let mut nodes = Vec::with_capacity(nf * 2 + 1);
        if nf > 0 {
            Self::build_rec(&tris, &tri_boxes, &centroids, &mut indices, 0, nf, &mut nodes);
        }
        Self {
            tris,
            tri_boxes,
            indices,
            nodes,
        }
    }

    fn build_rec(
        tris: &[[V3; 3]],
        boxes: &[BvhBox],
        centroids: &[V3],
        indices: &mut [usize],
        start: usize,
        count: usize,
        nodes: &mut Vec<BvhNodeLocal>,
    ) -> usize {
        let my_idx = nodes.len();
        let mut bbox = BvhBox::empty();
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
                let t = tris[ti];
                let n = mul(cross(sub(t[1], t[0]), sub(t[2], t[0])), 0.5);
                area_vec = add(area_vec, n);
            }
            nodes.push(BvhNodeLocal {
                bbox,
                center,
                radius_sq,
                area_vec,
                first_or_left: start,
                count_or_right: count,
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
        let slice = &mut indices[start..start + count];
        let mid_off = count / 2;
        slice.select_nth_unstable_by(mid_off, |&a, &b| {
            centroids[a][axis]
                .partial_cmp(&centroids[b][axis])
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        nodes.push(BvhNodeLocal {
            bbox,
            center,
            radius_sq,
            area_vec: [0.0; 3],
            first_or_left: 0,
            count_or_right: 0,
            is_leaf: false,
        });
        let left = Self::build_rec(tris, boxes, centroids, indices, start, mid_off, nodes);
        let right = Self::build_rec(
            tris,
            boxes,
            centroids,
            indices,
            start + mid_off,
            count - mid_off,
            nodes,
        );
        let area_vec = add(nodes[left].area_vec, nodes[right].area_vec);
        nodes[my_idx].first_or_left = left;
        nodes[my_idx].count_or_right = right;
        nodes[my_idx].area_vec = area_vec;
        my_idx
    }

    fn root_box(&self) -> BvhBox {
        self.nodes.first().map_or(BvhBox::empty(), |n| n.bbox)
    }

    fn closest_dist_sq(&self, p: V3) -> f64 {
        if self.nodes.is_empty() {
            return f64::INFINITY;
        }
        let mut best_sq = f64::INFINITY;
        let mut stack = Vec::with_capacity(64);
        stack.push(0usize);
        while let Some(idx) = stack.pop() {
            let n = &self.nodes[idx];
            if n.bbox.dist_sq_point(p) > best_sq {
                continue;
            }
            if n.is_leaf {
                for &ti in &self.indices[n.first_or_left..n.first_or_left + n.count_or_right] {
                    if self.tri_boxes[ti].dist_sq_point(p) > best_sq {
                        continue;
                    }
                    let [a, b, c] = self.tris[ti].map(point);
                    let d2 = point_triangle_distance_sq_3d(point(p), a, b, c);
                    if d2 < best_sq {
                        best_sq = d2;
                    }
                }
            } else {
                let dl = self.nodes[n.first_or_left].bbox.dist_sq_point(p);
                let dr = self.nodes[n.count_or_right].bbox.dist_sq_point(p);
                if dl < dr {
                    if dr <= best_sq {
                        stack.push(n.count_or_right);
                    }
                    if dl <= best_sq {
                        stack.push(n.first_or_left);
                    }
                } else {
                    if dl <= best_sq {
                        stack.push(n.first_or_left);
                    }
                    if dr <= best_sq {
                        stack.push(n.count_or_right);
                    }
                }
            }
        }
        best_sq
    }

    fn winding_number(&self, p: V3) -> f64 {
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
                for &ti in &self.indices[n.first_or_left..n.first_or_left + n.count_or_right] {
                    let t = self.tris[ti];
                    let a = sub(t[0], p);
                    let b = sub(t[1], p);
                    let c = sub(t[2], p);
                    let la = len(a);
                    let lb = len(b);
                    let lc = len(c);
                    if la < 1e-13 || lb < 1e-13 || lc < 1e-13 {
                        continue;
                    }
                    let det = dot(a, cross(b, c));
                    let denom = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
                    total += 2.0 * det.atan2(denom);
                }
            } else {
                stack.push(n.count_or_right);
                stack.push(n.first_or_left);
            }
        }
        total / (4.0 * std::f64::consts::PI)
    }

    fn pair_distance_and_hits(
        &self,
        other: &Self,
        surf_a: &[u64],
        surf_b: &[u64],
        allowed: &BTreeSet<[u64; 2]>,
    ) -> (f64, usize, usize, bool) {
        if self.nodes.is_empty() || other.nodes.is_empty() {
            return (f64::INFINITY, 0, 0, false);
        }
        let mut best_sq = f64::INFINITY;
        let mut allowed_hits = 0usize;
        let mut forbidden_hits = 0usize;
        let mut proper_crossing = false;

        let mut stack = Vec::with_capacity(128);
        stack.push((0usize, 0usize));
        while let Some((ia, ib)) = stack.pop() {
            let na = &self.nodes[ia];
            let nb = &other.nodes[ib];
            let box_d2 = na.bbox.dist_sq_box(&nb.bbox);
            if box_d2 > best_sq && box_d2 > 0.0 {
                continue;
            }
            if na.is_leaf && nb.is_leaf {
                for &ti_a in &self.indices[na.first_or_left..na.first_or_left + na.count_or_right] {
                    let box_a = &self.tri_boxes[ti_a];
                    if box_a.dist_sq_box(&nb.bbox) > best_sq && !box_a.overlaps(&nb.bbox) {
                        continue;
                    }
                    let ta = self.tris[ti_a];
                    let [a0, a1, a2] = ta.map(point);
                    for &ti_b in
                        &other.indices[nb.first_or_left..nb.first_or_left + nb.count_or_right]
                    {
                        let box_b = &other.tri_boxes[ti_b];
                        if box_a.dist_sq_box(box_b) > best_sq && !box_a.overlaps(box_b) {
                            continue;
                        }
                        let tb = other.tris[ti_b];
                        let [b0, b1, b2] = tb.map(point);
                        let (hit, seg) = tri_tri_intersect_3(a0, a1, a2, b0, b1, b2);
                        if hit {
                            best_sq = 0.0;
                            let sa = surf_a.get(ti_a).copied().unwrap_or(0);
                            let sb = surf_b.get(ti_b).copied().unwrap_or(0);
                            if allowed.contains(&[sa, sb]) {
                                allowed_hits += 1;
                            } else {
                                forbidden_hits += 1;
                            }
                            if let Some(s) = seg {
                                // Distinguish non-coplanar interior crossing penetration from tangent edge grazing.
                                let n_a = cross(sub(ta[1], ta[0]), sub(ta[2], ta[0]));
                                let n_b = cross(sub(tb[1], tb[0]), sub(tb[2], tb[0]));
                                if let (Some(ua), Some(ub)) = (normalize(n_a), normalize(n_b)) {
                                    if dot(ua, ub).abs() < 0.9995 {
                                        let m = [
                                            0.5 * (s.start.x + s.end.x),
                                            0.5 * (s.start.y + s.end.y),
                                            0.5 * (s.start.z + s.end.z),
                                        ];
                                        for &va in &ta {
                                            if dot(sub(va, tb[0]), ub) < -1e-7 {
                                                let probe = add(m, mul(sub(va, m), 0.02));
                                                if other.closest_dist_sq(probe) > 1e-12
                                                    && other.winding_number(probe) >= 0.5
                                                {
                                                    proper_crossing = true;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else if best_sq > 0.0 {
                            let d2 = triangle_distance_sq(ta, tb);
                            if d2 < best_sq {
                                best_sq = d2;
                            }
                        }
                    }
                }
            } else if !na.is_leaf && (nb.is_leaf || na.bbox.extent() >= nb.bbox.extent()) {
                stack.push((na.first_or_left, ib));
                stack.push((na.count_or_right, ib));
            } else {
                stack.push((ia, nb.first_or_left));
                stack.push((ia, nb.count_or_right));
            }
        }
        (best_sq.sqrt(), allowed_hits, forbidden_hits, proper_crossing)
    }

    fn contains_any_vertex_strictly(&self, pts: &[V3]) -> Option<f64> {
        let mut deepest = 0.0f64;
        let mut hit = false;
        let step = (pts.len() / 512).max(1);
        for &p in pts.iter().step_by(step) {
            if self.root_box().dist_sq_point(p) > 0.0 {
                continue;
            }
            let d2 = self.closest_dist_sq(p);
            if d2 > 1e-12 && self.winding_number(p) >= 0.5 {
                hit = true;
                deepest = deepest.max(d2.sqrt());
            }
        }
        hit.then_some(deepest)
    }
}

impl AssetHost<'_> {
    pub(crate) fn fit_and_verify_articulation_sweep(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "source",
                "assembly_key",
                "receipt_iri",
                "context_iri",
                "fixed_leaf_iri",
                "moving_leaf_iri",
                "hinge_pairs",
                "max_landmark_residual_mm",
                "minimum_clearance_mm",
                "poses",
                "allowed_contact_zones",
                "protected_voids",
                "joint_type",
                "slide_axis",
                "translation_axis",
            ],
        )?;
        let source = required(args, "source")?;
        let key = text(required(args, "assembly_key")?)?;
        let receipt = iri(required(args, "receipt_iri")?)?;
        let context = iri(required(args, "context_iri")?)?;
        let fixed = iri(required(args, "fixed_leaf_iri")?)?;
        let moving = iri(required(args, "moving_leaf_iri")?)?;
        if key.is_empty()
            || key.len() > 4096
            || fixed == moving
            || receipt == moving
            || context == receipt
        {
            return Err("Invalid articulation assembly key or repeated identity".into());
        }
        let joint_kind = match args.get("joint_type").map(text).transpose()? {
            None | Some("revolute") => JointKind::Revolute,
            Some("prismatic") => JointKind::Prismatic,
            Some(other) => {
                return Err(format!(
                    "Unknown joint_type '{other}'; expected 'revolute' or 'prismatic'"
                ))
            }
        };
        let axis_override = match (args.get("slide_axis"), args.get("translation_axis")) {
            (Some(v), _) | (None, Some(v)) => {
                let raw = vector::<3>(v)?;
                Some(
                    normalize(raw)
                        .ok_or_else(|| "slide_axis / translation_axis must be non-zero".to_string())?,
                )
            }
            (None, None) => None,
        };
        let hinge = args.get("hinge_pairs").map(parse_hinge).transpose()?;
        if joint_kind == JointKind::Revolute && hinge.is_none() {
            return Err("Revolute articulation requires hinge_pairs".into());
        }
        if joint_kind == JointKind::Prismatic && hinge.is_none() && axis_override.is_none() {
            return Err("Prismatic articulation requires hinge_pairs or slide_axis".into());
        }
        let poses = parse_poses(required(args, "poses")?, joint_kind)?;
        let allowance = nonnegative(required(args, "minimum_clearance_mm")?)? * 0.001;
        let fit_limit = nonnegative(required(args, "max_landmark_residual_mm")?)? * 0.001;
        let zones = parse_zones(args.get("allowed_contact_zones"))?;
        let voids = parse_voids(args.get("protected_voids"), fixed, moving)?;

        let source_len = sealed_hmc(self, source)?.len();
        self.charge(source_len, 0)?;
        let geometry = load_geometry(
            sealed_hmc(self, source)?,
            key,
            fixed,
            moving,
            hinge.as_ref(),
            &zones,
            &voids,
            self.limits.resources,
        )?;
        let (axis, pivot, residual) = match (hinge, axis_override) {
            (Some(pairs), None) => fit_hinge(&geometry.fixed, &geometry.moving, pairs)?,
            (Some(pairs), Some(ax)) => {
                let (_fit_ax, pivot, residual) =
                    fit_hinge(&geometry.fixed, &geometry.moving, pairs)?;
                (ax, pivot, residual)
            }
            (None, Some(ax)) => (ax, [0.0; 3], 0.0),
            (None, None) => unreachable!(),
        };
        if residual > fit_limit {
            return Err(format!(
                "Paired facet mismatch {residual:.12e} m exceeds {fit_limit:.12e} m"
            ));
        }

        let movers = &geometry.moving;
        // O((N + M) log(N + M)) BVH work budget replaces old O(N^2) cap.
        let work = std::iter::once(&geometry.fixed)
            .chain(&geometry.protected)
            .map(|other| {
                let n = movers.faces.len() + other.faces.len();
                let log_n = (n.max(2) as f64).log2().ceil() as usize;
                n * log_n * 32
            })
            .sum::<usize>()
            * poses.len();
        self.charge(work, 1024 * 1024)?;
        let measurements = measure_sweep(
            &geometry,
            joint_kind,
            &poses,
            axis,
            pivot,
            allowance,
            &zones,
            &voids,
        )?;
        let status = measurements.status;
        let rom = poses.iter().fold([0.0_f64; 2], |[min, max], pose| {
            [min.min(pose.value), max.max(pose.value)]
        });
        let q42 = seal_receipt(
            receipt,
            context,
            moving,
            status,
            axis,
            pivot,
            rom,
            &geometry.digest,
            self.limits.resource_bytes,
        )?;
        let clearance_regime = if status == "pass" {
            match joint_kind {
                JointKind::Revolute => "swing_clear",
                JointKind::Prismatic => "slide_clear",
            }
        } else {
            status
        };
        let report = json!({
            "schema": "qualia.articulation-sweep/v1",
            "source_sha256": geometry.digest,
            "assembly_key": key,
            "receipt_iri": receipt,
            "context_iri": context,
            "fixed_leaf_iri": fixed,
            "moving_leaf_iri": moving,
            "moving_leaf_slot": movers.slot,
            "joint_type": match joint_kind { JointKind::Revolute => "revolute", JointKind::Prismatic => "prismatic" },
            "clearance_regime": clearance_regime,
            "engineering_geometry_status": status,
            "anatomical_review_status": "pending_clinical_review",
            "measurement_method": "bvh_triangle_distance_and_gwn_containment_f64",
            "penetration_volume_method": "world_aabb_overlap_upper_bound_cm3",
            "continuous_method": match joint_kind {
                JointKind::Revolute => "sample_endpoint_bvh_gap_minus_maximum_rotation_travel",
                JointKind::Prismatic => "sample_endpoint_bvh_gap_minus_linear_slide_midpoint_travel",
            },
            "axis_local": axis,
            "pivot_local_m": pivot,
            "landmark_residual_mm": residual * 1000.0,
            "max_landmark_residual_mm": fit_limit * 1000.0,
            "pivot_drift_m": measurements.pivot_drift,
            "rom_radians": rom,
            "travel_range": rom,
            "minimum_clearance_mm": allowance * 1000.0,
            "continuous_clearance_margin_lower_bound_mm": measurements.clearance_lower_bound * 1000.0,
            "poses": measurements.poses,
        });
        let json = serde_json::to_vec(&report).map_err(|error| error.to_string())?;
        Ok(Value::Record(BTreeMap::from([
            ("receipt".into(), self.encode("json", json)?),
            ("model".into(), self.encode("q42", q42)?),
            (
                "engineering_geometry_status".into(),
                Value::String(status.into()),
            ),
            (
                "clearance_regime".into(),
                Value::String(clearance_regime.into()),
            ),
        ])))
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Multi-Part `.10d` `AREF`/`INST`/`IOVR` Assembly Clearance Critic
    // ─────────────────────────────────────────────────────────────────────────
    pub(crate) fn audit_assembly_clearance(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "source",
                "assembly_key",
                "archetypes",
                "parts",
                "contact_tolerance_mm",
                "near_gap_mm",
                "receipt_iri",
                "context_iri",
            ],
        )?;
        let contact_tol_m = nonnegative_default(args.get("contact_tolerance_mm"), 0.05)? * 0.001;
        let near_gap_m = nonnegative_default(args.get("near_gap_mm"), 2.0)? * 0.001;
        if near_gap_m < contact_tol_m {
            return Err("near_gap_mm must be >= contact_tolerance_mm".into());
        }

        let parts = self.collect_assembly_parts(args)?;
        if parts.len() < 2 {
            return Err("audit_assembly_clearance requires at least 2 parts".into());
        }
        if parts.len() > MAX_AUDIT_PARTS {
            return Err(format!("Assembly part count exceeds {MAX_AUDIT_PARTS}"));
        }

        let total_tris: usize = parts.iter().map(|p| p.faces.len()).sum();
        self.charge(total_tris.max(1) * 32 + parts.len() * parts.len(), 0)?;

        // Build BVH per world-transformed part once.
        let bvhs: Vec<LocalTriBvh> = parts
            .iter()
            .map(|p| LocalTriBvh::build(&p.world_verts, &p.faces))
            .collect();
        let root_boxes: Vec<BvhBox> = bvhs.iter().map(|b| b.root_box()).collect();

        let mut pair_reports = Vec::new();
        let mut intersecting_count = 0usize;
        let mut contact_count = 0usize;
        let mut near_gap_count = 0usize;
        let mut disjoint_count = 0usize;

        for i in 0..parts.len() {
            for j in (i + 1)..parts.len() {
                let box_d2 = root_boxes[i].dist_sq_box(&root_boxes[j]);
                let mut dist_m = box_d2.sqrt();
                let mut penetration_depth_m = 0.0f64;
                let mut hit_triangles = 0usize;
                let class = if box_d2 > near_gap_m * near_gap_m {
                    disjoint_count += 1;
                    "DISJOINT"
                } else {
                    let (surf_d, ah, fh, proper_cross) = bvhs[i].pair_distance_and_hits(
                        &bvhs[j],
                        &parts[i].surface_ids,
                        &parts[j].surface_ids,
                        &BTreeSet::new(),
                    );
                    dist_m = surf_d;
                    hit_triangles = ah + fh;
                    let deep_a_in_b = bvhs[j].contains_any_vertex_strictly(&parts[i].world_verts);
                    let deep_b_in_a = bvhs[i].contains_any_vertex_strictly(&parts[j].world_verts);
                    if proper_cross || deep_a_in_b.is_some() || deep_b_in_a.is_some() {
                        penetration_depth_m = deep_a_in_b
                            .unwrap_or(0.0)
                            .max(deep_b_in_a.unwrap_or(0.0))
                            .max(1e-5);
                        intersecting_count += 1;
                        "INTERSECTING"
                    } else if surf_d <= contact_tol_m {
                        contact_count += 1;
                        "CONTACT"
                    } else if surf_d <= near_gap_m {
                        near_gap_count += 1;
                        "NEAR_GAP"
                    } else {
                        disjoint_count += 1;
                        "DISJOINT"
                    }
                };
                pair_reports.push(json!({
                    "a": parts[i].label,
                    "b": parts[j].label,
                    "a_slot": parts[i].slot,
                    "b_slot": parts[j].slot,
                    "classification": class,
                    "distance_mm": dist_m * 1000.0,
                    "penetration_depth_mm": penetration_depth_m * 1000.0,
                    "touching_triangle_pairs": hit_triangles,
                }));
            }
        }

        let status = if intersecting_count > 0 {
            "fail"
        } else {
            "pass"
        };

        let receipt_iri = args
            .get("receipt_iri")
            .map(iri)
            .transpose()?
            .unwrap_or("https://qualiadb.org/receipt/assembly-clearance");
        let context_iri = args
            .get("context_iri")
            .map(iri)
            .transpose()?
            .unwrap_or("https://qualiadb.org/context/assembly-clearance");
        let q42 = seal_clearance_receipt(
            receipt_iri,
            context_iri,
            status,
            intersecting_count,
            contact_count,
            near_gap_count,
            disjoint_count,
            self.limits.resource_bytes,
        )?;

        let json_report = json!({
            "schema": "qualia.assembly-clearance/v1",
            "part_count": parts.len(),
            "pair_count": pair_reports.len(),
            "status": status,
            "contact_tolerance_mm": contact_tol_m * 1000.0,
            "near_gap_mm": near_gap_m * 1000.0,
            "intersecting_count": intersecting_count,
            "contact_count": contact_count,
            "near_gap_count": near_gap_count,
            "disjoint_count": disjoint_count,
            "pairs": pair_reports,
        });
        let json_bytes = serde_json::to_vec(&json_report).map_err(|e| e.to_string())?;
        Ok(Value::Record(BTreeMap::from([
            ("receipt".into(), self.encode("json", json_bytes)?),
            ("model".into(), self.encode("q42", q42)?),
            ("status".into(), Value::String(status.into())),
            (
                "intersecting_count".into(),
                Value::U64(intersecting_count as u64),
            ),
            ("contact_count".into(), Value::U64(contact_count as u64)),
            ("near_gap_count".into(), Value::U64(near_gap_count as u64)),
            ("disjoint_count".into(), Value::U64(disjoint_count as u64)),
        ])))
    }
}

struct AuditPart {
    slot: usize,
    label: String,
    world_verts: Vec<V3>,
    faces: Vec<[u32; 3]>,
    surface_ids: Vec<u64>,
}

fn transform_mesh_vertices(
    positions: &[[f32; 3]],
    motor: &Motor,
    scale: f64,
    offset: V3,
) -> Result<Vec<V3>, String> {
    if !scale.is_finite() || scale <= 0.0 || !valid_motor(motor) {
        return Err("Invalid part placement transform in assembly audit".into());
    }
    let mut out = Vec::with_capacity(positions.len());
    for &p in positions {
        if !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite() {
            return Err("Non-finite vertex coordinate in assembly part".into());
        }
        let tp = motor.transform_point([
            f64::from(p[0]) * scale,
            f64::from(p[1]) * scale,
            f64::from(p[2]) * scale,
        ]);
        out.push(add(tp, offset));
    }
    Ok(out)
}

impl AssetHost<'_> {
    fn extract_mesh_from_value(
        &self,
        val: &Value,
    ) -> Result<(Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<u64>), String> {
        match self.workspace.get(val)? {
            Artifact::Mesh(m) => Ok((
                m.positions.clone(),
                m.triangles.clone(),
                vec![0; m.triangles.len()],
            )),
            Artifact::Encoded(res) if res.kind == "10d" => extract_10d_mesh_bytes(&res.bytes),
            _ => Err("Expected mesh or 10d handle for assembly archetype/part".into()),
        }
    }

    fn collect_assembly_parts(&self, args: &Args) -> Result<Vec<AuditPart>, String> {
        // Explicit `parts` list takes precedence or supplements `source`.
        if let Some(parts_val) = args.get("parts") {
            let entries = list(parts_val)?;
            let mut out = Vec::with_capacity(entries.len());
            for (slot, item) in entries.iter().enumerate() {
                let rec = record(item)?;
                fields(
                    rec,
                    &[
                        "name",
                        "label",
                        "mesh",
                        "source",
                        "position",
                        "translation",
                        "rotor",
                        "local_pga_motor",
                        "uniform_scale",
                    ],
                )?;
                let label = rec
                    .get("name")
                    .or_else(|| rec.get("label"))
                    .map(text)
                    .transpose()?
                    .unwrap_or("part")
                    .to_string();
                let label = if rec.contains_key("name") || rec.contains_key("label") {
                    label
                } else {
                    format!("{label}_{slot}")
                };
                let mesh_val = rec
                    .get("mesh")
                    .or_else(|| rec.get("source"))
                    .ok_or("Assembly part requires 'mesh' or 'source'")?;
                let (positions, faces, surface_ids) = self.extract_mesh_from_value(mesh_val)?;
                let offset = match rec.get("position").or_else(|| rec.get("translation")) {
                    Some(v) => vector::<3>(v)?,
                    None => [0.0; 3],
                };
                let scale = nonnegative_default(rec.get("uniform_scale"), 1.0)?;
                let motor = if let Some(mv) = rec.get("local_pga_motor") {
                    let arr = vector::<8>(mv)?;
                    decode_iovr_motor(arr.map(|v| v as f32))
                } else if let Some(rv) = rec.get("rotor") {
                    let r = vector::<4>(rv)?;
                    Motor::from_rotation_translation(r, [0.0; 3])
                } else {
                    Motor::identity()
                };
                let world_verts = transform_mesh_vertices(&positions, &motor, scale, offset)?;
                out.push(AuditPart {
                    slot,
                    label,
                    world_verts,
                    faces,
                    surface_ids,
                });
            }
            return Ok(out);
        }

        let source = required(args, "source")?;
        if let Ok(hmc_bytes) = sealed_hmc(self, source) {
            let bundle = BundleReader::parse_with_limits(
                hmc_bytes,
                BundleReadLimits {
                    file_bytes: hmc_bytes.len(),
                    entries: self.limits.resources,
                    ..BundleReadLimits::default()
                },
            )
            .map_err(|e| e.to_string())?;
            let key = match args.get("assembly_key") {
                Some(v) => text(v)?,
                None => bundle
                    .entries()
                    .iter()
                    .find(|e| e.kind == "10d" && (e.key == "assembly" || e.key.contains("assembly")))
                    .map(|e| e.key.as_str())
                    .unwrap_or("assembly"),
            };
            let admitted = admit_leaf_assembly(&bundle, key)?;
            let mut out = Vec::with_capacity(admitted.len());
            for leaf in admitted {
                let (pos, faces, surface_ids) = extract_10d_mesh_bytes(leaf.bytes)?;
                let motor = decode_iovr_motor(leaf.overrides.local_pga_motor);
                let scale = f64::from(leaf.overrides.uniform_scale);
                let world_verts = transform_mesh_vertices(&pos, &motor, scale, [0.0; 3])?;
                out.push(AuditPart {
                    slot: leaf.slot,
                    label: leaf.key.to_string(),
                    world_verts,
                    faces,
                    surface_ids,
                });
            }
            return Ok(out);
        }

        // Mode-B `.10d` assembly container with AREF + INST / IOVR / Tensor10DNodes.
        let src_bytes = match self.workspace.get(source)? {
            Artifact::Encoded(res) if res.kind == "10d" => &res.bytes,
            _ => return Err("audit_assembly_clearance source must be .10d, .hmc, or 'parts' list".into()),
        };
        ten::integrity::check_whole_file_crc32c(src_bytes).map_err(|e| e.to_string())?;
        let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut records = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let view = TypedPayloadResolver::new(src_bytes, &[], &mut scratch, &mut records)
            .map_err(|e| e.to_string())?;

        // Build lookup map of archetype SHA-256 / q_hash(key) -> (positions, faces, surface_ids).
        let mut by_digest: BTreeMap<[u8; 32], (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<u64>)> =
            BTreeMap::new();
        let mut by_key_hash: BTreeMap<u64, (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<u64>)> =
            BTreeMap::new();

        for res in self.inputs {
            if res.kind == "10d" {
                if let Ok(decoded) = extract_10d_mesh_bytes(&res.bytes) {
                    let digest: [u8; 32] = Sha256::digest(&res.bytes).into();
                    by_digest.insert(digest, decoded.clone());
                    by_key_hash.insert(q_hash(&res.key), decoded);
                }
            }
        }
        if let Some(arch_val) = args.get("archetypes") {
            match arch_val {
                Value::Record(map) => {
                    for (k, v) in map {
                        let decoded = self.extract_mesh_from_value(v)?;
                        if let Ok(Artifact::Encoded(r)) = self.workspace.get(v) {
                            let digest: [u8; 32] = Sha256::digest(&r.bytes).into();
                            by_digest.insert(digest, decoded.clone());
                        }
                        if let Some(d) = decode_hex32(k) {
                            by_digest.insert(d, decoded.clone());
                        }
                        by_key_hash.insert(q_hash(k), decoded);
                    }
                }
                Value::List(items) => {
                    for v in items {
                        let decoded = self.extract_mesh_from_value(v)?;
                        if let Ok(Artifact::Encoded(r)) = self.workspace.get(v) {
                            let digest: [u8; 32] = Sha256::digest(&r.bytes).into();
                            by_digest.insert(digest, decoded.clone());
                            if !r.key.is_empty() {
                                by_key_hash.insert(q_hash(&r.key), decoded);
                            }
                        }
                    }
                }
                _ => return Err("archetypes must be a record or list of handles".into()),
            }
        }

        let arefs: Vec<_> = view
            .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if arefs.is_empty() {
            return Err("10D assembly source has no AREF part records".into());
        }

        let inst_batches: Vec<_> = view
            .payloads_of_kind(FIELD_KIND_INSTANCE_BATCH)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut inst_records: Vec<InstanceBatchRecord> = Vec::new();
        for batch_payload in inst_batches {
            let count = if batch_payload.bytes.len() >= ten::INSTANCE_BATCH_HEADER_SIZE {
                let n = u32::from_le_bytes(batch_payload.bytes[8..12].try_into().unwrap()) as usize;
                n.min(MAX_AUDIT_PARTS)
            } else {
                0
            };
            let mut buf = vec![InstanceBatchRecord::default(); count];
            let (_, n) = decode_instance_batch_into(batch_payload.bytes, &mut buf)
                .map_err(|e| format!("Invalid INST payload: {e:?}"))?;
            inst_records.extend_from_slice(&buf[..n]);
        }

        let node_payload = view.section_payload(SectionType::Tensor10DNodes);
        let iovr_present = view.payloads_of_kind(FIELD_KIND_INSTANCE_OVERRIDES).count();
        let iovr_count = if iovr_present == arefs.len() {
            view.instance_override_count().map_err(|e| e.to_string())?
        } else {
            0
        };
        let mut coeff_scratch = [ten::SsmInstanceCoeff::default(); MAX_INSTANCE_SSM_COEFFS];
        let slot_count = inst_records.len().max(arefs.len());
        let mut out = Vec::with_capacity(slot_count);

        for slot in 0..slot_count {
            let aref_payload = &arefs[if slot < arefs.len() { slot } else { 0 }];
            let aref = decode_archetype_ref_record(aref_payload.bytes)
                .map_err(|e| format!("Invalid AREF record at slot {slot}: {e:?}"))?;
            let (positions, faces, surface_ids) = by_digest
                .get(&aref.archetype_digest)
                .or_else(|| by_key_hash.get(&aref.subresource_key_hash))
                .or_else(|| by_key_hash.get(&aref.taxon_or_class_iri_hash))
                .ok_or_else(|| format!("Unresolved AREF archetype at slot {slot}"))?
                .clone();

            let node_offset = if let Some(np) = node_payload {
                ten::read_node(np, slot)
                    .map(|t| [f64::from(t.x), f64::from(t.y), f64::from(t.z)])
                    .unwrap_or([0.0; 3])
            } else {
                [0.0; 3]
            };

            let (motor, scale) = if slot < iovr_count {
                if let Some(bound) = view
                    .instance_override_into(slot, &mut coeff_scratch)
                    .map_err(|e| e.to_string())?
                {
                    (
                        decode_iovr_motor(bound.header.local_pga_motor),
                        f64::from(bound.header.uniform_scale),
                    )
                } else {
                    (Motor::identity(), 1.0)
                }
            } else if let Some(inst) = inst_records.get(slot) {
                (
                    Motor::from_rotation_translation(
                        inst.pga_rotor.map(f64::from),
                        [0.0; 3],
                    ),
                    f64::from(inst.uniform_scale),
                )
            } else {
                (Motor::identity(), 1.0)
            };

            let label = inst_records
                .get(slot)
                .map(|r| format!("inst_{:#018x}", r.entity_id_hash))
                .unwrap_or_else(|| format!("aref_{slot}"));
            let world_verts = transform_mesh_vertices(&positions, &motor, scale, node_offset)?;
            out.push(AuditPart {
                slot,
                label,
                world_verts,
                faces,
                surface_ids,
            });
        }
        Ok(out)
    }
}

fn decode_hex32(s: &str) -> Option<[u8; 32]> {
    let s = s.strip_prefix("urn:sha256:").unwrap_or(s);
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn extract_10d_mesh_bytes(bytes: &[u8]) -> Result<(Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<u64>), String> {
    ten::integrity::check_whole_file_crc32c(bytes).map_err(|e| e.to_string())?;
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut fields = scratch;
    let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut fields)
        .map_err(|e| e.to_string())?;
    let qmesh = view
        .section_payload(SectionType::QuantizedMesh)
        .ok_or("10D part has no QuantizedMesh section")?;
    let mesh = ten::decode_mesh_section(qmesh).map_err(|e| e.to_string())?;
    let mut surface_ids = vec![0u64; mesh.triangles.len()];
    if let Some(material) = view.section_payload(SectionType::Materials) {
        let (mats, ranges) = ten::material_section_counts(material).map_err(|e| e.to_string())?;
        let mut materials = vec![ten::MaterialRecord::legacy_default(); mats];
        let mut sub_ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            ranges
        ];
        let (_, count) = ten::decode_material_section_into(
            material,
            mesh.triangles.len() as u32 * 3,
            &mut materials,
            &mut sub_ranges,
        )
        .map_err(|e| e.to_string())?;
        for range in &sub_ranges[..count] {
            let first = (range.first_index / 3) as usize;
            let end = (first + (range.index_count / 3) as usize).min(surface_ids.len());
            if first < end {
                surface_ids[first..end].fill(range.semantic_id);
            }
        }
    }
    Ok((mesh.positions, mesh.triangles, surface_ids))
}

fn sealed_hmc<'a>(host: &'a AssetHost<'_>, value: &Value) -> Result<&'a [u8], String> {
    use crate::artifact::HmcWorkspaceView;
    if let Ok(crate::TypedArtifact::HmcBundle(bundle)) = host.workspace.typed(value) {
        return match bundle.as_ref() {
            HmcWorkspaceView::Sealed(bytes) => Ok(bytes),
            HmcWorkspaceView::Staged(_) => Err("Articulation requires a sealed HMC".into()),
        };
    }
    let source = crate::hmc_pack_and_diff::encoded_resource(host, value)?;
    (source.kind == "hmc")
        .then_some(source.bytes.as_slice())
        .ok_or_else(|| "Articulation requires a sealed HMC".into())
}

fn iri(value: &Value) -> Result<&str, String> {
    let value = text(value)?;
    let (scheme, name) = value
        .split_once(':')
        .ok_or("Expected an absolute RDF IRI")?;
    let mut scheme = scheme.bytes();
    if value.len() > 4096
        || !scheme
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
        || !scheme.all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(&byte))
        || name.is_empty()
        || name
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || "<>\"{}|\\^`".contains(ch))
    {
        return Err("Expected a valid absolute RDF IRI".into());
    }
    Ok(value)
}

fn nonnegative(value: &Value) -> Result<f64, String> {
    let value = num(value)?;
    (value >= 0.0)
        .then_some(value)
        .ok_or_else(|| "Expected a nonnegative metric tolerance".into())
}

fn nonnegative_default(value: Option<&Value>, default: f64) -> Result<f64, String> {
    match value {
        Some(v) => nonnegative(v),
        None => Ok(default),
    }
}

fn parse_anchor(value: &Value) -> Result<Anchor<'_>, String> {
    let anchor = record(value)?;
    fields(anchor, &["triangle", "barycentric", "facet_iri"])?;
    let barycentric = vector(required(anchor, "barycentric")?)?;
    if barycentric.iter().any(|&v| !(0.0..=1.0).contains(&v))
        || (barycentric.iter().sum::<f64>() - 1.0).abs() > 1e-12
    {
        return Err("Facet barycentrics must be in [0, 1] and sum to one".into());
    }
    Ok(Anchor {
        face: integer(required(anchor, "triangle")?, "triangle")?,
        barycentric,
        iri: iri(required(anchor, "facet_iri")?)?,
    })
}

fn parse_hinge(value: &Value) -> Result<[[Anchor<'_>; 2]; 2], String> {
    let [first, second] = list(value)? else {
        return Err("One hinge requires two ordered pairs of facet anchors".into());
    };
    let pair = |value| {
        let value = record(value)?;
        fields(value, &["fixed", "moving"])?;
        Ok::<_, String>([
            parse_anchor(required(value, "fixed")?)?,
            parse_anchor(required(value, "moving")?)?,
        ])
    };
    Ok([pair(first)?, pair(second)?])
}

fn parse_poses(value: &Value, joint_kind: JointKind) -> Result<Vec<Pose>, String> {
    let poses = list(value)?;
    if !(2..=MAX_POSES).contains(&poses.len()) {
        return Err("Articulation requires 2..=64 ordered poses".into());
    }
    let mut output = Vec::with_capacity(poses.len());
    for pose in poses {
        let pose = record(pose)?;
        fields(
            pose,
            &[
                "seconds",
                "angle_rad",
                "displacement_m",
                "translation_m",
                "displacement_mm",
            ],
        )?;
        let seconds = nonnegative(required(pose, "seconds")?)?;
        let val = match joint_kind {
            JointKind::Revolute => {
                let angle = num(required(pose, "angle_rad")?)?;
                if angle.abs() > std::f64::consts::TAU {
                    return Err("A hinge pose angle exceeds one turn".into());
                }
                f64::from(angle as f32)
            }
            JointKind::Prismatic => {
                let disp = if let Some(v) = pose.get("displacement_m") {
                    num(v)?
                } else if let Some(v) = pose.get("translation_m") {
                    num(v)?
                } else if let Some(v) = pose.get("displacement_mm") {
                    num(v)? * 0.001
                } else {
                    return Err(
                        "Prismatic pose requires displacement_m, translation_m, or displacement_mm"
                            .into(),
                    );
                };
                if disp.abs() > 100.0 {
                    return Err("Prismatic displacement exceeds 100 m range".into());
                }
                f64::from(disp as f32)
            }
        };
        if output
            .last()
            .is_some_and(|last: &Pose| last.seconds >= seconds)
        {
            return Err("Pose times must increase strictly".into());
        }
        output.push(Pose { seconds, value: val });
    }
    if output[0].seconds != 0.0
        || output[0].value != 0.0
        || output.iter().all(|pose| pose.value == 0.0)
    {
        return Err(
            "Trajectory must start at neutral time zero and move through a nonzero joint value"
                .into(),
        );
    }
    Ok(output)
}

fn parse_zones(value: Option<&Value>) -> Result<Vec<[&str; 2]>, String> {
    let zones = value.map(list).transpose()?.unwrap_or(&[]);
    if zones.len() > 32 {
        return Err("Allowed contact zones exceed 32 pairs".into());
    }
    zones
        .iter()
        .map(|zone| {
            let [a, b] = list(zone)? else {
                return Err("A zone requires [fixed facet IRI, moving facet IRI]".into());
            };
            Ok([iri(a)?, iri(b)?])
        })
        .collect()
}

fn parse_voids<'a>(
    value: Option<&'a Value>,
    fixed: &str,
    moving: &str,
) -> Result<Vec<(&'a str, f64)>, String> {
    let voids = value.map(list).transpose()?.unwrap_or(&[]);
    if voids.len() > MAX_VOIDS {
        return Err("Protected void count exceeds 8".into());
    }
    let mut seen = BTreeSet::from([fixed, moving]);
    voids
        .iter()
        .map(|value| {
            let value = record(value)?;
            fields(value, &["leaf_iri", "minimum_clearance_mm"])?;
            let leaf = iri(required(value, "leaf_iri")?)?;
            if !seen.insert(leaf) {
                return Err("Protected void must have its own unique leaf identity".into());
            }
            Ok((
                leaf,
                nonnegative(required(value, "minimum_clearance_mm")?)? * 0.001,
            ))
        })
        .collect()
}

fn load_geometry(
    bytes: &[u8],
    key: &str,
    fixed: &str,
    moving: &str,
    hinge: Option<&[[Anchor<'_>; 2]; 2]>,
    zones: &[[&str; 2]],
    voids: &[(&str, f64)],
    max_entries: usize,
) -> Result<Geometry, String> {
    let bundle = BundleReader::parse_with_limits(
        bytes,
        BundleReadLimits {
            file_bytes: bytes.len(),
            entries: max_entries,
            ..BundleReadLimits::default()
        },
    )
    .map_err(|error| error.to_string())?;
    let admitted = admit_leaf_assembly(&bundle, key)?;
    let model = open_semantic_model(&bundle).map_err(|error| error.to_string())?;
    let mut page = vec![0; 1024 * 1024];
    let mut token = [0; 4096];
    let anchor_iris = hinge
        .into_iter()
        .flat_map(|pairs| pairs.iter().flatten().map(|a| a.iri));
    for identity in [fixed, moving]
        .into_iter()
        .chain(anchor_iris)
        .chain(zones.iter().flatten().copied())
        .chain(voids.iter().map(|(name, _)| *name))
    {
        let size = model
            .lookup_lexicon_hash_into(q_hash(identity), &mut page, &mut token)
            .map_err(|error| error.to_string())?
            .ok_or("Articulation identity is absent from the HMC model")?;
        if token.get(..size) != Some(identity.as_bytes()) {
            return Err("Articulation identity does not round-trip through Q42LEX".into());
        }
    }
    let solid = |identity: &str| {
        let leaf = admitted
            .iter()
            .find(|leaf| leaf.semantic_id == q_hash(identity))
            .ok_or("Requested articulation or void leaf is absent")?;
        load_solid(leaf)
    };
    let fixed = solid(fixed)?;
    let moving = solid(moving)?;
    for &[a, b] in zones {
        if !fixed.surface_ids.contains(&q_hash(a)) || !moving.surface_ids.contains(&q_hash(b)) {
            return Err(
                "Allowed contact zones must name authored MAT surface ranges on both leaves".into(),
            );
        }
    }
    let protected = voids
        .iter()
        .map(|(identity, _)| solid(identity))
        .collect::<Result<_, _>>()?;
    Ok(Geometry {
        fixed,
        moving,
        protected,
        digest: format!("{:x}", Sha256::digest(bytes)),
    })
}

fn load_solid(leaf: &AdmittedAssemblyLeaf<'_>) -> Result<Solid, String> {
    if leaf
        .coefficients
        .iter()
        .any(|record| record.sigma_weight != 0.0)
    {
        return Err("Articulation collision solids must have no active SSM coefficients".into());
    }
    ten::integrity::check_whole_file_crc32c(leaf.bytes).map_err(|error| error.to_string())?;
    let mut scratch = [TypedFieldRecord::default(); ten::MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut fields = scratch;
    let view = TypedPayloadResolver::new(leaf.bytes, &[], &mut scratch, &mut fields)
        .map_err(|error| error.to_string())?;
    if view
        .payloads_of_kind(ten::manifold_identity_v2::FIELD_KIND_SIGNED_DISTANCE_BRICK)
        .next()
        .is_some()
    {
        return Err(
            "Articulation sweep requires an authored QuantizedMesh collision boundary".into(),
        );
    }
    let bytes = view
        .section_payload(SectionType::QuantizedMesh)
        .ok_or("Collision leaf has no QuantizedMesh")?;
    let (header, _) = ten::parse_mesh_header(bytes).map_err(|error| error.to_string())?;
    if !(4..=MAX_SOLID_VERTICES).contains(&(header.vertex_count as usize))
        || !(4..=MAX_SOLID_TRIANGLES).contains(&(header.triangle_count as usize))
    {
        return Err(
            "Each collision leaf requires 4..=200000 vertices and 4..=400000 triangles".into(),
        );
    }
    let mesh = ten::decode_mesh_section(bytes).map_err(|error| error.to_string())?;
    let vertices: Vec<_> = mesh
        .positions
        .into_iter()
        .map(|p| p.map(f64::from))
        .collect();
    validate_manifold_shell(&vertices, &mesh.triangles)?;
    let mut surface_ids = vec![0; mesh.triangles.len()];
    if let Some(material) = view.section_payload(SectionType::Materials) {
        let (materials, ranges) =
            ten::material_section_counts(material).map_err(|error| error.to_string())?;
        let mut materials = vec![ten::MaterialRecord::legacy_default(); materials];
        let mut ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            ranges
        ];
        let (_, count) = ten::decode_material_section_into(
            material,
            mesh.triangles.len() as u32 * 3,
            &mut materials,
            &mut ranges,
        )
        .map_err(|error| error.to_string())?;
        for range in &ranges[..count] {
            let first = (range.first_index / 3) as usize;
            let end = first + (range.index_count / 3) as usize;
            surface_ids[first..end].fill(range.semantic_id);
        }
    }
    let motor = decode_iovr_motor(leaf.overrides.local_pga_motor);
    let scale = f64::from(leaf.overrides.uniform_scale);
    if !valid_motor(&motor) || !scale.is_finite() || scale <= 0.0 {
        return Err("Invalid sealed collision leaf placement".into());
    }
    Ok(Solid {
        vertices,
        faces: mesh.triangles,
        surface_ids,
        rest: motor,
        scale,
        slot: leaf.slot,
    })
}

fn decode_iovr_motor(pga: [f32; 8]) -> Motor {
    let [s, x, y, z, dx, dy, dz, ds] = pga.map(f64::from);
    Motor {
        r_w: s,
        r_x: x,
        r_y: y,
        r_z: z,
        d_w: ds,
        d_x: -dx,
        d_y: -dy,
        d_z: -dz,
    }
}

/// Validates a closed consistently oriented 2-manifold triangle shell (supports concave/genus >= 0 parts).
fn validate_manifold_shell(vertices: &[V3], faces: &[[u32; 3]]) -> Result<(), String> {
    if vertices
        .iter()
        .flatten()
        .any(|v| !v.is_finite() || v.abs() > 1e8)
    {
        return Err("Collision leaf contains coordinates outside its finite working range".into());
    }
    let mut edges: BTreeMap<[u32; 2], (usize, i32)> = BTreeMap::new();
    let mut used = vec![false; vertices.len()];
    let mut signed_vol = 0.0f64;
    for &face in faces {
        if face.iter().any(|&vi| vi as usize >= vertices.len()) {
            return Err("Collision leaf triangle index out of bounds".into());
        }
        let [a, b, c] = face.map(|i| vertices[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) <= 1e-24 {
            return Err("Collision boundary has a degenerate face".into());
        }
        signed_vol += dot(a, cross(b, c));
        for (u, v) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
            used[u as usize] = true;
            let entry = edges.entry([u.min(v), u.max(v)]).or_default();
            entry.0 += 1;
            entry.1 += if u < v { 1 } else { -1 };
        }
    }
    if signed_vol.abs() <= 1e-18 {
        return Err("Collision boundary has zero enclosed volume".into());
    }
    if used.contains(&false)
        || edges
            .values()
            .any(|&(count, orientation)| count != 2 || orientation != 0)
    {
        return Err("Collision leaf must be a closed consistently oriented triangle shell".into());
    }
    Ok(())
}

fn fit_hinge(
    fixed: &Solid,
    moving: &Solid,
    pairs: [[Anchor<'_>; 2]; 2],
) -> Result<(V3, V3, f64), String> {
    let anchor = |solid: &Solid, site: Anchor<'_>| {
        let face = solid
            .faces
            .get(site.face)
            .ok_or("Facet anchor is outside the authored collision mesh")?;
        if solid.surface_ids[site.face] != q_hash(site.iri) {
            return Err("Facet IRI differs from the anchored MAT surface".into());
        }
        let local: V3 = std::array::from_fn(|k| {
            (0..3)
                .map(|i| site.barycentric[i] * solid.vertices[face[i] as usize][k])
                .sum()
        });
        Ok::<_, String>(solid.rest.transform_point(local.map(|v| v * solid.scale)))
    };
    let [a, b] = pairs;
    let [af, am, bf, bm] = [
        anchor(fixed, a[0])?,
        anchor(moving, a[1])?,
        anchor(fixed, b[0])?,
        anchor(moving, b[1])?,
    ];
    let (rotation, translation) = moving.rest.to_rotation_translation();
    let rest_norm_sq = rotation.iter().map(|v| v * v).sum::<f64>();
    let inverse_rotation =
        [rotation[0], -rotation[1], -rotation[2], -rotation[3]].map(|v| v / rest_norm_sq.sqrt());
    let inverse = Motor::from_rotation_translation(inverse_rotation, [0.0; 3]);
    let to_local = |p| {
        inverse
            .transform_point(sub(p, translation))
            .map(|v| v / (moving.scale * rest_norm_sq))
    };
    let a = to_local(mul(add(af, am), 0.5));
    let b = to_local(mul(add(bf, bm), 0.5));
    let direction = normalize(sub(b, a))
        .ok_or("The two paired landmark midpoints do not define a hinge axis")?;
    if len(sub(b, a)) * moving.scale <= PIVOT_DRIFT_LIMIT_M {
        return Err("Paired facet stations are too close to define a hinge".into());
    }
    let axis = direction.map(|v| f64::from(v as f32));
    let pivot = mul(add(a, b), 0.5).map(|v| f64::from(v as f32));
    let spread = len(sub(af, am)).max(len(sub(bf, bm)));
    Ok((axis, pivot, spread))
}

#[inline]
fn point(v: V3) -> Point3 {
    Point3::new(v[0], v[1], v[2])
}
#[inline]
fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}
#[inline]
fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}
#[inline]
fn mul(a: V3, scale: f64) -> V3 {
    a.map(|v| v * scale)
}
#[inline]
fn dot(a: V3, b: V3) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
#[inline]
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[inline]
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
#[inline]
fn normalize(a: V3) -> Option<V3> {
    let length = len(a);
    (length > 0.0 && length.is_finite()).then(|| mul(a, 1.0 / length))
}

fn measure_pair_bvh(
    bvh_a: &LocalTriBvh,
    a_verts: &[V3],
    a_surf: &[u64],
    bvh_b: &LocalTriBvh,
    b_verts: &[V3],
    b_surf: &[u64],
    allowed: &BTreeSet<[u64; 2]>,
) -> Separation {
    let extent = bvh_a.root_box().extent().max(bvh_b.root_box().extent());
    let tolerance = 1e-12_f64.max(512.0 * f64::EPSILON * extent);
    let volume = bvh_a.root_box().overlap_volume(&bvh_b.root_box(), tolerance);
    let (distance, allowed_hits, forbidden_hits, proper_crossing) =
        bvh_a.pair_distance_and_hits(bvh_b, a_surf, b_surf, allowed);
    let deep_ab = bvh_b.contains_any_vertex_strictly(a_verts);
    let deep_ba = bvh_a.contains_any_vertex_strictly(b_verts);
    let intersecting = proper_crossing || deep_ab.is_some() || deep_ba.is_some() || forbidden_hits > 0;
    let gap = if intersecting {
        let pen = deep_ab
            .unwrap_or(0.0)
            .max(deep_ba.unwrap_or(0.0))
            .max(if proper_crossing || forbidden_hits > 0 {
                tolerance * 2.0
            } else {
                0.0
            });
        -pen
    } else {
        distance
    };
    Separation {
        gap,
        tolerance,
        distance,
        overlap_bound: if intersecting || distance <= tolerance {
            volume
        } else {
            0.0
        },
        intersecting,
        allowed_hits,
        forbidden_hits,
    }
}

fn triangle_distance_sq(a: [V3; 3], b: [V3; 3]) -> f64 {
    let [a0, a1, a2] = a.map(point);
    let [b0, b1, b2] = b.map(point);
    let face_distances = [a0, a1, a2]
        .into_iter()
        .map(|p| point_triangle_distance_sq_3d(p, b0, b1, b2))
        .chain(
            [b0, b1, b2]
                .into_iter()
                .map(|p| point_triangle_distance_sq_3d(p, a0, a1, a2)),
        );
    let mut best = face_distances.fold(f64::INFINITY, f64::min);
    for i in 0..3 {
        for j in 0..3 {
            best = best.min(segment_distance_sq(
                a[i],
                a[(i + 1) % 3],
                b[j],
                b[(j + 1) % 3],
            ));
        }
    }
    best
}

fn segment_distance_sq(a: V3, b: V3, c: V3, d: V3) -> f64 {
    let [pa, pb, pc, pd] = [a, b, c, d].map(point);
    let u = sub(b, a);
    let v = sub(d, c);
    let w = sub(a, c);
    let n = cross(u, v);
    let determinant = dot(n, n);
    if determinant > 0.0 {
        let u_time = dot(cross(v, w), n) / determinant;
        let v_time = dot(cross(u, w), n) / determinant;
        if (0.0..=1.0).contains(&u_time) && (0.0..=1.0).contains(&v_time) {
            let delta = sub(add(w, mul(u, u_time)), mul(v, v_time));
            return dot(delta, delta);
        }
    }
    [
        point_segment_distance_sq_3d(pa, pc, pd),
        point_segment_distance_sq_3d(pb, pc, pd),
        point_segment_distance_sq_3d(pc, pa, pb),
        point_segment_distance_sq_3d(pd, pa, pb),
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

struct Measurements {
    status: &'static str,
    poses: Vec<Json>,
    clearance_lower_bound: f64,
    pivot_drift: f64,
}

fn measure_sweep(
    geometry: &Geometry,
    joint_kind: JointKind,
    poses: &[Pose],
    axis: V3,
    pivot: V3,
    allowance: f64,
    zones: &[[&str; 2]],
    voids: &[(&str, f64)],
) -> Result<Measurements, String> {
    let axis = normalize(axis).ok_or("Invalid fitted articulation axis direction")?;
    let fixed = geometry.fixed.world(&Motor::identity());
    let fixed_bvh = LocalTriBvh::build(&fixed, &geometry.fixed.faces);
    let protected: Vec<_> = geometry
        .protected
        .iter()
        .map(|solid| {
            let w = solid.world(&Motor::identity());
            let bvh = LocalTriBvh::build(&w, &solid.faces);
            (w, bvh)
        })
        .collect();
    let zones = zones
        .iter()
        .map(|zone| zone.map(q_hash))
        .collect::<BTreeSet<_>>();
    let rest_rot = geometry.moving.rest.to_rotation_translation().0;
    let world_scale = geometry.moving.scale * rest_rot.iter().map(|v| v * v).sum::<f64>();
    let radius = match joint_kind {
        JointKind::Revolute => {
            geometry
                .moving
                .vertices
                .iter()
                .map(|&p| len(cross(sub(p, pivot), axis)))
                .fold(0.0, f64::max)
                * world_scale
        }
        JointKind::Prismatic => world_scale,
    };
    let mut output = Vec::with_capacity(poses.len());
    let mut samples = Vec::with_capacity(poses.len());
    let mut fail = false;
    let mut pivot_drift = 0.0_f64;

    for pose in poses {
        let (q, offset, delta) = match joint_kind {
            JointKind::Revolute => {
                let (sin, cos) = (pose.value * 0.5).sin_cos();
                let q = [cos, axis[0] * sin, axis[1] * sin, axis[2] * sin];
                let spin = Motor::from_rotation_translation(q, [0.0; 3]);
                let offset = sub(pivot, spin.transform_point(pivot));
                let delta = Motor::from_rotation_translation(q, offset);
                (q, offset, delta)
            }
            JointKind::Prismatic => {
                let q = [1.0, 0.0, 0.0, 0.0];
                let offset = mul(axis, pose.value);
                let delta = Motor::from_rotation_translation(q, offset);
                (q, offset, delta)
            }
        };
        let ideal = geometry.moving.world(&delta);
        if ideal
            .iter()
            .flatten()
            .chain(fixed.iter().flatten())
            .chain(protected.iter().flat_map(|(w, _)| w.iter().flatten()))
            .any(|v| !v.is_finite() || v.abs() > 1e8)
        {
            return Err(
                "Articulation placement is outside the supported finite coordinate range".into(),
            );
        }
        if joint_kind == JointKind::Revolute {
            pivot_drift =
                pivot_drift.max(len(sub(pivot, delta.transform_point(pivot))) * world_scale);
        }
        let io = geometry
            .moving
            .rest
            .mul(&Motor::from_rotation_translation(q, mul(offset, geometry.moving.scale)));
        let iovr = [
            io.r_w, io.r_x, io.r_y, io.r_z, -io.d_x, -io.d_y, -io.d_z, io.d_w,
        ]
        .map(|v| v as f32);
        let stored = decode_iovr_motor(iovr);
        if !valid_motor(&stored) {
            return Err("Pose cannot be encoded as a native IOVR motor".into());
        }
        let moved: Vec<_> = geometry
            .moving
            .vertices
            .iter()
            .map(|&point| stored.transform_point(mul(point, geometry.moving.scale)))
            .collect();
        let moved_bvh = LocalTriBvh::build(&moved, &geometry.moving.faces);
        let quantization_error = ideal
            .iter()
            .zip(&moved)
            .map(|(&a, &b)| len(sub(a, b)))
            .fold(0.0, f64::max);
        let scaled_pivot = mul(pivot, geometry.moving.scale);
        let encoded_pivot_drift = match joint_kind {
            JointKind::Revolute => len(sub(
                geometry.moving.rest.transform_point(scaled_pivot),
                stored.transform_point(scaled_pivot),
            )),
            JointKind::Prismatic => 0.0,
        };
        let pair = measure_pair_bvh(
            &fixed_bvh,
            &fixed,
            &geometry.fixed.surface_ids,
            &moved_bvh,
            &moved,
            &geometry.moving.surface_ids,
            &zones,
        );
        let mut clear = pair.gap - pair.tolerance - allowance;
        fail |= pair.intersecting
            || pair.gap < -pair.tolerance
            || pair.forbidden_hits > 0
            || pair.distance + pair.tolerance < allowance;
        let mut void_samples = Vec::with_capacity(voids.len());
        for ((solid, (positions, void_bvh)), (identity, gap_required)) in
            geometry.protected.iter().zip(&protected).zip(voids)
        {
            let guard = measure_pair_bvh(
                void_bvh,
                positions,
                &solid.surface_ids,
                &moved_bvh,
                &moved,
                &geometry.moving.surface_ids,
                &BTreeSet::new(),
            );
            clear = clear.min(guard.gap - guard.tolerance - gap_required);
            fail |= guard.intersecting
                || guard.gap < -guard.tolerance
                || guard.forbidden_hits > 0
                || guard.distance + guard.tolerance < *gap_required;
            void_samples.push(json!({
                "leaf_iri": identity,
                "surface_clearance_mm": guard.distance * 1000.0,
                "separation_lower_bound_mm": (guard.gap - guard.tolerance) * 1000.0,
                "surface_intersection_pairs": guard.forbidden_hits,
            }));
        }
        samples.push(clear - quantization_error);
        let mut entry = json!({
            "seconds": pose.seconds,
            "local_pga_motor": iovr,
            "iovr_quantization_displacement_mm": quantization_error * 1000.0,
            "iovr_pivot_drift_m": encoded_pivot_drift,
            "surface_clearance_mm": pair.distance * 1000.0,
            "penetration_sat_mm": (-pair.gap).max(0.0) * 1000.0,
            "penetration_volume_upper_bound_cm3": 1e6 * pair.overlap_bound,
            "allowed_surface_intersection_pairs": pair.allowed_hits,
            "forbidden_surface_intersection_pairs": pair.forbidden_hits,
            "protected_voids": void_samples,
        });
        if let Some(obj) = entry.as_object_mut() {
            match joint_kind {
                JointKind::Revolute => {
                    obj.insert("angle_rad".into(), json!(pose.value));
                }
                JointKind::Prismatic => {
                    obj.insert("displacement_m".into(), json!(pose.value));
                }
            }
        }
        output.push(entry);
    }
    if pivot_drift > PIVOT_DRIFT_LIMIT_M {
        return Err(format!(
            "Fitted pivot drift {pivot_drift:.12e} m exceeds {PIVOT_DRIFT_LIMIT_M:.12e} m"
        ));
    }
    let clearance_lower_bound = poses
        .windows(2)
        .zip(samples.windows(2))
        .map(|(pose, clear)| {
            clear[0].min(clear[1]) - radius * (pose[1].value - pose[0].value).abs() * 0.5
        })
        .fold(f64::INFINITY, f64::min);
    let status = if fail {
        "fail"
    } else if clearance_lower_bound > 0.0 {
        "pass"
    } else {
        "unverified"
    };
    Ok(Measurements {
        status,
        poses: output,
        clearance_lower_bound,
        pivot_drift,
    })
}

fn seal_receipt(
    receipt: &str,
    context: &str,
    moving: &str,
    status: &str,
    axis: V3,
    pivot: V3,
    rom: [f64; 2],
    source_digest: &str,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let mut model = SemanticModelBuilder::new(limit.min(Q42_BUDGET));
    let mut rows = Vec::with_capacity(16);
    let context = model.bind_iri(context).map_err(|error| error.to_string())?;
    let target = model.bind_iri(moving).map_err(|error| error.to_string())?;
    let receipt = model.bind_iri(receipt).map_err(|error| error.to_string())?;
    let status = match status {
        "pass" => "EngineeringVerified",
        "fail" => "EngineeringFailed",
        _ => "EngineeringUnverified",
    };
    let status_id = model
        .bind_iri(&format!("{NS}{status}"))
        .map_err(|error| error.to_string())?;
    let clinical_review = model
        .bind_iri(&format!("{NS}PendingClinicalReview"))
        .map_err(|error| error.to_string())?;
    let source = model
        .bind_iri(&format!("urn:sha256:{source_digest}"))
        .map_err(|error| error.to_string())?;
    let mut push = |subject, property: &str, object| -> Result<(), String> {
        let predicate = model
            .bind_iri(&format!("{NS}{property}"))
            .map_err(|error| error.to_string())?;
        let parity = NQuin::calculate_parity(subject, predicate, object, context, 0);
        rows.push(NQuin {
            subject,
            predicate,
            object,
            context,
            metadata: 0,
            parity,
        });
        Ok(())
    };
    push(target, "fitReceipt", receipt)?;
    push(receipt, "target", target)?;
    push(receipt, "engineeringGeometryStatus", status_id)?;
    push(receipt, "anatomicalReviewStatus", clinical_review)?;
    push(receipt, "sourceBundleDigest", source)?;
    for (property, number) in [
        "axisX",
        "axisY",
        "axisZ",
        "pivotXMetres",
        "pivotYMetres",
        "pivotZMetres",
        "romMinRadians",
        "romMaxRadians",
        "contactMinRadians",
        "contactMaxRadians",
    ]
    .into_iter()
    .zip(axis.into_iter().chain(pivot).chain(rom).chain(rom))
    {
        push(
            receipt,
            property,
            INLINE_TAG_FLOAT | u64::from((number as f32).to_bits()),
        )?;
    }
    model
        .seal_projection(rows)
        .map_err(|error| error.to_string())
}

fn seal_clearance_receipt(
    receipt: &str,
    context: &str,
    status: &str,
    intersecting_count: usize,
    contact_count: usize,
    near_gap_count: usize,
    disjoint_count: usize,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let mut model = SemanticModelBuilder::new(limit.min(Q42_BUDGET));
    let mut rows = Vec::with_capacity(8);
    let ctx = model.bind_iri(context).map_err(|e| e.to_string())?;
    let rec = model.bind_iri(receipt).map_err(|e| e.to_string())?;
    let status_iri = model
        .bind_iri(&format!(
            "{NS}{}",
            if status == "pass" {
                "AssemblyClearancePass"
            } else {
                "AssemblyClearanceIntersecting"
            }
        ))
        .map_err(|e| e.to_string())?;
    let pred_status = model
        .bind_iri(&format!("{NS}clearanceStatus"))
        .map_err(|e| e.to_string())?;
    rows.push(NQuin {
        subject: rec,
        predicate: pred_status,
        object: status_iri,
        context: ctx,
        metadata: 0,
        parity: NQuin::calculate_parity(rec, pred_status, status_iri, ctx, 0),
    });
    for (name, val) in [
        ("intersectingCount", intersecting_count),
        ("contactCount", contact_count),
        ("nearGapCount", near_gap_count),
        ("disjointCount", disjoint_count),
    ] {
        let p = model
            .bind_iri(&format!("{NS}{name}"))
            .map_err(|e| e.to_string())?;
        let obj = INLINE_TAG_FLOAT | u64::from((val as f32).to_bits());
        rows.push(NQuin {
            subject: rec,
            predicate: p,
            object: obj,
            context: ctx,
            metadata: 0,
            parity: NQuin::calculate_parity(rec, p, obj, ctx, 0),
        });
    }
    model.seal_projection(rows).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use qualia_core_db::{
        container_10d::{
            encode_archetype_ref_record, encode_container, encode_instance_batch,
            encode_manifold_identity_v2, encode_mesh_section, write_node_section_aos,
            ArchetypeDigestAlg, ArchetypeRefRecord, ArchetypeTargetKind, Container10dHeader,
            InstanceBatchRecord, ManifoldIdentityV2, SectionInput, SectionType, StableEntityId,
            FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_INSTANCE_BATCH,
        },
        render::assets::Mesh,
        tensor::Tensor10D,
    };
    use std::sync::atomic::AtomicBool;

    fn make_box_solid(min: [f64; 3], max: [f64; 3]) -> (Vec<V3>, Vec<[u32; 3]>) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let v = vec![
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y1, z0],
            [x0, y1, z0],
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
        ];
        let t = vec![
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
        (v, t)
    }

    fn make_concave_l_solid() -> (Vec<V3>, Vec<[u32; 3]>) {
        // Concave L-bracket extruded along Z in [0, 1].
        let v = vec![
            [0.0, 0.0, 0.0], // 0
            [2.0, 0.0, 0.0], // 1
            [2.0, 1.0, 0.0], // 2
            [1.0, 1.0, 0.0], // 3 (reflex corner)
            [1.0, 2.0, 0.0], // 4
            [0.0, 2.0, 0.0], // 5
            [0.0, 0.0, 1.0], // 6
            [2.0, 0.0, 1.0], // 7
            [2.0, 1.0, 1.0], // 8
            [1.0, 1.0, 1.0], // 9
            [1.0, 2.0, 1.0], // 10
            [0.0, 2.0, 1.0], // 11
        ];
        let t = vec![
            // Bottom cap (CCW from -Z)
            [0, 3, 1],
            [1, 3, 2],
            [0, 5, 3],
            [3, 5, 4],
            // Top cap (CCW from +Z)
            [6, 7, 9],
            [7, 8, 9],
            [6, 9, 11],
            [9, 10, 11],
            // 6 side walls
            [0, 1, 7],
            [0, 7, 6],
            [1, 2, 8],
            [1, 8, 7],
            [2, 3, 9],
            [2, 9, 8],
            [3, 4, 10],
            [3, 10, 9],
            [4, 5, 11],
            [4, 11, 10],
            [5, 0, 6],
            [5, 6, 11],
        ];
        (v, t)
    }

    fn build_10d_box(min: [f32; 3], max: [f32; 3]) -> Vec<u8> {
        let (v, t) = make_box_solid(
            min.map(f64::from),
            max.map(f64::from),
        );
        let pos: Vec<[f32; 3]> = v.into_iter().map(|p| p.map(|c| c as f32)).collect();
        let mesh = Mesh {
            positions: pos,
            triangles: t,
            min,
            max,
        };
        let mut qm = vec![0u8; 4096];
        let qm_len = encode_mesh_section(&mesh, &mut qm).unwrap();
        let sections = [SectionInput {
            section_type: SectionType::QuantizedMesh,
            payload: &qm[..qm_len],
            alignment_tier: ten::AlignmentTier::Page,
            element_count: mesh.positions.len() as u32,
            stride: 0,
        }];
        let mut out = vec![0u8; 8192];
        let total = encode_container(&Container10dHeader::default(), &sections, &mut out).unwrap();
        out.truncate(total);
        ten::seal_whole_file_crc32c(&mut out);
        out
    }

    #[test]
    fn concave_l_pocket_and_prismatic_slide_clear_verified() {
        let (l_verts, l_faces) = make_concave_l_solid();
        validate_manifold_shell(&l_verts, &l_faces).expect("concave shell valid");
        let l_solid = Solid {
            vertices: l_verts,
            faces: l_faces,
            surface_ids: vec![0; 20],
            rest: Motor::identity(),
            scale: 1.0,
            slot: 0,
        };
        // Peg sliding cleanly inside concave notch [1.2, 1.8]^2 x [0, 1] along +Z (linear prismatic!).
        let (p_verts, p_faces) = make_box_solid([1.2, 1.2, 0.0], [1.8, 1.8, 1.0]);
        let peg_solid = Solid {
            vertices: p_verts,
            faces: p_faces,
            surface_ids: vec![0; 12],
            rest: Motor::identity(),
            scale: 1.0,
            slot: 1,
        };
        let geom = Geometry {
            fixed: l_solid,
            moving: peg_solid,
            protected: Vec::new(),
            digest: "test".into(),
        };
        let poses = vec![
            Pose { seconds: 0.0, value: 0.0 },
            Pose { seconds: 0.5, value: 0.05 },
            Pose { seconds: 1.0, value: 0.1 },
        ];
        let m = measure_sweep(
            &geom,
            JointKind::Prismatic,
            &poses,
            [0.0, 0.0, 1.0],
            [0.0; 3],
            0.05, // 50 mm clearance everywhere around peg in [1.2,1.8]^2!
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(m.status, "pass");
        assert!(m.clearance_lower_bound > 0.0);
    }

    #[test]
    fn audit_assembly_clearance_classifies_all_four_regimes_for_10d_aref_inst() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // Unit cube archetype [0,1]^3 encoded as Mode-A `.10d`.
        let arch_bytes = build_10d_box([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        let arch_digest: [u8; 32] = Sha256::digest(&arch_bytes).into();
        let arch_handle = host.encode("10d", arch_bytes).unwrap();

        // Build Mode-B assembly `.10d` with 4 instances via AREF + INST + Tensor10DNodes:
        // slot 0: [0, 1]^3
        // slot 1: [0.5, 1.5] x [0,1]^2  -> INTERSECTING with 0
        // slot 2: [1.0, 2.0] x [0,1]^2  -> CONTACT with 0 (flush at x=1), INTERSECTING with 1
        // slot 3: [1.001, 2.001] ... -> wait: put slot 3 at [2.001, 3.001] -> NEAR_GAP (1mm) with 2, DISJOINT from 0 & 1!
        let mut aref_recs = Vec::new();
        let mut inst_recs = Vec::new();
        let mut node_recs = Vec::new();
        let positions_x = [0.0f32, 0.5, 1.0, 2.001];
        for (slot, &px) in positions_x.iter().enumerate() {
            let aref = ArchetypeRefRecord::new(
                ArchetypeDigestAlg::Sha256,
                ArchetypeTargetKind::Archetype10D,
                0,
                arch_digest,
                [0xA1; 16],
                0x1111_2222,
                0,
            );
            let mut buf = [0u8; ten::ARCHETYPE_REF_RECORD_SIZE];
            encode_archetype_ref_record(&aref, &mut buf).unwrap();
            aref_recs.push(buf);
            inst_recs.push(InstanceBatchRecord {
                entity_id_hash: (slot + 1) as u64,
                uniform_scale: 1.0,
                ..InstanceBatchRecord::default()
            });
            node_recs.push(Tensor10D {
                q: 1.0,
                v: 0.0,
                w: 0.0,
                x: px,
                y: 0.0,
                z: 0.0,
                t: 0.0,
                alpha: 0.0,
                mu: 0.0,
                sigma: 0.0,
            });
        }
        let mut inst_buf = vec![0u8; ten::instance_batch_encoded_len(4).unwrap()];
        let inst_len = encode_instance_batch(&inst_recs, &mut inst_buf).unwrap();
        let mut node_buf = vec![0u8; ten::NodeMiniHeader::payload_bytes(4)];
        let node_len = write_node_section_aos(&node_recs, &mut node_buf).unwrap();

        let mut ext_fields = Vec::new();
        let mut sidecar = Vec::new();
        for (slot, r) in aref_recs.iter().enumerate() {
            ext_fields.push(TypedFieldRecord {
                field_id: (slot + 1) as u64,
                kind: FIELD_KIND_ARCHETYPE_REF,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: sidecar.len() as u64,
                payload_length: r.len() as u64,
            });
            sidecar.extend_from_slice(r);
        }
        ext_fields.push(TypedFieldRecord {
            field_id: (aref_recs.len() + 1) as u64,
            kind: FIELD_KIND_INSTANCE_BATCH,
            flags: 0,
            unit_id: 0,
            payload_section_id: SectionType::FieldSidecar as u32,
            payload_offset: sidecar.len() as u64,
            payload_length: inst_len as u64,
        });
        sidecar.extend_from_slice(&inst_buf[..inst_len]);

        let id = ManifoldIdentityV2 {
            entity_id: StableEntityId([0xB1; 16]),
            profile_id: 1,
            domain_id: 1,
            coordinate_convention_id: 1,
            coordinates: [0.0; 10],
            external_digest: None,
        };
        let mut id_buf = vec![0u8; 4096];
        let id_len = encode_manifold_identity_v2(&id, &ext_fields, &mut id_buf).unwrap();

        let sections = [
            SectionInput {
                section_type: SectionType::Tensor10DNodes,
                payload: &node_buf[..node_len],
                alignment_tier: ten::AlignmentTier::Page,
                element_count: 4,
                stride: 0,
            },
            SectionInput {
                section_type: SectionType::FieldSidecar,
                payload: &sidecar,
                alignment_tier: ten::AlignmentTier::Page,
                element_count: 1,
                stride: 0,
            },
            SectionInput {
                section_type: SectionType::ManifoldIdentityV2,
                payload: &id_buf[..id_len],
                alignment_tier: ten::AlignmentTier::Page,
                element_count: 1,
                stride: 0,
            },
        ];
        let mut asm_bytes = vec![0u8; 16384];
        let asm_len =
            encode_container(&Container10dHeader::default(), &sections, &mut asm_bytes).unwrap();
        asm_bytes.truncate(asm_len);
        ten::seal_whole_file_crc32c(&mut asm_bytes);
        let asm_handle = host.encode("10d", asm_bytes).unwrap();

        let mut args = Args::new();
        args.insert("source".into(), asm_handle);
        args.insert("archetypes".into(), Value::List(vec![arch_handle]));
        args.insert("contact_tolerance_mm".into(), Value::F64(0.1));
        args.insert("near_gap_mm".into(), Value::F64(5.0));

        let res = host.audit_assembly_clearance(&args).unwrap();
        let rec = record(&res).unwrap();
        assert_eq!(integer(rec.get("intersecting_count").unwrap(), "ic").unwrap(), 2); // (0,1) & (1,2)
        assert_eq!(integer(rec.get("contact_count").unwrap(), "cc").unwrap(), 1);      // (0,2)
        assert_eq!(integer(rec.get("near_gap_count").unwrap(), "nc").unwrap(), 1);     // (2,3) 1mm gap
        assert_eq!(integer(rec.get("disjoint_count").unwrap(), "dc").unwrap(), 2);     // (0,3) & (1,3)
    }

    #[test]
    fn bvh_box_overlaps_tol_matches_margin() {
        let a = BvhBox { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] };
        let b = BvhBox { min: [1.5, 0.0, 0.0], max: [2.5, 1.0, 1.0] };
        assert!(!a.overlaps_tol(&b, 0.25));
        assert!(a.overlaps_tol(&b, 0.5));
    }
}
