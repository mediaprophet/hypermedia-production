// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0
//! Clean-room adapters for exact `f64` half-space convex architectural compilation
//! (`compile_halfspace_convex_10d`) and 3D flood-fill topological enclosure leak-witness
//! verification (`verify_cavity_enclosure_witness`).

use std::collections::BTreeMap;

use manifold_bim_csg::{
    arch_brushes, box_brush, brushes_to_map_text, brushes_to_usda_text, corridor_brushes,
    parse_map_text, room_shell_brushes, stairwell_brushes, wedge_ramp_brush, ArchBrush,
    ArchBrushKind, DoorwaySpec, HalfSpacePlane, UsdaMeshPart, WallSide,
};
use qualia_core_db::{
    container_10d::attach_texture_coordinate_section,
    render::{
        assets::Mesh,
        compile_10d::{compile_mesh_to_10d, compile_mesh_to_10d_with_frames, upgrade_legacy_10d_to_holographic_v2},
    },
    specialized_libs::computational_geometry::halfspace_convex_3d::{
        compile_halfspace_convex_3d, mirror_halfspaces_across_plane, verify_enclosure_flood_fill,
        ConvexPolyhedron3D, EnclosureBudget, HalfSpace3, HalfSpaceBudget, SolidHalfSpaceVolume,
    },
};
use vibe::Value;

use crate::{
    boolean, count, fields, list, number, record, required, text, vector, Args, Artifact,
    AssetHost, TypedArtifact,
};

const MAX_TWO_TIER_LEAVES: usize = 120;

