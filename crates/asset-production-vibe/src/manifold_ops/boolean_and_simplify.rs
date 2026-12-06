//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use qualia_core_db::specialized_libs::computational_geometry::{
    self as cg, AnisotropicRemeshOptions, AnisotropyField, DecimateOptions, MetricTensor, Point3,
    RemeshOptions, boolean_3::Boolean3Op,
};
use vibe::Value;
use crate::{Args, Artifact, AssetHost, count, fields, integer, list, num, number, required, text};
use super::{is_production_handle, production_simplify};

impl AssetHost<'_> {
    pub(super) fn manifold_boolean_3d(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["a", "b", "op"])?;
        let op_str = text(required(a, "op")?)?;
        let op = match op_str {
            "union" => Boolean3Op::Union,
            "intersection" => Boolean3Op::Intersection,
            "difference" => Boolean3Op::Difference,
            _ => {
                return Err(format!(
                    "Unknown boolean operation: {op_str}; expected 'union', 'intersection', or 'difference'"
                ))
            }
        };

        let (va, ta) = {
            let Artifact::Mesh(mesh_a) = self.workspace.get(required(a, "a")?)? else {
                return Err("Expected mesh handle for 'a'".into());
            };
            let va: Vec<Point3> = mesh_a
                .positions
                .iter()
                .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                .collect();
            let ta = mesh_a.triangles.clone();
            (va, ta)
        };

        let (vb, tb) = {
            let Artifact::Mesh(mesh_b) = self.workspace.get(required(a, "b")?)? else {
                return Err("Expected mesh handle for 'b'".into());
            };
            let vb: Vec<Point3> = mesh_b
                .positions
                .iter()
                .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                .collect();
            let tb = mesh_b.triangles.clone();
            (vb, tb)
        };

        // Production envelope matches mesh_budget (200k/400k), not the old 50k/100k authoring cap.
        let req_v = cg::required_vertices_3(va.len(), vb.len(), ta.len(), tb.len());
        let req_t = cg::required_triangles_3(ta.len(), tb.len());
        let max_v = req_v.min(200_000);
        let max_t = req_t.min(400_000);
        self.mesh_budget(max_v, max_t)?;

        let mut out_v = vec![Point3::default(); max_v];
        let mut out_t = vec![[0u32; 3]; max_t];

        let (nv, nt) = cg::boolean_3(
            &va,
            &ta,
            &vb,
            &tb,
            op,
            &mut out_v,
            &mut out_t,
        )
        .map_err(|e| format!("Boolean 3D failed: {e:?}"))?;

        out_v.truncate(nv);
        out_t.truncate(nt);
        // Charge BVH/GWN work for every boolean operation cleanly.
        self.charge((ta.len() + tb.len()).saturating_mul(16) + nt.saturating_mul(8), nt.saturating_mul(24))?;
        // Qualify union topology before publishing it. The legacy fragment
        // classifier can leave open cut boundaries on curved intersections.
        if op == Boolean3Op::Union {
            self.charge(nt.saturating_mul(8), nt.saturating_mul(12))?;
            if crate::boolean_conforming::closed_oriented(&out_t, out_v.len()).is_err() {
                drop(out_v);
                drop(out_t);
                let inputs = (va.len() + vb.len()).saturating_mul(std::mem::size_of::<Point3>())
                    .saturating_add((ta.len() + tb.len()).saturating_mul(std::mem::size_of::<[u32; 3]>()));
                // Authoring leftover (production16: 256 MiB aggregate) must admit
                // conforming scratch. Preview 64 MiB leftover cannot.
                let bytes = self.limits.total_resource_bytes.saturating_sub(self.workspace.bytes).saturating_sub(inputs);
                let work = usize::try_from(self.limits.asset_work_units.saturating_sub(self.work)).unwrap_or(usize::MAX);
                let cancel = self.cancel;
                let (vertices, triangles, consumed) = crate::boolean_conforming::conforming_union(
                    &va, &ta, &vb, &tb, bytes, work,
                    &|| cancel.load(std::sync::atomic::Ordering::Acquire),
                ).map_err(|e| format!("legacy union produced an open/nonmanifold surface; conforming fallback: {e}"))?;
                self.charge(consumed, 0)?;
                return self.store_mesh(vertices, triangles);
            }
        }
        self.store_mesh(out_v, out_t)
    }

    pub(super) fn manifold_simplify(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "target_triangles",
                "max_error",
                "mode",
                "iterations",
                "target_edge_length",
                "target_edge",
                "metric",
                "domains",
                "locks",
            ],
        )?;
        let mode = match a.get("mode") {
            Some(v) => text(v)?,
            None => "decimate",
        };
        if production_simplify::is_optimize_mode(mode)
            && a.get("domains").is_none()
            && a.get("locks").is_none()
        {
            self.manifold_simplify_optimize_tessellation(a)
        } else if production_simplify::is_semantic_mode(mode) {
            match self.manifold_simplify_semantic(a) {
                Ok(handle) => Ok(handle),
                Err(err)
                    if production_simplify::is_optimize_mode(mode)
                        && production_simplify::is_admitted_tessellation_dead_end(&err) =>
                {
                    self.manifold_simplify_optimize_tessellation(a)
                }
                Err(err) => Err(err),
            }
        } else {
            match mode {
                "decimate" => self.manifold_simplify_decimate(a),
                "remesh" => self.manifold_simplify_remesh(a),
                "anisotropic" => self.manifold_simplify_anisotropic(a),
                _ => Err(
                    "Unknown simplify mode: expected 'decimate' (QEM), 'remesh' (isotropic), 'anisotropic', or 'semantic'/'optimize' (admitted transfer; tessellation cost, not model degradation)"
                        .into(),
                ),
            }
        }
    }

    fn simplify_mesh_buffers(&self, a: &Args) -> Result<(Vec<Point3>, Vec<[u32; 3]>), String> {
        let Artifact::Mesh(mesh) = self.workspace.get(required(a, "mesh")?)? else {
            return Err("Expected mesh handle".into());
        };
        let v: Vec<Point3> = mesh
            .positions
            .iter()
            .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
            .collect();
        let t = mesh.triangles.clone();
        Ok((v, t))
    }

    fn manifold_simplify_decimate(&mut self, a: &Args) -> Result<Value, String> {
        let target_triangles = integer(required(a, "target_triangles")?, "target_triangles")?;
        if target_triangles < 4 || target_triangles > 200_000 {
            return Err("target_triangles outside 4..=200000 range".into());
        }
        let max_error = number(a, "max_error", 0.05)?;
        if !max_error.is_finite() || max_error < 1e-6 || max_error > 1e4 {
            return Err("max_error outside 1e-6..=1e4 range".into());
        }

        let (vertices, triangles) = self.simplify_mesh_buffers(a)?;
        let nv = vertices.len();
        let nt = triangles.len();
        if nt < 4 || nv < 3 {
            return Err("Mesh has too few triangles or vertices for simplification".into());
        }

        self.charge((nv + nt) * 20, nv * 64 + nt * 32)?;

        let target_faces = target_triangles.min(nt);
        let mut out_v = vec![Point3::default(); nv];
        let mut out_t = vec![[0u32; 3]; nt];

        let report = cg::decimate_qem(
            &vertices,
            &triangles,
            DecimateOptions {
                target_faces,
                max_error: Some(max_error),
            },
            &mut out_v,
            &mut out_t,
        )
        .map_err(|e| format!("Simplify decimation failed: {e:?}"))?;

        out_v.truncate(report.vertices);
        out_t.truncate(report.faces);
        self.store_mesh(out_v, out_t)
    }

    /// Runtime tessellation for `mode=optimize` after admitted search finds no
    /// legal collapse: coplanar region merge, then QualiaDB semantic QEM
    /// (`decimate_semantic_qem_3`) with domain/lock attributes. Source handle
    /// is unchanged; a closed solid stays closed.
    fn manifold_simplify_optimize_tessellation(&mut self, a: &Args) -> Result<Value, String> {
        let target_triangles = integer(required(a, "target_triangles")?, "target_triangles")?;
        if target_triangles < 4 || target_triangles > 200_000 {
            return Err("target_triangles outside 4..=200000 range".into());
        }
        let max_error = match a.get("max_error") {
            None => None,
            Some(v) => {
                let value = num(v)?;
                if !value.is_finite() || value < 0.0 || value > 1e4 {
                    return Err("max_error outside 0..=1e4 range".into());
                }
                Some(value)
            }
        };
        let (mut vertices, mut triangles) = self.simplify_mesh_buffers(a)?;
        let nv = vertices.len();
        let nt = triangles.len();
        if nt < 4 || nv < 3 {
            return Err("Mesh has too few triangles or vertices for simplification".into());
        }
        let input_closed =
            crate::boolean_conforming::closed_oriented(&triangles, vertices.len()).is_ok();
        self.charge((nv + nt) * 20, nv * 96 + nt * 48)?;

        if a.get("domains").is_none() && a.get("locks").is_none() {
            let labels = vec![0u32; triangles.len()];
            if let Ok(simplified) = cg::simplify_coplanar_regions(
                &vertices,
                &triangles,
                &labels,
                &cg::SimplifyOptions {
                    use_exact_coplanarity: true,
                    preserve_region_labels: false,
                },
            ) {
                if simplified.triangles.len() >= 4
                    && (!input_closed
                        || crate::boolean_conforming::closed_oriented(
                            &simplified.triangles,
                            simplified.vertices.len(),
                        )
                        .is_ok())
                {
                    vertices = simplified.vertices;
                    triangles = simplified.triangles;
                }
            }
        }

        let target_faces = target_triangles.min(triangles.len());
        if a.get("domains").is_none()
            && a.get("locks").is_none()
            && triangles.len() > target_faces.saturating_mul(2)
        {
            let mean = mean_triangle_edge_length(&vertices, &triangles);
            let target_edge =
                (mean * (triangles.len() as f64 / target_faces.max(1) as f64).sqrt()).max(1e-6);
            let iterations = 3u32;
            let (cap_v, cap_t) =
                cg::required_output_capacity(vertices.len(), triangles.len(), iterations);
            let cap_v = cap_v.min(200_000);
            let cap_t = cap_t.min(400_000);
            self.mesh_budget(cap_v, cap_t)?;
            let mut remesh_v = vec![Point3::default(); cap_v];
            let mut remesh_t = vec![[0u32; 3]; cap_t];
            if let Ok(report) = cg::isotropic_remesh(
                &vertices,
                &triangles,
                RemeshOptions {
                    target_edge_length: target_edge,
                    iterations,
                },
                &mut remesh_v,
                &mut remesh_t,
            ) {
                remesh_v.truncate(report.vertex_count);
                remesh_t.truncate(report.triangle_count);
                if remesh_t.len() >= 4
                    && (!input_closed
                        || crate::boolean_conforming::closed_oriented(
                            &remesh_t,
                            remesh_v.len(),
                        )
                        .is_ok())
                {
                    vertices = remesh_v;
                    triangles = remesh_t;
                }
            }
        }

        let nv = vertices.len();
        let nt = triangles.len();
        let domain_tags = self.semantic_domain_tags(a, nv)?;
        let locked = self.semantic_locks(a, nv)?;
        let mut attributes = vec![cg::SemanticVertexAttributes::default(); nv];
        for i in 0..nv {
            attributes[i].subpart_tag = domain_tags[i] as u32;
            attributes[i].cluster_border_locked = locked[i];
        }
        let target_faces = target_triangles.min(nt);
        if target_faces >= nt {
            if input_closed {
                crate::boolean_conforming::closed_oriented(&triangles, vertices.len()).map_err(
                    |e| format!("optimize must keep a closed, oriented solid: {e}"),
                )?;
            }
            return self.store_mesh(vertices, triangles);
        }

        let mut out_v = vec![Point3::default(); nv];
        let mut out_a = vec![cg::SemanticVertexAttributes::default(); nv];
        let mut out_t = vec![[0u32; 3]; nt];
        let report = cg::decimate_semantic_qem_3(
            &vertices,
            &attributes,
            &triangles,
            DecimateOptions {
                target_faces,
                max_error,
            },
            cg::SemanticDecimateWeights::default(),
            &mut out_v,
            &mut out_a,
            &mut out_t,
        )
        .map_err(|e| format!("optimize semantic QEM failed: {e:?}"))?;
        out_v.truncate(report.vertices);
        out_t.truncate(report.faces);
        if input_closed
            && crate::boolean_conforming::closed_oriented(&out_t, out_v.len()).is_err()
        {
            let mut qem_v = vec![Point3::default(); nv];
            let mut qem_t = vec![[0u32; 3]; nt];
            let qem = cg::decimate_qem(
                &vertices,
                &triangles,
                DecimateOptions {
                    target_faces,
                    max_error,
                },
                &mut qem_v,
                &mut qem_t,
            )
            .map_err(|e| format!("optimize QEM fallback failed: {e:?}"))?;
            qem_v.truncate(qem.vertices);
            qem_t.truncate(qem.faces);
            crate::boolean_conforming::closed_oriented(&qem_t, qem_v.len()).map_err(|e| {
                format!("optimize must keep a closed, oriented solid: {e}")
            })?;
            return self.store_mesh(qem_v, qem_t);
        }
        if input_closed {
            crate::boolean_conforming::closed_oriented(&out_t, out_v.len()).map_err(|e| {
                format!("optimize must keep a closed, oriented solid: {e}")
            })?;
        }
        self.store_mesh(out_v, out_t)
    }

    fn manifold_simplify_remesh(&mut self, a: &Args) -> Result<Value, String> {
        let (vertices, triangles) = self.simplify_mesh_buffers(a)?;
        let nv = vertices.len();
        let nt = triangles.len();
        if nt < 1 || nv < 3 {
            return Err("Mesh has too few triangles or vertices for remesh".into());
        }
        let iterations = count(a, "iterations", 3, 8)? as u32;
        let target_edge_length = if a.get("target_edge_length").is_some() {
            let l = number(a, "target_edge_length", 1.0)?;
            if !l.is_finite() || l <= 0.0 {
                return Err("target_edge_length must be finite and > 0".into());
            }
            l
        } else {
            let mean = mean_triangle_edge_length(&vertices, &triangles);
            let target_triangles = match a.get("target_triangles") {
                Some(v) => integer(v, "target_triangles")?.max(1),
                None => nt.max(1),
            };
            (mean * (nt as f64 / target_triangles as f64).sqrt()).max(1e-6)
        };
        let (cap_v, cap_t) = cg::required_output_capacity(nv, nt, iterations);
        let cap_v = cap_v.min(200_000);
        let cap_t = cap_t.min(400_000);
        self.mesh_budget(cap_v, cap_t)?;
        let mut out_v = vec![Point3::default(); cap_v];
        let mut out_t = vec![[0u32; 3]; cap_t];
        let report = cg::isotropic_remesh(
            &vertices,
            &triangles,
            RemeshOptions {
                target_edge_length,
                iterations,
            },
            &mut out_v,
            &mut out_t,
        )
        .map_err(|e| format!("Simplify remesh failed: {e:?}"))?;
        out_v.truncate(report.vertex_count);
        out_t.truncate(report.triangle_count);
        self.store_mesh(out_v, out_t)
    }

    fn manifold_simplify_anisotropic(&mut self, a: &Args) -> Result<Value, String> {
        let (vertices, triangles) = self.simplify_mesh_buffers(a)?;
        let nv = vertices.len();
        let nt = triangles.len();
        if nt < 1 || nv < 3 {
            return Err("Mesh has too few triangles or vertices for anisotropic remesh".into());
        }
        let iterations = count(a, "iterations", 2, 8)? as u32;
        let field = anisotropy_field_from_args(a, &vertices, &triangles)?;
        let (cap_v, cap_t) = cg::required_anisotropic_output_capacity(nv, nt, iterations);
        let cap_v = cap_v.min(200_000);
        let cap_t = cap_t.min(400_000);
        self.mesh_budget(cap_v, cap_t)?;
        let mut out_v = vec![Point3::default(); cap_v];
        let mut out_t = vec![[0u32; 3]; cap_t];
        let report = cg::anisotropic_remesh(
            &vertices,
            &triangles,
            &field,
            &[],
            &[],
            AnisotropicRemeshOptions {
                iterations,
                ..AnisotropicRemeshOptions::default()
            },
            &mut out_v,
            &mut out_t,
        )
        .map_err(|e| format!("Simplify anisotropic remesh failed: {e:?}"))?;
        out_v.truncate(report.vertex_count);
        out_t.truncate(report.triangle_count);
        self.store_mesh(out_v, out_t)
    }

    fn manifold_simplify_semantic(&mut self, a: &Args) -> Result<Value, String> {
        let request = production_simplify::parse_semantic_request(a)?;
        let (vertices, triangles) = self.simplify_mesh_buffers(a)?;
        let nv = vertices.len();
        let nt = triangles.len();
        production_simplify::validate_semantic_input(nv, nt, request.target_triangles)?;
        let input_closed =
            crate::boolean_conforming::closed_oriented(&triangles, vertices.len()).is_ok();
        let domain_tags = self.semantic_domain_tags(a, nv)?;
        let locked = self.semantic_locks(a, nv)?;
        let scratch = production_simplify::estimated_scratch_bytes(nv, nt)?;
        self.charge((nv + nt) * 20, scratch)?;
        let byte_limit = self
            .limits
            .total_resource_bytes
            .saturating_sub(self.workspace.bytes);
        let work_limit = self.limits.asset_work_units.saturating_sub(self.work);
        let cancelled = self.cancel.load(std::sync::atomic::Ordering::Acquire);
        let (out_v, out_t) = production_simplify::decimate_semantic_admitted(
            &vertices,
            &triangles,
            request.target_triangles,
            request.max_error,
            &domain_tags,
            &locked,
            byte_limit,
            work_limit,
            cancelled,
        )?;
        if input_closed {
            crate::boolean_conforming::closed_oriented(&out_t, out_v.len()).map_err(|e| {
                format!("optimize must keep a closed, oriented solid: {e}")
            })?;
        }
        self.store_mesh(out_v, out_t)
    }

    fn semantic_domain_tags(&self, a: &Args, vertex_count: usize) -> Result<Vec<u64>, String> {
        match a.get("domains") {
            None => Ok(vec![0; vertex_count]),
            Some(value) if is_production_handle(value) => match self.workspace.get(value)? {
                Artifact::Encoded(resource) => {
                    production_simplify::decode_domain_bytes(&resource.bytes, vertex_count)
                }
                _ => Err("domains handle must be an encoded u64-per-vertex resource".into()),
            },
            Some(value) => production_simplify::parse_domain_list(value, vertex_count),
        }
    }

    fn semantic_locks(&self, a: &Args, vertex_count: usize) -> Result<Vec<bool>, String> {
        match a.get("locks") {
            None => Ok(vec![false; vertex_count]),
            Some(value) if is_production_handle(value) => match self.workspace.get(value)? {
                Artifact::Encoded(resource) => {
                    production_simplify::decode_lock_bytes(&resource.bytes, vertex_count)
                }
                _ => Err("locks handle must be an encoded per-vertex lock resource".into()),
            },
            Some(value) => production_simplify::parse_lock_list(value, vertex_count),
        }
    }
}

