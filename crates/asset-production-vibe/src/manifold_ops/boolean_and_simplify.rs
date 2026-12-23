//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use qualia_core_db::specialized_libs::computational_geometry::{
    self as cg, AnisotropicRemeshOptions, AnisotropyField, DecimateOptions, MetricTensor, Point3,
    RemeshOptions, boolean_3::Boolean3Op,
};
use vibe::Value;
use crate::{Args, Artifact, AssetHost, count, fields, integer, list, num, number, record, required, text};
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

    fn simplify_mesh_imported(
        &self,
        a: &Args,
    ) -> Result<Option<std::sync::Arc<qualia_core_db::render::assets::ImportedMesh>>, String> {
        let mesh_val = required(a, "mesh")?;
        let index = integer(required(record(mesh_val)?, "handle")?, "handle")?;
        Ok(self.workspace.imported.get(index).and_then(|v| v.clone()))
    }

    fn store_mesh_with_submeshes(
        &mut self,
        vertices: Vec<Point3>,
        triangles: Vec<[u32; 3]>,
        source: &qualia_core_db::render::assets::ImportedMesh,
        ranges: Vec<qualia_core_db::container_10d::SubmeshRange>,
        transferred_uvs: Option<Vec<[f32; 2]>>,
    ) -> Result<Value, String> {
        let handle = self.store_mesh(vertices, triangles)?;
        let out_index = integer(required(record(&handle)?, "handle")?, "handle")?;
        let out_mesh = self.mesh(&handle)?.clone();
        let used_mat_ids: BTreeSet<u64> = ranges.iter().map(|r| r.material_id).collect();
        let mut materials: Vec<_> = source
            .materials
            .iter()
            .filter(|m| used_mat_ids.contains(&m.id))
            .cloned()
            .collect();
        materials.sort_by_key(|m| m.id);
        materials.dedup_by_key(|m| m.id);
        let needs_tangents = source.tangents.is_some()
            || materials.iter().any(|m| m.normal_texture != [0u8; 32]);
        let tangents = if needs_tangents {
            Some(compute_simplified_mesh_tangents(
                &out_mesh.positions,
                &out_mesh.triangles,
            ))
        } else {
            None
        };
        self.workspace.imported[out_index] = Some(std::sync::Arc::new(
            qualia_core_db::render::assets::ImportedMesh {
                mesh: out_mesh,
                normals: None,
                tangents,
                texture_coordinates_0: transferred_uvs,
                materials,
                texture_dependencies: source.texture_dependencies.clone(),
                submeshes: ranges,
            },
        ));
        Ok(handle)
    }

    fn simplify_multipart_decimate_like(
        &mut self,
        vertices: &[Point3],
        triangles: &[[u32; 3]],
        source: &qualia_core_db::render::assets::ImportedMesh,
        target_triangles: usize,
        max_error: Option<f64>,
        domain_tags: Option<&[u64]>,
        locked: Option<&[bool]>,
    ) -> Result<Value, String> {
        let valid_ranges = extract_valid_submesh_ranges(source, triangles.len())
            .ok_or("Invalid submesh ranges on multi-part mesh")?;
        let part_counts: Vec<usize> = valid_ranges
            .iter()
            .map(|r| (r.index_count as usize) / 3)
            .collect();
        let targets = distribute_submesh_targets(&part_counts, target_triangles);
        let shared = mark_shared_submesh_vertices(vertices.len(), triangles, &valid_ranges);

        let src_uvs = source
            .texture_coordinates_0
            .as_deref()
            .filter(|u| u.len() == vertices.len());
        let mut combined_v: Vec<Point3> = Vec::new();
        let mut combined_t: Vec<[u32; 3]> = Vec::new();
        let mut combined_uv: Option<Vec<[f32; 2]>> = src_uvs.map(|_| Vec::new());
        let mut new_ranges: Vec<qualia_core_db::container_10d::SubmeshRange> =
            Vec::with_capacity(valid_ranges.len());

        for (range, &part_target) in valid_ranges.iter().zip(&targets) {
            let start_tri = (range.first_index as usize) / 3;
            let end_tri = start_tri + (range.index_count as usize) / 3;
            let (local_v, local_t, global_indices) =
                extract_local_submesh(vertices, &triangles[start_tri..end_tri]);
            let local_uvs: Option<Vec<[f32; 2]>> = src_uvs.map(|uv_all| {
                global_indices
                    .iter()
                    .map(|&gi| uv_all[gi])
                    .collect()
            });
            let local_nt = local_t.len();
            let local_nv = local_v.len();
            let has_shared = global_indices.iter().any(|&gi| shared[gi]);
            let has_explicit_locks = locked.is_some_and(|l| global_indices.iter().any(|&gi| l[gi]));
            let has_explicit_domains = domain_tags.is_some();

            let (sub_v, sub_t) = if part_target >= local_nt || local_nt <= 4 || local_nv < 3 {
                (local_v.clone(), local_t)
            } else if has_shared || has_explicit_locks || has_explicit_domains {
                let mut attrs = vec![cg::SemanticVertexAttributes::default(); local_nv];
                for (li, &gi) in global_indices.iter().enumerate() {
                    if let Some(tags) = domain_tags {
                        attrs[li].subpart_tag = tags[gi] as u32;
                    }
                    attrs[li].cluster_border_locked =
                        shared[gi] || locked.is_some_and(|l| l[gi]);
                }
                let mut out_v = vec![Point3::default(); local_nv];
                let mut out_a = vec![cg::SemanticVertexAttributes::default(); local_nv];
                let mut out_t = vec![[0u32; 3]; local_nt];
                match cg::decimate_semantic_qem_3(
                    &local_v,
                    &attrs,
                    &local_t,
                    DecimateOptions {
                        target_faces: part_target.max(4),
                        max_error,
                    },
                    cg::SemanticDecimateWeights::default(),
                    &mut out_v,
                    &mut out_a,
                    &mut out_t,
                ) {
                    Ok(report) if report.faces > 0 && report.vertices >= 3 => {
                        out_v.truncate(report.vertices);
                        out_t.truncate(report.faces);
                        (out_v, out_t)
                    }
                    _ => (local_v.clone(), local_t),
                }
            } else {
                let mut out_v = vec![Point3::default(); local_nv];
                let mut out_t = vec![[0u32; 3]; local_nt];
                match cg::decimate_qem(
                    &local_v,
                    &local_t,
                    DecimateOptions {
                        target_faces: part_target.max(4),
                        max_error,
                    },
                    &mut out_v,
                    &mut out_t,
                ) {
                    Ok(report) if report.faces > 0 && report.vertices >= 3 => {
                        out_v.truncate(report.vertices);
                        out_t.truncate(report.faces);
                        (out_v, out_t)
                    }
                    _ => (local_v.clone(), local_t),
                }
            };

            if let (Some(dst_uv), Some(ref_uv)) = (combined_uv.as_mut(), local_uvs.as_deref()) {
                transfer_submesh_nearest_uvs(&sub_v, &local_v, ref_uv, dst_uv);
            }

            let first_index = (combined_t.len() * 3) as u32;
            let v_offset = combined_v.len() as u32;
            combined_v.extend_from_slice(&sub_v);
            for tri in &sub_t {
                combined_t.push([tri[0] + v_offset, tri[1] + v_offset, tri[2] + v_offset]);
            }
            new_ranges.push(qualia_core_db::container_10d::SubmeshRange {
                first_index,
                index_count: (sub_t.len() * 3) as u32,
                material_id: range.material_id,
                semantic_id: range.semantic_id,
            });
        }

        self.store_mesh_with_submeshes(combined_v, combined_t, source, new_ranges, combined_uv)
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

        if let Some(source) = self.simplify_mesh_imported(a)? {
            if extract_valid_submesh_ranges(&source, nt).is_some() {
                return self.simplify_multipart_decimate_like(
                    &vertices,
                    &triangles,
                    &source,
                    target_triangles,
                    Some(max_error),
                    None,
                    None,
                );
            }
        }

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

        if let Some(source) = self.simplify_mesh_imported(a)? {
            if extract_valid_submesh_ranges(&source, nt).is_some() {
                let domain_tags = if a.get("domains").is_some() {
                    Some(self.semantic_domain_tags(a, nv)?)
                } else {
                    None
                };
                let locked = if a.get("locks").is_some() {
                    Some(self.semantic_locks(a, nv)?)
                } else {
                    None
                };
                return self.simplify_multipart_decimate_like(
                    &vertices,
                    &triangles,
                    &source,
                    target_triangles,
                    max_error,
                    domain_tags.as_deref(),
                    locked.as_deref(),
                );
            }
        }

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
        if let Some(source) = self.simplify_mesh_imported(a)? {
            if let Some(valid_ranges) = extract_valid_submesh_ranges(&source, nt) {
                let shared = mark_shared_submesh_vertices(nv, &triangles, &valid_ranges);
                let src_uvs = source
                    .texture_coordinates_0
                    .as_deref()
                    .filter(|u| u.len() == nv);
                let mut combined_v = Vec::new();
                let mut combined_t = Vec::new();
                let mut combined_uv: Option<Vec<[f32; 2]>> = src_uvs.map(|_| Vec::new());
                let mut new_ranges = Vec::with_capacity(valid_ranges.len());
                for range in &valid_ranges {
                    let start_tri = (range.first_index as usize) / 3;
                    let end_tri = start_tri + (range.index_count as usize) / 3;
                    let (local_v, local_t, global_indices) =
                        extract_local_submesh(&vertices, &triangles[start_tri..end_tri]);
                    let local_uvs: Option<Vec<[f32; 2]>> = src_uvs.map(|uv_all| {
                        global_indices.iter().map(|&gi| uv_all[gi]).collect()
                    });
                    let has_shared = global_indices.iter().any(|&gi| shared[gi]);
                    let (sub_v, sub_t) = if has_shared || local_t.is_empty() || local_v.len() < 3 {
                        (local_v.clone(), local_t)
                    } else {
                        let (cap_v, cap_t) =
                            cg::required_output_capacity(local_v.len(), local_t.len(), iterations);
                        let cap_v = cap_v.min(200_000);
                        let cap_t = cap_t.min(400_000);
                        self.mesh_budget(cap_v, cap_t)?;
                        let mut out_v = vec![Point3::default(); cap_v];
                        let mut out_t = vec![[0u32; 3]; cap_t];
                        match cg::isotropic_remesh(
                            &local_v,
                            &local_t,
                            RemeshOptions {
                                target_edge_length,
                                iterations,
                            },
                            &mut out_v,
                            &mut out_t,
                        ) {
                            Ok(report) if report.triangle_count > 0 && report.vertex_count >= 3 => {
                                out_v.truncate(report.vertex_count);
                                out_t.truncate(report.triangle_count);
                                (out_v, out_t)
                            }
                            _ => (local_v.clone(), local_t),
                        }
                    };
                    if let (Some(dst_uv), Some(ref_uv)) = (combined_uv.as_mut(), local_uvs.as_deref()) {
                        transfer_submesh_nearest_uvs(&sub_v, &local_v, ref_uv, dst_uv);
                    }
                    let first_index = (combined_t.len() * 3) as u32;
                    let v_offset = combined_v.len() as u32;
                    combined_v.extend_from_slice(&sub_v);
                    for tri in &sub_t {
                        combined_t.push([tri[0] + v_offset, tri[1] + v_offset, tri[2] + v_offset]);
                    }
                    new_ranges.push(qualia_core_db::container_10d::SubmeshRange {
                        first_index,
                        index_count: (sub_t.len() * 3) as u32,
                        material_id: range.material_id,
                        semantic_id: range.semantic_id,
                    });
                }
                return self.store_mesh_with_submeshes(
                    combined_v,
                    combined_t,
                    &source,
                    new_ranges,
                    combined_uv,
                );
            }
        }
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
        if let Some(source) = self.simplify_mesh_imported(a)? {
            if let Some(valid_ranges) = extract_valid_submesh_ranges(&source, nt) {
                let shared = mark_shared_submesh_vertices(nv, &triangles, &valid_ranges);
                let src_uvs = source
                    .texture_coordinates_0
                    .as_deref()
                    .filter(|u| u.len() == nv);
                let mut combined_v = Vec::new();
                let mut combined_t = Vec::new();
                let mut combined_uv: Option<Vec<[f32; 2]>> = src_uvs.map(|_| Vec::new());
                let mut new_ranges = Vec::with_capacity(valid_ranges.len());
                for range in &valid_ranges {
                    let start_tri = (range.first_index as usize) / 3;
                    let end_tri = start_tri + (range.index_count as usize) / 3;
                    let (local_v, local_t, global_indices) =
                        extract_local_submesh(&vertices, &triangles[start_tri..end_tri]);
                    let local_uvs: Option<Vec<[f32; 2]>> = src_uvs.map(|uv_all| {
                        global_indices.iter().map(|&gi| uv_all[gi]).collect()
                    });
                    let has_shared = global_indices.iter().any(|&gi| shared[gi]);
                    let (sub_v, sub_t) = if has_shared || local_t.is_empty() || local_v.len() < 3 {
                        (local_v.clone(), local_t)
                    } else {
                        let field = anisotropy_field_from_args(a, &local_v, &local_t)?;
                        let (cap_v, cap_t) = cg::required_anisotropic_output_capacity(
                            local_v.len(),
                            local_t.len(),
                            iterations,
                        );
                        let cap_v = cap_v.min(200_000);
                        let cap_t = cap_t.min(400_000);
                        self.mesh_budget(cap_v, cap_t)?;
                        let mut out_v = vec![Point3::default(); cap_v];
                        let mut out_t = vec![[0u32; 3]; cap_t];
                        match cg::anisotropic_remesh(
                            &local_v,
                            &local_t,
                            &field,
                            &[],
                            &[],
                            AnisotropicRemeshOptions {
                                iterations,
                                ..AnisotropicRemeshOptions::default()
                            },
                            &mut out_v,
                            &mut out_t,
                        ) {
                            Ok(report) if report.triangle_count > 0 && report.vertex_count >= 3 => {
                                out_v.truncate(report.vertex_count);
                                out_t.truncate(report.triangle_count);
                                (out_v, out_t)
                            }
                            _ => (local_v.clone(), local_t),
                        }
                    };
                    if let (Some(dst_uv), Some(ref_uv)) = (combined_uv.as_mut(), local_uvs.as_deref()) {
                        transfer_submesh_nearest_uvs(&sub_v, &local_v, ref_uv, dst_uv);
                    }
                    let first_index = (combined_t.len() * 3) as u32;
                    let v_offset = combined_v.len() as u32;
                    combined_v.extend_from_slice(&sub_v);
                    for tri in &sub_t {
                        combined_t.push([tri[0] + v_offset, tri[1] + v_offset, tri[2] + v_offset]);
                    }
                    new_ranges.push(qualia_core_db::container_10d::SubmeshRange {
                        first_index,
                        index_count: (sub_t.len() * 3) as u32,
                        material_id: range.material_id,
                        semantic_id: range.semantic_id,
                    });
                }
                return self.store_mesh_with_submeshes(
                    combined_v,
                    combined_t,
                    &source,
                    new_ranges,
                    combined_uv,
                );
            }
        }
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
        if let Some(source) = self.simplify_mesh_imported(a)? {
            if extract_valid_submesh_ranges(&source, nt).is_some() {
                return self.simplify_multipart_decimate_like(
                    &vertices,
                    &triangles,
                    &source,
                    request.target_triangles,
                    request.max_error,
                    Some(&domain_tags),
                    Some(&locked),
                );
            }
        }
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

fn extract_valid_submesh_ranges(
    source: &qualia_core_db::render::assets::ImportedMesh,
    total_triangles: usize,
) -> Option<Vec<qualia_core_db::container_10d::SubmeshRange>> {
    if source.submeshes.is_empty() || source.materials.is_empty() || total_triangles == 0 {
        return None;
    }
    let total_indices = (total_triangles as u64).checked_mul(3)?;
    let mut ranges = source.submeshes.clone();
    ranges.sort_by_key(|r| r.first_index);
    let mut cursor = 0u64;
    for r in &ranges {
        let first = u64::from(r.first_index);
        let count = u64::from(r.index_count);
        if count == 0 || first % 3 != 0 || count % 3 != 0 || first != cursor {
            return None;
        }
        cursor = first.checked_add(count)?;
        if cursor > total_indices {
            return None;
        }
    }
    if cursor != total_indices {
        return None;
    }
    Some(ranges)
}

fn distribute_submesh_targets(part_counts: &[usize], target_triangles: usize) -> Vec<usize> {
    let total: usize = part_counts.iter().sum();
    if target_triangles >= total {
        return part_counts.to_vec();
    }
    let mins: Vec<usize> = part_counts.iter().map(|&c| c.min(4)).collect();
    let min_sum: usize = mins.iter().sum();
    if target_triangles <= min_sum {
        return mins;
    }
    let extra_budget = target_triangles - min_sum;
    let reducible: Vec<usize> = part_counts
        .iter()
        .zip(&mins)
        .map(|(&c, &m)| c.saturating_sub(m))
        .collect();
    let reducible_sum: usize = reducible.iter().sum();
    if reducible_sum == 0 {
        return part_counts.to_vec();
    }
    let mut targets = mins;
    let mut assigned = 0usize;
    let mut remainders: Vec<(usize, u128)> = Vec::with_capacity(part_counts.len());
    for (i, &r) in reducible.iter().enumerate() {
        let num = (r as u128) * (extra_budget as u128);
        let add = (num / (reducible_sum as u128)) as usize;
        let rem = num % (reducible_sum as u128);
        let clamped = add.min(r);
        targets[i] += clamped;
        assigned += clamped;
        if targets[i] < part_counts[i] {
            remainders.push((i, rem));
        }
    }
    remainders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut leftover = extra_budget.saturating_sub(assigned);
    for (i, _) in remainders {
        if leftover == 0 {
            break;
        }
        if targets[i] < part_counts[i] {
            targets[i] += 1;
            leftover -= 1;
        }
    }
    targets
}

fn mark_shared_submesh_vertices(
    vertex_count: usize,
    triangles: &[[u32; 3]],
    ranges: &[qualia_core_db::container_10d::SubmeshRange],
) -> Vec<bool> {
    let mut owner: Vec<Option<usize>> = vec![None; vertex_count];
    let mut shared = vec![false; vertex_count];
    for (sub_idx, range) in ranges.iter().enumerate() {
        let start_tri = (range.first_index as usize) / 3;
        let end_tri = start_tri + (range.index_count as usize) / 3;
        for tri in &triangles[start_tri..end_tri] {
            for &vi in tri {
                let idx = vi as usize;
                if idx < vertex_count {
                    match owner[idx] {
                        None => owner[idx] = Some(sub_idx),
                        Some(prev) if prev != sub_idx => shared[idx] = true,
                        _ => {}
                    }
                }
            }
        }
    }
    shared
}

fn extract_local_submesh(
    vertices: &[Point3],
    sub_tris: &[[u32; 3]],
) -> (Vec<Point3>, Vec<[u32; 3]>, Vec<usize>) {
    let mut remap: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    let mut local_v: Vec<Point3> = Vec::new();
    let mut global_indices: Vec<usize> = Vec::new();
    let mut local_t: Vec<[u32; 3]> = Vec::with_capacity(sub_tris.len());
    for tri in sub_tris {
        let mut lt = [0u32; 3];
        for (c, &gv) in tri.iter().enumerate() {
            let lv = *remap.entry(gv).or_insert_with(|| {
                let next = local_v.len() as u32;
                let gi = gv as usize;
                local_v.push(vertices[gi]);
                global_indices.push(gi);
                next
            });
            lt[c] = lv;
        }
        local_t.push(lt);
    }
    (local_v, local_t, global_indices)
}

fn transfer_submesh_nearest_uvs(
    target_v: &[Point3],
    ref_v: &[Point3],
    ref_uv: &[[f32; 2]],
    dst_uv: &mut Vec<[f32; 2]>,
) {
    dst_uv.reserve(target_v.len());
    for p in target_v {
        let mut best_d2 = f64::INFINITY;
        let mut best_uv = [0.0f32, 0.0];
        for (rv, &ruv) in ref_v.iter().zip(ref_uv.iter()) {
            let dx = p.x - rv.x;
            let dy = p.y - rv.y;
            let dz = p.z - rv.z;
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 < best_d2 {
                best_d2 = d2;
                best_uv = ruv;
                if d2 <= 1e-18 {
                    break;
                }
            }
        }
        dst_uv.push(best_uv);
    }
}

fn compute_simplified_mesh_tangents(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
) -> Vec<[f32; 4]> {
    let mut normals = vec![[0.0f32; 3]; positions.len()];
    for tri in triangles {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let (p0, p1, p2) = (positions[i0], positions[i1], positions[i2]);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let cx = e1[1] * e2[2] - e1[2] * e2[1];
        let cy = e1[2] * e2[0] - e1[0] * e2[2];
        let cz = e1[0] * e2[1] - e1[1] * e2[0];
        for &idx in &[i0, i1, i2] {
            normals[idx][0] += cx;
            normals[idx][1] += cy;
            normals[idx][2] += cz;
        }
    }
    normals
        .into_iter()
        .map(|n| {
            let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let unit_n = if nl > 1e-8 {
                [n[0] / nl, n[1] / nl, n[2] / nl]
            } else {
                [0.0, 1.0, 0.0]
            };
            let axis = if unit_n[0].abs() < 0.85 {
                [1.0f32, 0.0, 0.0]
            } else {
                [0.0f32, 0.0, 1.0]
            };
            let dot = unit_n[0] * axis[0] + unit_n[1] * axis[1] + unit_n[2] * axis[2];
            let tx = axis[0] - dot * unit_n[0];
            let ty = axis[1] - dot * unit_n[1];
            let tz = axis[2] - dot * unit_n[2];
            let tl = (tx * tx + ty * ty + tz * tz).sqrt();
            if tl > 1e-8 {
                [tx / tl, ty / tl, tz / tl, 1.0]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            }
        })
        .collect()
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