impl AssetHost<'_> {
    /// Compiles half-space convex planes, brush lists, `.map` text, or architectural presets
    /// into verified watertight `f64` polyhedra and a two-tier `.10d` assembly
    /// (`HOLO` `0x0306` + `AREF`/`IOVR`/`INST`), with optional `.map` and `.usda` interchange.
    pub(crate) fn compile_halfspace_convex_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "planes",
                "brushes",
                "preset",
                "map_text",
                "mirror_plane",
                "mirror_append",
                "uv_scale",
                "entity_iri",
                "class_iri",
                "emit_map",
                "emit_usda",
                "world_bound_m",
                "reject_unbounded",
                "origin",
                "size",
                "wall_thickness_m",
                "openings",
                "start",
                "end",
                "width_m",
                "height_m",
                "direction_deg",
                "tread_depth_m",
                "risers",
                "riser_height_m",
                "landing_len_m",
                "rise_direction",
                "center",
                "arch_radius_m",
                "ring_thickness_m",
                "depth_z_m",
                "pier_height_m",
                "segments",
                "cap_ends",
                "min",
                "max",
                "material",
            ],
        )?;

        let uv_scale = number(args, "uv_scale", 1.0)?;
        let emit_map = boolean(args, "emit_map", false)?;
        let emit_usda = boolean(args, "emit_usda", false)?;
        let world_bound_m = number(args, "world_bound_m", 1000.0)?;
        let reject_unbounded = boolean(args, "reject_unbounded", false)?;

        let mut brushes = parse_brushes_input(args)?;
        if let Some(mirror_val) = args.get("mirror_plane") {
            let mirror = parse_halfspace_value(mirror_val)?;
            let append = boolean(args, "mirror_append", true)?;
            let mut mirrored = Vec::with_capacity(brushes.len());
            for (idx, b) in brushes.iter().enumerate() {
                let raw: Vec<HalfSpace3> = b
                    .planes
                    .iter()
                    .map(|p| HalfSpace3::new(p.normal, p.offset))
                    .collect();
                let m_planes = mirror_halfspaces_across_plane(&raw, mirror)
                    .map_err(|e| format!("Half-space mirror error: {e}"))?;
                let planes = m_planes
                    .into_iter()
                    .enumerate()
                    .map(|(pi, hp)| {
                        HalfSpacePlane::new(
                            hp.normal,
                            hp.offset,
                            b.planes
                                .get(pi)
                                .map(|orig| orig.material.as_str())
                                .unwrap_or(b.material.as_str()),
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                mirrored.push(ArchBrush {
                    id: format!("{}_mirror_{idx}", b.id),
                    kind: b.kind,
                    material: b.material.clone(),
                    planes,
                    flags: b.flags,
                });
            }
            if append {
                brushes.extend(mirrored);
            } else {
                brushes = mirrored;
            }
        }

        if brushes.is_empty() || brushes.len() > MAX_TWO_TIER_LEAVES {
            return Err(format!(
                "Half-space assembly requires 1..={MAX_TWO_TIER_LEAVES} brushes"
            ));
        }

        self.charge(brushes.len() * 512, brushes.len() * 16_384)?;

        let budget = HalfSpaceBudget {
            world_bound_m,
            reject_unbounded,
            ..HalfSpaceBudget::default()
        };

        let mut compiled: Vec<(ArchBrush, ConvexPolyhedron3D)> = Vec::with_capacity(brushes.len());
        let mut combined_positions: Vec<[f32; 3]> = Vec::new();
        let mut combined_triangles: Vec<[u32; 3]> = Vec::new();
        let mut bmin = [f64::INFINITY; 3];
        let mut bmax = [f64::NEG_INFINITY; 3];
        let mut total_volume = 0.0f64;
        let mut total_area = 0.0f64;
        let mut all_watertight = true;
        let mut total_uv_count = 0u64;

        for brush in brushes {
            let planes: Vec<HalfSpace3> = brush
                .planes
                .iter()
                .map(|p| HalfSpace3::new(p.normal, p.offset))
                .collect();
            let poly = compile_halfspace_convex_3d(&planes, budget)
                .map_err(|e| format!("Brush {} compilation failed: {e}", brush.id))?;
            let base = combined_positions.len() as u32;
            for &p in &poly.vertices {
                combined_positions.push([p[0] as f32, p[1] as f32, p[2] as f32]);
            }
            for &[a, b, c] in &poly.triangles {
                combined_triangles.push([base + a, base + b, base + c]);
            }
            for k in 0..3 {
                bmin[k] = bmin[k].min(poly.bounds_min[k]);
                bmax[k] = bmax[k].max(poly.bounds_max[k]);
            }
            total_volume += poly.volume_m3;
            total_area += poly.surface_area_m2;
            all_watertight &= poly.watertight;
            compiled.push((brush, poly));
        }

        let base_iri = match args.get("entity_iri") {
            Some(v) => text(v)?.to_owned(),
            None => format!("urn:qualia:halfspace:assembly:{}", compiled.len()),
        };
        let class_iri = match args.get("class_iri") {
            Some(v) => text(v)?.to_owned(),
            None => "https://qualiadb.org/ontology/hmc#ArchitecturalSolid".to_owned(),
        };

        let mut archetype_reports = Vec::with_capacity(compiled.len());
        let mut arch_entries = Vec::with_capacity(compiled.len());
        let mut instance_entries = Vec::with_capacity(compiled.len());
        let mut usda_storage: Vec<(String, String, Vec<[f64; 3]>, Vec<u32>, Vec<u32>, Vec<[f64; 3]>, Vec<[f64; 2]>)> =
            Vec::new();

        for (idx, (brush, poly)) in compiled.iter().enumerate() {
            let split = poly.to_split_render_mesh(uv_scale);
            let render_vertex_count = split.positions.len();
            total_uv_count += split.uvs.len() as u64;
            let positions_f32: Vec<[f32; 3]> = split
                .positions
                .iter()
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                .collect();
            let normals_f32: Vec<[f32; 3]> = split
                .normals
                .iter()
                .map(|n| [n[0] as f32, n[1] as f32, n[2] as f32])
                .collect();
            let uvs_f32: Vec<[f32; 2]> = split
                .uvs
                .iter()
                .map(|uv| [uv[0] as f32, uv[1] as f32])
                .collect();
            let mesh = Mesh {
                positions: positions_f32,
                triangles: split.triangles.clone(),
                min: [
                    poly.bounds_min[0] as f32,
                    poly.bounds_min[1] as f32,
                    poly.bounds_min[2] as f32,
                ],
                max: [
                    poly.bounds_max[0] as f32,
                    poly.bounds_max[1] as f32,
                    poly.bounds_max[2] as f32,
                ],
            };
            let raw_10d = compile_mesh_to_10d_with_frames(&mesh, Some(&normals_f32), None)
                .map_err(|e| format!("Brush {} .10d frame encode: {e}", brush.id))?;
            let with_uv = attach_texture_coordinate_section(&raw_10d, &uvs_f32)
                .map_err(|e| format!("Brush {} UV01 encode: {e:?}", brush.id))?;
            let arch_iri = format!("{base_iri}/archetype/{idx}");
            let coords_10d = [
                0.0,
                0.0,
                0.0,
                poly.centroid[0] as f32,
                poly.centroid[1] as f32,
                poly.centroid[2] as f32,
                0.0,
                1.0,
                1.0,
                0.5,
            ];
            let sealed_10d = upgrade_legacy_10d_to_holographic_v2(&with_uv, &arch_iri, 1, coords_10d)
                .map_err(|e| format!("Brush {} HOLO v2 seal: {e}", brush.id))?;
            let resource = self.encode("10d", sealed_10d)?;
            let leaf_key = format!("brush_{idx}_{}.10d", sanitize_key(&brush.id));

            arch_entries.push(Value::Record(BTreeMap::from([
                ("leaf_key".into(), Value::String(leaf_key.clone())),
                ("resource".into(), resource.clone()),
                ("taxon_or_class_iri".into(), Value::String(class_iri.clone())),
            ])));
            instance_entries.push(Value::Record(BTreeMap::from([
                ("leaf_key".into(), Value::String(leaf_key)),
                (
                    "entity_iri".into(),
                    Value::String(format!("{base_iri}/instance/{idx}")),
                ),
                (
                    "local_pga_motor".into(),
                    Value::List(vec![
                        Value::F64(1.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                        Value::F64(0.0),
                    ]),
                ),
                ("age_days".into(), Value::F64(0.0)),
                ("uniform_scale".into(), Value::F64(1.0)),
                ("ssm_coefficients".into(), Value::List(Vec::new())),
            ])));

            archetype_reports.push(Value::Record(BTreeMap::from([
                ("id".into(), Value::String(brush.id.clone())),
                ("kind".into(), Value::String(format!("{:?}", brush.kind))),
                ("resource".into(), resource),
                ("volume_m3".into(), Value::F64(poly.volume_m3)),
                ("surface_area_m2".into(), Value::F64(poly.surface_area_m2)),
                (
                    "euler_characteristic".into(),
                    Value::I64(i64::from(poly.euler_characteristic)),
                ),
                (
                    "boundary_half_edges".into(),
                    Value::U64(u64::from(poly.boundary_half_edges)),
                ),
                ("watertight".into(), Value::Bool(poly.watertight)),
                ("vertex_count".into(), Value::U64(poly.vertices.len() as u64)),
                (
                    "render_vertex_count".into(),
                    Value::U64(render_vertex_count as u64),
                ),
                (
                    "triangle_count".into(),
                    Value::U64(poly.triangles.len() as u64),
                ),
            ])));

            if emit_usda {
                let mut counts = Vec::with_capacity(poly.polygons.len());
                let mut indices = Vec::new();
                let mut f_pos = Vec::new();
                let mut f_nrm = Vec::new();
                let mut f_uv = Vec::new();
                let mut cursor = 0u32;
                for (fi, ring) in poly.polygons.iter().enumerate() {
                    if ring.len() < 3 {
                        continue;
                    }
                    counts.push(ring.len() as u32);
                    let n = poly.face_planes[fi].normal;
                    for &vi in ring {
                        let p = poly.vertices[vi as usize];
                        let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
                        let uv = if ax >= ay && ax >= az {
                            [p[2] * uv_scale, p[1] * uv_scale]
                        } else if ay >= ax && ay >= az {
                            [p[0] * uv_scale, p[2] * uv_scale]
                        } else {
                            [p[0] * uv_scale, p[1] * uv_scale]
                        };
                        f_pos.push(p);
                        f_nrm.push(n);
                        f_uv.push(uv);
                        indices.push(cursor);
                        cursor += 1;
                    }
                }
                usda_storage.push((
                    brush.id.clone(),
                    brush.material.clone(),
                    f_pos,
                    counts,
                    indices,
                    f_nrm,
                    f_uv,
                ));
            }
        }

        // Build two-tier Mode-B assembly .10d frame (HOLO 0x0306 + AREF/IOVR/INST).
        let proxy_mesh = box_mesh_from_bounds(bmin, bmax);
        let frame_raw = compile_mesh_to_10d(&proxy_mesh)
            .map_err(|e| format!("Assembly frame .10d encode: {e}"))?;
        let center_10d = [
            0.0,
            0.0,
            0.0,
            (0.5 * (bmin[0] + bmax[0])) as f32,
            (0.5 * (bmin[1] + bmax[1])) as f32,
            (0.5 * (bmin[2] + bmax[2])) as f32,
            0.0,
            1.0,
            1.0,
            0.5,
        ];
        let frame_v2 = upgrade_legacy_10d_to_holographic_v2(&frame_raw, &base_iri, 1, center_10d)
            .map_err(|e| format!("Assembly frame HOLO v2 seal: {e}"))?;
        let frame_handle = self.encode("10d", frame_v2)?;
        let compose_args = BTreeMap::from([
            ("assembly_frame".into(), frame_handle),
            ("archetypes".into(), Value::List(arch_entries)),
            ("instances".into(), Value::List(instance_entries)),
        ]);
        let composed = self.compose_assembly_10d(&compose_args)?;
        let composed_rec = record(&composed)?;
        let scene_handle = required(composed_rec, "scene")?.clone();
        let assembly_handle = required(composed_rec, "assembly")?.clone();

        let mesh_handle = self.workspace.insert(
            Artifact::Mesh(Mesh {
                positions: combined_positions,
                triangles: combined_triangles,
                min: [bmin[0] as f32, bmin[1] as f32, bmin[2] as f32],
                max: [bmax[0] as f32, bmax[1] as f32, bmax[2] as f32],
            }),
            self.limits,
        )?;

        let mut out = BTreeMap::from([
            ("mesh".into(), mesh_handle),
            ("scene".into(), scene_handle),
            ("assembly".into(), assembly_handle),
            ("archetypes".into(), Value::List(archetype_reports)),
            ("brush_count".into(), Value::U64(compiled.len() as u64)),
            ("total_volume_m3".into(), Value::F64(total_volume)),
            ("total_surface_area_m2".into(), Value::F64(total_area)),
            ("all_watertight".into(), Value::Bool(all_watertight)),
            ("uv_count".into(), Value::U64(total_uv_count)),
            (
                "bounds_min".into(),
                Value::List(bmin.into_iter().map(Value::F64).collect()),
            ),
            (
                "bounds_max".into(),
                Value::List(bmax.into_iter().map(Value::F64).collect()),
            ),
        ]);

        if emit_map {
            let brushes_only: Vec<ArchBrush> =
                compiled.iter().map(|(b, _)| b.clone()).collect();
            let map_bytes = brushes_to_map_text(&brushes_only).into_bytes();
            out.insert("map".into(), self.encode("map", map_bytes)?);
        }
        if emit_usda {
            let parts: Vec<UsdaMeshPart<'_>> = usda_storage
                .iter()
                .map(|(n, m, p, c, i, nrm, uv)| UsdaMeshPart {
                    name: n.as_str(),
                    material: m.as_str(),
                    positions: p.as_slice(),
                    face_vertex_counts: c.as_slice(),
                    face_vertex_indices: i.as_slice(),
                    normals: nrm.as_slice(),
                    uvs: uv.as_slice(),
                })
                .collect();
            let usda_bytes = brushes_to_usda_text("HalfSpaceArchitecture", &parts).into_bytes();
            out.insert("usda".into(), self.encode("usda", usda_bytes)?);
        }

        Ok(Value::Record(out))
    }

    /// Runs bounded 3D flood-fill topological enclosure verification from interior seeds
    /// against a closed triangle shell or solid half-space brushes, returning either
    /// `sealed = true` + enclosed volume OR `sealed = false` + exact shortest 3D polyline
    /// leak witness, continuous breach coordinate, and minimum aperture throat width.
    pub(crate) fn verify_cavity_enclosure_witness(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mesh",
                "source",
                "positions",
                "triangles",
                "brushes",
                "seed",
                "seeds",
                "voxel_size_m",
                "padding_voxels",
                "max_voxels",
                "max_axis",
            ],
        )?;

        let voxel_size_m = number(args, "voxel_size_m", 0.0625)?;
        let padding_voxels = count(args, "padding_voxels", 2, 16)?;
        let max_voxels = count(args, "max_voxels", 1_500_000, 4_000_000)?;
        let max_axis = count(args, "max_axis", 256, 512)?;

        let mut positions: Vec<[f64; 3]> = Vec::new();
        let mut triangles: Vec<[u32; 3]> = Vec::new();
        let mut solid_plane_storage: Vec<(Vec<HalfSpace3>, [f64; 3], [f64; 3])> = Vec::new();

        if let Some(handle) = args.get("mesh").or_else(|| args.get("source")) {
            let mesh = extract_mesh_from_handle(self, handle)?;
            for &p in &mesh.positions {
                positions.push([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]);
            }
            triangles.extend_from_slice(&mesh.triangles);
        } else if let (Some(pv), Some(tv)) = (args.get("positions"), args.get("triangles")) {
            for item in list(pv)? {
                positions.push(vector::<3>(item)?);
            }
            for item in list(tv)? {
                let raw = list(item)?;
                if raw.len() != 3 {
                    return Err("Triangle index tuple requires 3 integers".into());
                }
                triangles.push([
                    crate::integer(&raw[0], "tri")? as u32,
                    crate::integer(&raw[1], "tri")? as u32,
                    crate::integer(&raw[2], "tri")? as u32,
                ]);
            }
        } else if let Some(bv) = args.get("brushes") {
            let hs_budget = HalfSpaceBudget::default();
            for item in list(bv)? {
                let brush = parse_arch_brush(item)?;
                let planes: Vec<HalfSpace3> = brush
                    .planes
                    .iter()
                    .map(|p| HalfSpace3::new(p.normal, p.offset))
                    .collect();
                let poly = compile_halfspace_convex_3d(&planes, hs_budget)
                    .map_err(|e| format!("Enclosure brush compile: {e}"))?;
                let base = positions.len() as u32;
                positions.extend_from_slice(&poly.vertices);
                for &[a, b, c] in &poly.triangles {
                    triangles.push([base + a, base + b, base + c]);
                }
                solid_plane_storage.push((poly.face_planes, poly.bounds_min, poly.bounds_max));
            }
        } else {
            return Err("Supply mesh/source handle, positions+triangles, or brushes".into());
        }

        let mut seeds: Vec<[f64; 3]> = Vec::new();
        if let Some(s) = args.get("seed") {
            seeds.push(vector::<3>(s)?);
        }
        if let Some(ss) = args.get("seeds") {
            for item in list(ss)? {
                seeds.push(vector::<3>(item)?);
            }
        }
        if seeds.is_empty() && !positions.is_empty() {
            let mut min = [f64::INFINITY; 3];
            let mut max = [f64::NEG_INFINITY; 3];
            for &p in &positions {
                for k in 0..3 {
                    min[k] = min[k].min(p[k]);
                    max[k] = max[k].max(p[k]);
                }
            }
            seeds.push([
                0.5 * (min[0] + max[0]),
                0.5 * (min[1] + max[1]),
                0.5 * (min[2] + max[2]),
            ]);
        }

        self.charge(triangles.len().saturating_mul(64) + 1024, max_voxels.min(6_000_000))?;

        let solid_refs: Vec<SolidHalfSpaceVolume<'_>> = solid_plane_storage
            .iter()
            .map(|(p, bmin, bmax)| SolidHalfSpaceVolume {
                planes: p.as_slice(),
                bounds_min: *bmin,
                bounds_max: *bmax,
            })
            .collect();

        let report = verify_enclosure_flood_fill(
            &positions,
            &triangles,
            &solid_refs,
            &seeds,
            EnclosureBudget {
                voxel_size_m,
                padding_voxels,
                max_voxels,
                max_axis,
            },
        )
        .map_err(|e| format!("Enclosure flood-fill verification failed: {e}"))?;

        let witness_list = Value::List(
            report
                .witness_polyline
                .into_iter()
                .map(|p| Value::List(p.into_iter().map(Value::F64).collect()))
                .collect(),
        );
        let mut out = BTreeMap::from([
            ("sealed".into(), Value::Bool(report.sealed)),
            ("witness_polyline".into(), witness_list),
            (
                "enclosed_voxel_count".into(),
                Value::U64(report.enclosed_voxel_count as u64),
            ),
            (
                "enclosed_volume_m3".into(),
                Value::F64(report.enclosed_volume_m3),
            ),
            ("voxel_size_m".into(), Value::F64(report.voxel_size_m)),
            (
                "grid_dims".into(),
                Value::List(
                    report
                        .grid_dims
                        .into_iter()
                        .map(|d| Value::U64(d as u64))
                        .collect(),
                ),
            ),
            (
                "grid_origin_m".into(),
                Value::List(report.grid_origin_m.into_iter().map(Value::F64).collect()),
            ),
            (
                "exterior_reached_boundary".into(),
                Value::Bool(!report.sealed),
            ),
        ]);
        if let Some(bc) = report.breach_coordinate {
            out.insert(
                "breach_coordinate".into(),
                Value::List(bc.into_iter().map(Value::F64).collect()),
            );
        }
        if let Some(throat) = report.min_aperture_throat_width_m {
            out.insert("min_aperture_throat_width_m".into(), Value::F64(throat));
        }
        if let Some(hops) = report.bfs_hops_to_breach {
            out.insert("bfs_hops_to_breach".into(), Value::U64(hops as u64));
        }

        Ok(Value::Record(out))
    }
}