fn anisotropy_field_from_args(
    a: &Args,
    vertices: &[Point3],
    triangles: &[[u32; 3]],
) -> Result<AnisotropyField, String> {
    if let Some(mval) = a.get("metric") {
        let comps = list(mval)?;
        if comps.len() != 6 {
            return Err("metric requires 6 numbers [m00, m10, m11, m20, m21, m22]".into());
        }
        let metric = MetricTensor {
            m00: num(&comps[0])?,
            m10: num(&comps[1])?,
            m11: num(&comps[2])?,
            m20: num(&comps[3])?,
            m21: num(&comps[4])?,
            m22: num(&comps[5])?,
        };
        if !metric.is_positive_definite() {
            return Err("metric is not positive definite".into());
        }
        return Ok(AnisotropyField::Uniform { metric });
    }
    if a.get("target_edge").is_some() {
        let h = number(a, "target_edge", 1.0)?;
        if !h.is_finite() || h <= 0.0 {
            return Err("target_edge must be finite and > 0".into());
        }
        return Ok(AnisotropyField::Uniform {
            metric: MetricTensor::isotropic(h),
        });
    }
    Ok(AnisotropyField::Background {
        bg_metrics: per_vertex_isotropic_metrics(vertices, triangles),
        bg_vertices: vertices.to_vec(),
        bg_triangles: triangles.to_vec(),
        extrapolate: true,
    })
}

