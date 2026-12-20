//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! `MSHL` v2 watertight Meshlet Cluster DAG + `cohort_id` (`qhmc:StructuralCohortSelector`)
//! compilation & `.10d` sealing support for `compile_10d_pbr` (`WP-SOTA-14`).

use crate::{Args, boolean, integer, list};
use qualia_core_db::container_10d::{attach_meshlet_dag_v2_section, build_watertight_mshl_v2_dag};
use qualia_core_db::render::assets::Mesh;

/// Builds and attaches a watertight 64–128 tri `MSHL` v2 `SectionType::ClusterDag` into a sealed
/// `.10d` container when `"meshlet_dag": true` or `"cohort_ids"` is supplied.
pub(super) fn maybe_attach_mshl_v2_dag(
    a: &Args,
    mesh: &Mesh,
    sealed_10d: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let has_cohort_ids = a.contains_key("cohort_ids");
    let enabled = boolean(a, "meshlet_dag", has_cohort_ids)?;
    if !enabled {
        return Ok(sealed_10d);
    }

    let tri_count = mesh.triangles.len();
    let triangle_cohorts: Vec<u32> = if let Some(val) = a.get("cohort_ids") {
        let items = list(val)?;
        if items.len() != tri_count {
            return Err(format!(
                "cohort_ids length ({}) must equal mesh triangle count ({tri_count})",
                items.len()
            ));
        }
        let mut parsed = Vec::with_capacity(tri_count);
        for (idx, item) in items.iter().enumerate() {
            let cid = integer(item, "cohort_ids")?;
            let cid_u32 =
                u32::try_from(cid).map_err(|_| format!("cohort_ids[{idx}] exceeds u32 range"))?;
            parsed.push(cid_u32);
        }
        parsed
    } else {
        vec![0u32; tri_count]
    };

    let inferred_cohorts = triangle_cohorts
        .iter()
        .copied()
        .max()
        .map_or(1, |m| m.saturating_add(1));
    let cohort_count = if let Some(val) = a.get("cohort_count") {
        let c = integer(val, "cohort_count")?;
        u32::try_from(c).map_err(|_| "cohort_count exceeds u32 range".to_string())?
    } else {
        inferred_cohorts
    };

    let dag = build_watertight_mshl_v2_dag(
        &mesh.positions,
        &mesh.triangles,
        &triangle_cohorts,
        cohort_count,
    )
    .map_err(|e| format!("MSHL v2 DAG build failed: {e:?}"))?;

    attach_meshlet_dag_v2_section(&sealed_10d, &dag)
        .map_err(|e| format!("MSHL v2 section attach failed: {e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::container_10d::{
        MSHL_V2_MAX_MESHLET_TRIS, MSHL_V2_MAX_MESHLET_VERTS, MSHL_VERSION_V2, MaterialRecord,
        OpacityMode, SubmeshRange, attach_material_section, read_material_section_into,
        read_meshlet_dag_v2_section,
    };
    use qualia_core_db::render::compile_10d::{
        compile_mesh_to_10d, decode_10d_mesh, upgrade_legacy_10d_to_holographic_v2,
    };
    use std::collections::BTreeMap;
    use vibe::Value;

    fn sample_grid_mesh(nx: usize, nz: usize) -> Mesh {
        let mut positions = Vec::with_capacity((nx + 1) * (nz + 1));
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for iz in 0..=nz {
            for ix in 0..=nx {
                let x = (ix as f32 / nx as f32 - 0.5) * 8.0;
                let z = -(iz as f32 / nz as f32) * 16.0;
                let y = 0.25 * (x * 0.5).sin() * (z * 0.25).cos();
                let p = [x, y, z];
                for k in 0..3 {
                    min[k] = min[k].min(p[k]);
                    max[k] = max[k].max(p[k]);
                }
                positions.push(p);
            }
        }
        let mut triangles = Vec::with_capacity(nx * nz * 2);
        let stride = (nx + 1) as u32;
        for iz in 0..nz as u32 {
            for ix in 0..nx as u32 {
                let a = iz * stride + ix;
                let b = a + 1;
                let c = (iz + 1) * stride + ix;
                let d = c + 1;
                triangles.push([a, b, c]);
                triangles.push([b, d, c]);
            }
        }
        Mesh {
            positions,
            triangles,
            min,
            max,
        }
    }

    #[test]
    fn compile_10d_pbr_attaches_mshl_v2_with_cohorts_mat5_and_holo_losslessly() {
        let mesh = sample_grid_mesh(16, 16);
        let base_10d = compile_mesh_to_10d(&mesh).expect("compile base 10d");
        let mut mat = MaterialRecord::legacy_default();
        mat.id = 1;
        mat.opacity_mode = OpacityMode::Opaque;
        mat.clearcoat_weight = 0.65;
        mat.clearcoat_roughness = 0.12;
        let idx_count = (mesh.triangles.len() * 3) as u32;
        let range = SubmeshRange {
            first_index: 0,
            index_count: idx_count,
            material_id: 1,
            semantic_id: 42,
        };
        let with_mat5 =
            attach_material_section(&base_10d, &[mat], &[range], idx_count).expect("attach MAT5");
        let with_holo = upgrade_legacy_10d_to_holographic_v2(
            &with_mat5,
            "urn:qualia:asset:test:mshl_v2",
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, -8.0, 0.0, 1.0, 1.0, 0.5],
        )
        .expect("seal HOLO v2");

        let half = mesh.triangles.len() / 2;
        let cohort_vals: Vec<Value> = (0..mesh.triangles.len())
            .map(|i| Value::U64(if i < half { 0 } else { 1 }))
            .collect();
        let mut args = BTreeMap::new();
        args.insert("meshlet_dag".into(), Value::Bool(true));
        args.insert("cohort_ids".into(), Value::List(cohort_vals));
        args.insert("cohort_count".into(), Value::U64(2));

        let sealed = maybe_attach_mshl_v2_dag(&args, &mesh, with_holo)
            .expect("attach MSHL v2 to MAT5+HOLO .10d");

        // Verify MSHL v2 decode, cohort bindings, meshlet caps, and lossless LOD0.
        let dag = read_meshlet_dag_v2_section(&sealed).expect("read MSHL v2");
        assert_eq!(dag.version, MSHL_VERSION_V2);
        assert_eq!(dag.cohort_count, 2);
        assert!(dag.clusters.iter().any(|c| c.cohort_id == 0));
        assert!(dag.clusters.iter().any(|c| c.cohort_id == 1));
        for c in &dag.clusters {
            assert!(usize::from(c.triangle_count) <= MSHL_V2_MAX_MESHLET_TRIS);
            assert!(usize::from(c.vertex_count) <= MSHL_V2_MAX_MESHLET_VERTS);
        }
        let mut expected_tris = mesh.triangles.clone();
        let mut lod0_tris = dag.reconstruct_lod0_triangles();
        expected_tris.sort_unstable();
        lod0_tris.sort_unstable();
        assert_eq!(lod0_tris, expected_tris);

        // Verify MAT5 and Master mesh survived resealing intact.
        let decoded_mesh = decode_10d_mesh(&sealed).expect("decode Master mesh");
        assert_eq!(decoded_mesh.triangles.len(), mesh.triangles.len());
        let mut mats_out = vec![MaterialRecord::legacy_default(); 1];
        let mut ranges_out = vec![range; 1];
        let (m_cnt, _) =
            read_material_section_into(&sealed, idx_count, &mut mats_out, &mut ranges_out)
                .expect("read MAT5 after MSHL v2 attach");
        assert_eq!(m_cnt, 1);
        assert!((mats_out[0].clearcoat_weight - 0.65).abs() < 1e-6);
    }

    #[test]
    fn compile_10d_pbr_meshlet_rejects_out_of_range_cohort_id_fail_closed() {
        let mesh = sample_grid_mesh(4, 4);
        let base_10d = compile_mesh_to_10d(&mesh).expect("compile base 10d");
        let cohort_vals = vec![Value::U64(3); mesh.triangles.len()];
        let mut args = BTreeMap::new();
        args.insert("meshlet_dag".into(), Value::Bool(true));
        args.insert("cohort_ids".into(), Value::List(cohort_vals));
        args.insert("cohort_count".into(), Value::U64(2));
        let err = maybe_attach_mshl_v2_dag(&args, &mesh, base_10d)
            .expect_err("out-of-range cohort_id must fail closed");
        assert!(err.contains("CohortOutOfRange"), "unexpected error: {err}");
    }
}