fn extract_mesh_from_handle<'a>(host: &'a AssetHost<'_>, value: &Value) -> Result<&'a Mesh, String> {
    if let Ok(TypedArtifact::AttributedMesh(mesh)) = host.workspace.typed(value) {
        return Ok(&mesh.surface.mesh);
    }
    if let Ok(Artifact::Mesh(mesh)) = host.workspace.get(value) {
        return Ok(mesh);
    }
    Err("Expected Mesh or AttributedMesh handle".into())
}

fn parse_brushes_input(args: &Args) -> Result<Vec<ArchBrush>, String> {
    if let Some(v) = args.get("brushes") {
        let items = list(v)?;
        return items.iter().map(parse_arch_brush).collect();
    }
    if let Some(v) = args.get("planes") {
        let items = list(v)?;
        let mat = match args.get("material") {
            Some(m) => text(m)?.to_owned(),
            None => "default".to_owned(),
        };
        let mut planes = Vec::with_capacity(items.len());
        for item in items {
            let hp = parse_halfspace_value(item)?;
            planes.push(HalfSpacePlane::new(hp.normal, hp.offset, mat.clone())?);
        }
        return Ok(vec![ArchBrush {
            id: "convex_solid_0".into(),
            kind: ArchBrushKind::Generic,
            material: mat,
            planes,
            flags: 0,
        }]);
    }
    if let Some(v) = args.get("map_text") {
        return parse_map_text(text(v)?);
    }
    if let Some(v) = args.get("preset") {
        let mat = match args.get("material") {
            Some(m) => text(m)?,
            None => "masonry",
        };
        return match text(v)? {
            "room" => {
                let origin = args
                    .get("origin")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0, 0.0]);
                let size = args
                    .get("size")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([4.0, 3.0, 4.0]);
                let thick = number(args, "wall_thickness_m", 0.2)?;
                let mut openings = Vec::new();
                if let Some(ops) = args.get("openings") {
                    for item in list(ops)? {
                        let rec = record(item)?;
                        fields(rec, &["wall", "offset_m", "width_m", "height_m", "sill_m"])?;
                        let wall = match text(required(rec, "wall")?)? {
                            "north" => WallSide::North,
                            "south" => WallSide::South,
                            "west" => WallSide::West,
                            "east" => WallSide::East,
                            other => return Err(format!("Unknown wall side: {other}")),
                        };
                        openings.push(DoorwaySpec {
                            wall,
                            offset_m: number(rec, "offset_m", 1.0)?,
                            width_m: number(rec, "width_m", 0.9)?,
                            height_m: number(rec, "height_m", 2.1)?,
                            sill_m: number(rec, "sill_m", 0.0)?,
                        });
                    }
                }
                room_shell_brushes("room", mat, origin, size, thick, &openings)
            }
            "corridor" => {
                let start = args
                    .get("start")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0, 0.0]);
                let end = args
                    .get("end")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([6.0, 0.0, 0.0]);
                let width_m = number(args, "width_m", 1.8)?;
                let height_m = number(args, "height_m", 2.6)?;
                let thick = number(args, "wall_thickness_m", 0.2)?;
                let cap_ends = boolean(args, "cap_ends", false)?;
                corridor_brushes("corridor", mat, start, end, width_m, height_m, thick, cap_ends)
            }
            "stairwell" => {
                let start = args
                    .get("start")
                    .map(vector::<2>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0]);
                let dir_deg = number(args, "direction_deg", 0.0)?;
                let width_m = number(args, "width_m", 1.2)?;
                let tread = number(args, "tread_depth_m", 0.28)?;
                let risers = count(args, "risers", 12, 64)? as u32;
                let riser_h = number(args, "riser_height_m", 0.18)?;
                let landing_len = number(args, "landing_len_m", 1.0)?;
                stairwell_brushes(
                    "stairwell",
                    mat,
                    start,
                    dir_deg,
                    width_m,
                    tread,
                    risers,
                    riser_h,
                    0.0,
                    landing_len,
                )
            }
            "ramp" => {
                let bmin = args
                    .get("min")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0, 0.0]);
                let bmax = args
                    .get("max")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([4.0, 1.0, 2.0]);
                let rise_dir_usize = args
                    .get("rise_direction")
                    .map(|v| crate::integer(v, "rise_direction"))
                    .transpose()?
                    .unwrap_or(0);
                if rise_dir_usize > 3 {
                    return Err("rise_direction outside 0..=3".into());
                }
                let rise_dir = rise_dir_usize as u8;
                Ok(vec![wedge_ramp_brush("ramp", mat, bmin, bmax, rise_dir)?])
            }
            "arch" => {
                let center = args
                    .get("center")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 2.0, 0.0]);
                let radius = number(args, "arch_radius_m", 1.2)?;
                let thick = number(args, "ring_thickness_m", 0.35)?;
                let depth_z = number(args, "depth_z_m", 0.6)?;
                let pier_h = number(args, "pier_height_m", 2.0)?;
                let segments = count(args, "segments", 9, 48)? as u32;
                arch_brushes("arch", mat, center, radius, thick, depth_z, pier_h, segments)
            }
            other => Err(format!("Unknown half-space architectural preset: {other}")),
        };
    }
    if let (Some(vmin), Some(vmax)) = (args.get("min"), args.get("max")) {
        let mat = match args.get("material") {
            Some(m) => text(m)?,
            None => "default",
        };
        return Ok(vec![box_brush(
            "box_0",
            ArchBrushKind::Generic,
            mat,
            vector::<3>(vmin)?,
            vector::<3>(vmax)?,
        )?]);
    }
    Err("Supply planes, brushes, preset, map_text, or min/max bounds".into())
}