fn per_vertex_isotropic_metrics(vertices: &[Point3], triangles: &[[u32; 3]]) -> Vec<MetricTensor> {
    let nv = vertices.len();
    let mut sum = vec![0.0f64; nv];
    let mut cnt = vec![0u32; nv];
    let mut seen = BTreeSet::new();
    for tri in triangles {
        for k in 0..3 {
            let i = tri[k] as usize;
            let j = tri[(k + 1) % 3] as usize;
            if i >= nv || j >= nv || i == j {
                continue;
            }
            let edge = if i < j { (i, j) } else { (j, i) };
            if !seen.insert(edge) {
                continue;
            }
            let a = vertices[edge.0];
            let b = vertices[edge.1];
            let dx = a.x - b.x;
            let dy = a.y - b.y;
            let dz = a.z - b.z;
            let len = (dx * dx + dy * dy + dz * dz).sqrt();
            sum[edge.0] += len;
            cnt[edge.0] += 1;
            sum[edge.1] += len;
            cnt[edge.1] += 1;
        }
    }
    let mut out = Vec::with_capacity(nv);
    for i in 0..nv {
        let h = if cnt[i] > 0 {
            sum[i] / f64::from(cnt[i])
        } else {
            1.0
        };
        out.push(MetricTensor::isotropic(h.clamp(1e-4, 1e2)));
    }
    out
}