fn parse_arch_brush(v: &Value) -> Result<ArchBrush, String> {
    let r = record(v)?;
    let id = match r.get("id") {
        Some(s) => text(s)?.to_owned(),
        None => "brush".to_owned(),
    };
    let material = match r.get("material") {
        Some(m) => text(m)?.to_owned(),
        None => "default".to_owned(),
    };
    let kind = match r.get("kind").map(text).transpose()? {
        Some("room_wall") => ArchBrushKind::RoomWall,
        Some("room_floor") => ArchBrushKind::RoomFloor,
        Some("room_ceiling") => ArchBrushKind::RoomCeiling,
        Some("corridor_wall") => ArchBrushKind::CorridorWall,
        Some("stair_step") => ArchBrushKind::StairStep,
        Some("stair_landing") => ArchBrushKind::StairLanding,
        Some("ramp_slope") => ArchBrushKind::RampSlope,
        Some("arch_voussoir") => ArchBrushKind::ArchVoussoir,
        Some("arch_pier") => ArchBrushKind::ArchPier,
        _ => ArchBrushKind::Generic,
    };
    let plane_vals = list(required(r, "planes")?)?;
    let mut planes = Vec::with_capacity(plane_vals.len());
    for item in plane_vals {
        let hp = parse_halfspace_value(item)?;
        planes.push(HalfSpacePlane::new(hp.normal, hp.offset, material.clone())?);
    }
    Ok(ArchBrush {
        id,
        kind,
        material,
        planes,
        flags: 0,
    })
}