fn mean_triangle_edge_length(vertices: &[Point3], triangles: &[[u32; 3]]) -> f64 {
    let mut sum = 0.0;
    let mut n = 0.0;
    for tri in triangles {
        for k in 0..3 {
            let a = vertices[tri[k] as usize];
            let b = vertices[tri[(k + 1) % 3] as usize];
            let dx = a.x - b.x;
            let dy = a.y - b.y;
            let dz = a.z - b.z;
            sum += (dx * dx + dy * dy + dz * dz).sqrt();
            n += 1.0;
        }
    }
    if n > 0.0 {
        sum / n
    } else {
        1.0
    }
}

#[cfg(test)]
mod wp18_boolean_tests {
    use super::*;
    use qualia_core_db::render::assets::Mesh;
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;

    fn make_box_mesh(min: [f32; 3], max: [f32; 3]) -> Mesh {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let positions = vec![
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y1, z0],
            [x0, y1, z0],
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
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
        Mesh {
            positions,
            triangles,
            min,
            max,
        }
    }

    #[test]
    fn boolean_3d_union_difference_intersection_with_bvh_gwn() {
        let mut limits = crate::ToolLimits::default();
        // Conforming union fallback requires production16 (256 MiB) aggregate scratch budget.
        limits.total_resource_bytes = 256 * 1024 * 1024;
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: crate::AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let a = host
            .workspace
            .insert(Artifact::Mesh(make_box_mesh([0., 0., 0.], [2., 2., 2.])), &limits)
            .unwrap();
        let b = host
            .workspace
            .insert(Artifact::Mesh(make_box_mesh([1., 0.5, 0.5], [3., 1.5, 1.5])), &limits)
            .unwrap();

        for op in ["union", "difference", "intersection"] {
            let mut args = BTreeMap::new();
            args.insert("a".into(), a.clone());
            args.insert("b".into(), b.clone());
            args.insert("op".into(), Value::String(op.into()));
            let out = host.manifold_boolean_3d(&args).expect(op);
            let Artifact::Mesh(m) = host.workspace.get(&out).unwrap() else {
                panic!("expected mesh");
            };
            assert!(!m.triangles.is_empty(), "{op} produced empty mesh");
        }
    }
}