fn parse_halfspace_value(v: &Value) -> Result<HalfSpace3, String> {
    match v {
        Value::Record(r) => {
            fields(r, &["normal", "offset", "material"])?;
            let normal = vector::<3>(required(r, "normal")?)?;
            let offset = crate::num(required(r, "offset")?)?;
            Ok(HalfSpace3::new(normal, offset))
        }
        Value::List(_) => {
            let [nx, ny, nz, d] = vector::<4>(v)?;
            Ok(HalfSpace3::new([nx, ny, nz], d))
        }
        _ => Err("Half-space plane expects {normal, offset} or [nx, ny, nz, d]".into()),
    }
}

fn sanitize_key(s: &str) -> String {
    let clean: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    if clean.is_empty() {
        "solid".to_owned()
    } else {
        clean
    }
}

fn box_mesh_from_bounds(min: [f64; 3], max: [f64; 3]) -> Mesh {
    let lo = [min[0] as f32, min[1] as f32, min[2] as f32];
    let mut hi = [max[0] as f32, max[1] as f32, max[2] as f32];
    for k in 0..3 {
        if !lo[k].is_finite() || !hi[k].is_finite() || hi[k] <= lo[k] {
            hi[k] = lo[k] + 0.01;
        }
    }
    let positions = vec![
        [lo[0], lo[1], lo[2]],
        [hi[0], lo[1], lo[2]],
        [hi[0], hi[1], lo[2]],
        [lo[0], hi[1], lo[2]],
        [lo[0], lo[1], hi[2]],
        [hi[0], lo[1], hi[2]],
        [hi[0], hi[1], hi[2]],
        [lo[0], hi[1], hi[2]],
    ];
    let triangles = vec![
        [1, 2, 6],
        [1, 6, 5],
        [4, 7, 3],
        [4, 3, 0],
        [3, 7, 6],
        [3, 6, 2],
        [0, 1, 5],
        [0, 5, 4],
        [4, 5, 6],
        [4, 6, 7],
        [0, 3, 2],
        [0, 2, 1],
    ];
    Mesh {
        positions,
        triangles,
        min: lo,
        max: hi,
    }
}
