use super::*;
use qualia_core_db::specialized_libs::computational_geometry::Point3;
use std::collections::BTreeMap;
use vibe::Value;

fn opt_str(a: &Args, k: &str, default: &str) -> Result<String, String> {
    match a.get(k) {
        None => Ok(default.to_string()),
        Some(v) => Ok(text(v)?.to_string()),
    }
}

impl AssetHost<'_> {
    /// 123: `hypermedia.manifold.sweep_assembly_profile`
    /// (`profile-authoring`)
    pub(crate) fn sweep_assembly_profile(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "title",
                "profile",
                "width",
                "height",
                "wall",
                "length",
                "caps",
                "parts",
                "axis",
                "interpolation",
                "samples",
            ],
        )?;
        let title_str = opt_str(a, "title", "Hierarchical CAD Assembly")?;
        let width = number(a, "width", 1.2)?;
        let height = number(a, "height", 0.8)?;
        let wall = number(a, "wall", 0.15)?;
        let length = number(a, "length", 2.5)?;
        let caps = boolean(a, "caps", true)?;
        let opt_prof = a
            .get("profile")
            .map(|v| self.profile(v).map(|p| p.to_vec()))
            .transpose()?;

        self.charge(512, 16384)?;

        use profile_authoring::{
            AssemblyLimits, AuthoringPart, GeometryLimits, Profile, Transform, compile_assembly,
            profile_sweep, sphere, torus,
        };
        use qualia_core_db::container_10d::{
            AlignmentTier, Container10dHeader, MaterialRecord, OpacityMode, SectionInput,
            SectionType, ShadingModel, attach_texture_coordinate_section, encode_container,
            encode_mat5_section, encoded_len_mat5, parse_section_table, seal_whole_file_crc32c,
        };
        use qualia_core_db::q_hash;
        use qualia_core_db::render::compile_10d::{
            Compile10dExtras, compile_mesh_to_10d_with_extras_and_frames,
        };

        let parts = if let Some(parts_val) = a.get("parts") {
            let part_list = list(parts_val)?;
            if part_list.is_empty() || part_list.len() > 512 {
                return Err("Assembly parts list requires 1..=512 parts".into());
            }
            let mut authored = Vec::with_capacity(part_list.len());
            let mut canonical_mats: BTreeMap<u64, MaterialRecord> = BTreeMap::new();
            for (idx, pv) in part_list.iter().enumerate() {
                let pr = record(pv)?;
                fields(
                    pr,
                    &[
                        "key",
                        "parent",
                        "semantic_id",
                        "mesh",
                        "shape",
                        "radius",
                        "minor_radius",
                        "width",
                        "height",
                        "depth",
                        "wall",
                        "axis",
                        "caps",
                        "translation",
                        "rotation",
                        "scale",
                        "color",
                        "roughness",
                        "metallic",
                        "shading",
                    ],
                )?;
                let key = opt_str(pr, "key", &format!("part_{idx}"))?;
                let parent = match pr.get("parent") {
                    Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
                    _ => None,
                };
                let semantic_id = match pr.get("semantic_id") {
                    Some(Value::String(s)) => q_hash(s).max(1),
                    Some(v) => (integer(v, "semantic_id")? as u64).max(1),
                    None => q_hash(&key).max((idx as u64) + 1),
                };
                let part_mesh = if let Some(mh) = pr.get("mesh") {
                    let Artifact::Mesh(m) = self.workspace.get(mh)? else {
                        return Err(format!("Assembly part '{key}' expected mesh handle"));
                    };
                    m.clone()
                } else {
                    let shape = opt_str(pr, "shape", "sphere")?;
                    match shape.as_str() {
                        "sphere" => {
                            let r = number(pr, "radius", 0.25)?;
                            sphere(r, 16, 12, GeometryLimits::default())
                                .map_err(|e| format!("sphere '{key}': {e}"))?
                        }
                        "torus" => {
                            let r_maj = number(pr, "radius", 0.4)?;
                            let r_min = number(pr, "minor_radius", 0.1)?;
                            torus(r_maj, r_min, 16, 12, GeometryLimits::default())
                                .map_err(|e| format!("torus '{key}': {e}"))?
                        }
                        "box" => {
                            let bw = number(pr, "width", 1.0)? as f32;
                            let bh = number(pr, "height", 1.0)? as f32;
                            let bd = number(pr, "depth", 1.0)? as f32;
                            qualia_core_db::specialized_libs::computational_geometry::authoring::box_mesh(bw, bh, bd)
                                .map_err(|e| format!("box '{key}': {e}"))?
                        }
                        "sweep" | "channel" => {
                            let pw = number(pr, "width", width)?;
                            let ph = number(pr, "height", height)?;
                            let pwall = number(pr, "wall", wall)?;
                            let pcaps = boolean(pr, "caps", caps)?;
                            let prof = Profile::OpenChannel {
                                width: pw,
                                height: ph,
                                wall: pwall,
                                corner_radius: 0.0,
                                segments: 16,
                            };
                            let ax = if let Some(ax_val) = pr.get("axis") {
                                let pts = list(ax_val)?;
                                pts.iter()
                                    .map(vector::<3>)
                                    .collect::<Result<Vec<[f64; 3]>, _>>()?
                            } else {
                                vec![[0.0, 0.0, 0.0], [0.0, 0.0, length]]
                            };
                            profile_sweep(&prof, &ax, pcaps, GeometryLimits::default())
                                .map_err(|e| format!("sweep '{key}': {e}"))?
                        }
                        other => return Err(format!("Unknown assembly part shape: {other}")),
                    }
                };
                let translation = pr
                    .get("translation")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0, 0.0]);
                let rotation = pr
                    .get("rotation")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([0.0, 0.0, 0.0]);
                let scale = pr
                    .get("scale")
                    .map(vector::<3>)
                    .transpose()?
                    .unwrap_or([1.0, 1.0, 1.0]);
                let base_color = if let Some(cv) = pr.get("color") {
                    let c = vector::<4>(cv)?;
                    [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32]
                } else {
                    [0.78, 0.80, 0.84, 1.0]
                };
                let roughness = number(pr, "roughness", 0.45)? as f32;
                let metallic = number(pr, "metallic", 0.05)? as f32;
                let shading_model = ShadingModel::MetallicRoughness;
                let opacity_mode = OpacityMode::Opaque;
                let mat_key = canonical_material_key(
                    base_color,
                    roughness,
                    metallic,
                    shading_model,
                    opacity_mode,
                );
                let mat = *canonical_mats.entry(mat_key).or_insert_with(|| {
                    let mut m = MaterialRecord::legacy_default();
                    m.id = mat_key;
                    m.shading_model = shading_model;
                    m.opacity_mode = opacity_mode;
                    m.base_color = base_color;
                    m.roughness = roughness;
                    m.metallic = metallic;
                    m
                });

                let normals = match opt_str(pr, "shading", "flat")?.as_str() {
                    "flat" => None,
                    "smooth" => Some(crate::surface_bsdf_uv::compute_smooth_vertex_normals(&part_mesh)),
                    _ => return Err("assembly shading must be flat or smooth".into()),
                };
                authored.push(AuthoringPart {
                    key,
                    parent,
                    semantic_id,
                    mesh: part_mesh,
                    material: mat,
                    trs: Transform {
                        translation,
                        rotation,
                        scale,
                    },
                    normals,
                    uv0: None,
                });
            }
            authored
        } else {
            let channel = if let Some(points) = opt_prof {
                Profile::Polyline { points }
            } else {
                Profile::OpenChannel {
                    width,
                    height,
                    wall,
                    corner_radius: 0.0,
                    segments: 16,
                }
            };
            let mut axis: Vec<[f64; 3]> = if let Some(ax_val) = a.get("axis") {
                list(ax_val)?
                    .iter()
                    .map(vector::<3>)
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                vec![[0.0, 0.0, 0.0], [0.0, 0.0, length]]
            };
            let interpolation = match a.get("interpolation") {
                Some(v) => text(v)?,
                None => "linear",
            };
            if interpolation != "linear" && interpolation != "cubic" {
                return Err("Unknown interpolation: expected 'linear' or 'cubic'".into());
            }
            let samples = count(a, "samples", 4, 16)?;
            if interpolation == "cubic" && axis.len() >= 3 {
                axis = densify_axis_cubic(&axis, samples);
            }
            let swept = profile_sweep(&channel, &axis, caps, GeometryLimits::default())
                .map_err(|e| format!("profile_sweep failed: {e}"))?;
            let sph = sphere(0.25, 16, 12, GeometryLimits::default())
                .map_err(|e| format!("sphere failed: {e}"))?;
            let tor = torus(0.4, 0.1, 16, 12, GeometryLimits::default())
                .map_err(|e| format!("torus failed: {e}"))?;

            vec![
                AuthoringPart {
                    key: "channel_beam".into(),
                    parent: None,
                    semantic_id: 1,
                    mesh: swept,
                    material: MaterialRecord::legacy_default(),
                    trs: Transform::default(),
                    normals: None,
                    uv0: None,
                },
                AuthoringPart {
                    key: "end_sphere".into(),
                    parent: Some("channel_beam".into()),
                    semantic_id: 2,
                    mesh: sph,
                    material: MaterialRecord::legacy_default(),
                    trs: Transform {
                        translation: [0.0, 0.0, length],
                        rotation: [0.0, 0.0, 0.0],
                        scale: [1.0, 1.0, 1.0],
                    },
                    normals: None,
                    uv0: None,
                },
                AuthoringPart {
                    key: "collar_torus".into(),
                    parent: Some("channel_beam".into()),
                    semantic_id: 3,
                    mesh: tor,
                    material: MaterialRecord::legacy_default(),
                    trs: Transform::default(),
                    normals: None,
                    uv0: None,
                },
            ]
        };

        let compiled = compile_assembly(&parts, AssemblyLimits::default())
            .map_err(|e| format!("compile_assembly failed: {e}"))?;

        let vertex_count = compiled.mesh.positions.len();
        let triangle_count = compiled.mesh.triangles.len();
        let part_count = compiled.parts.len();

        let mut vertex_colors = vec![[0.74f32, 0.78, 0.82, 1.0]; vertex_count];
        for range in &compiled.ranges {
            if let Some(mat) = compiled.materials.iter().find(|m| m.id == range.material_id) {
                let start_tri = (range.first_index as usize) / 3;
                let end_tri = ((range.first_index + range.index_count) as usize / 3)
                    .min(compiled.mesh.triangles.len());
                for tri in &compiled.mesh.triangles[start_tri..end_tri] {
                    for &vi in tri {
                        if let Some(slot) = vertex_colors.get_mut(vi as usize) {
                            *slot = mat.base_color;
                        }
                    }
                }
            }
        }

        let flat_indices: Vec<u32> = compiled
            .mesh
            .triangles
            .iter()
            .flat_map(|t| [t[0], t[1], t[2]])
            .collect();
        let turntable_bytes =
            crate::living_world_anatomy::turntable_render::render_turnaround_sheet_png(
                &compiled.mesh.positions,
                &compiled.normals,
                &vertex_colors,
                &flat_indices,
            )?;
        let blueprint_bytes =
            crate::living_world_anatomy::turntable_render::render_anatomical_blueprint_svg(
                &title_str,
                &compiled.mesh.positions,
                &vertex_colors,
                &flat_indices,
                part_count,
            );

        let uv0 = compute_box_planar_uv0(&compiled.mesh, &compiled.normals, 1.0);
        let mut bytes_10d = compile_mesh_to_10d_with_extras_and_frames(
            &compiled.mesh,
            &[],
            None,
            Compile10dExtras::default(),
            Some(&vertex_colors),
            Some(&compiled.normals),
            None,
        )
        .map_err(|e| format!("10D encoding failed: {e:?}"))?;
        bytes_10d = attach_texture_coordinate_section(&bytes_10d, &uv0)
            .map_err(|e| format!("Assembly UV01 sealing failed: {e:?}"))?;
        let mut sorted_mats = compiled.materials.clone();
        sorted_mats.sort_by_key(|m| m.id);
        sorted_mats.dedup_by_key(|m| m.id);
        let slug: String = title_str
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' })
            .collect();
        let entity_uri = format!(
            "qualia://hypermedia/assembly/{}",
            if slug.is_empty() { "assembly" } else { &slug }
        );
        bytes_10d = qualia_core_db::render::compile_10d::upgrade_legacy_10d_to_holographic_v2(
            &bytes_10d,
            &entity_uri,
            1,
            [
                compiled.mesh.centroid()[0],
                compiled.mesh.centroid()[1],
                compiled.mesh.centroid()[2],
                1.0,
                0.0,
                0.55,
                1.0,
                0.5,
                0.98,
                1.0,
            ],
        )
        .map_err(|e| format!("Holographic 10D v2 upgrade failed: {e:?}"))?;
        let total_indices = (triangle_count * 3) as u32;
        let mat5_cap = encoded_len_mat5(sorted_mats.len(), compiled.ranges.len())
            .ok_or("Assembly MAT5 length overflow")?;
        let mut mat5_buf = vec![0u8; mat5_cap];
        let mat5_written = encode_mat5_section(
            &sorted_mats,
            &compiled.ranges,
            total_indices,
            &mut mat5_buf,
        )
        .map_err(|e| format!("Assembly MAT5 encoding failed: {e:?}"))?;
        mat5_buf.truncate(mat5_written);
        let hdr = Container10dHeader::parse(&bytes_10d)
            .map_err(|e| format!("Assembly header parse failed: {e:?}"))?;
        let descs = parse_section_table(&bytes_10d, &hdr)
            .map_err(|e| format!("Assembly section table parse failed: {e:?}"))?;
        let mut inputs: Vec<SectionInput<'_>> = Vec::with_capacity(descs.len() + 1);
        for d in descs {
            let st = d.typ().ok_or("Unknown assembly section type")?;
            if st == SectionType::Materials {
                continue;
            }
            let tier = d.tier().ok_or("Unknown assembly alignment tier")?;
            let s = d.byte_offset as usize;
            let e = s + d.byte_length as usize;
            inputs.push(SectionInput {
                section_type: st,
                alignment_tier: tier,
                stride: d.stride,
                element_count: d.element_count,
                payload: &bytes_10d[s..e],
            });
        }
        inputs.push(SectionInput {
            section_type: SectionType::Materials,
            alignment_tier: AlignmentTier::CacheLine,
            stride: 0,
            element_count: 0,
            payload: &mat5_buf,
        });
        let mut mat5_10d = vec![0u8; bytes_10d.len() + mat5_buf.len() + 4096];
        let mat5_len = encode_container(&hdr, &inputs, &mut mat5_10d)
            .map_err(|e| format!("Assembly MAT5 container encode failed: {e:?}"))?;
        mat5_10d.truncate(mat5_len);
        seal_whole_file_crc32c(&mut mat5_10d);
        bytes_10d = mat5_10d;
        let container_10d = self.encode("10d", bytes_10d)?;
        let turntable_png = self.encode("png", turntable_bytes)?;
        let blueprint_svg = self.encode("svg", blueprint_bytes)?;
        let mesh_handle = self
            .workspace
            .insert(Artifact::Mesh(compiled.mesh.clone()), self.limits)?;
        let mesh_index = integer(required(record(&mesh_handle)?, "handle")?, "handle")?;
        let normal_count = compiled.normals.len();
        self.workspace.imported[mesh_index] = Some(std::sync::Arc::new(
            qualia_core_db::render::assets::ImportedMesh {
                mesh: compiled.mesh,
                normals: Some(compiled.normals),
                tangents: None,
                // Keep handle UV-free so simplify can transport per-part materials prior to unwrap_slim; container_10d seals UV01.
                texture_coordinates_0: None,
                materials: sorted_mats,
                texture_dependencies: Vec::new(),
                submeshes: compiled.ranges,
            },
        ));

        let mut out = BTreeMap::new();
        out.insert("mesh".into(), mesh_handle);
        out.insert("container_10d".into(), container_10d);
        out.insert("turntable_png".into(), turntable_png);
        out.insert("blueprint_svg".into(), blueprint_svg);
        out.insert("part_count".into(), Value::I64(part_count as i64));
        out.insert("vertex_count".into(), Value::I64(vertex_count as i64));
        out.insert("triangle_count".into(), Value::I64(triangle_count as i64));
        out.insert("normal_count".into(), Value::I64(normal_count as i64));
        Ok(Value::Record(out))
    }

    /// 124: `hypermedia.manifold.compile_bim_ifc4`
    /// (`manifold-bim-csg`)
    pub(crate) fn compile_bim_ifc4(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "project_name",
                "wall_length_m",
                "wall_height_m",
                "wall_thickness_m",
                "floor_to_floor_m",
                "window_width_m",
                "window_height_m",
                "stair_width_m",
                "riser_height_m",
                "tread_depth_m",
            ],
        )?;
        let project_name = opt_str(a, "project_name", "Commons Civic Hall")?;
        let wall_length = number(a, "wall_length_m", 8.0)?;
        let wall_height = number(a, "wall_height_m", 3.2)?;
        let wall_thickness = number(a, "wall_thickness_m", 0.25)?;
        let floor_to_floor = number(a, "floor_to_floor_m", 3.2)?;
        let window_width = number(a, "window_width_m", wall_length * 0.5)?.clamp(0.2, wall_length * 0.9);
        let window_height = number(a, "window_height_m", wall_height * 0.45)?.clamp(0.2, wall_height * 0.9);
        let stair_width = number(a, "stair_width_m", 1.2)?.clamp(0.6, 6.0);
        let riser_height = number(a, "riser_height_m", 0.175)?.clamp(0.10, 0.25);
        let tread_depth = number(a, "tread_depth_m", 0.28)?.clamp(0.18, 0.50);

        self.charge(512, 16384)?;

        use manifold_bim_csg::{
            Meter, P3, export_minimal_building, generate_straight_stair, parse_step, subtract,
            volume,
        };

        let cuboid = |lo: P3, hi: P3| -> Vec<[P3; 3]> {
            let v = |x: usize, y: usize, z: usize| {
                [[lo[0], hi[0]][x], [lo[1], hi[1]][y], [lo[2], hi[2]][z]]
            };
            [
                [v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1)],
                [v(0, 0, 0), v(0, 1, 0), v(1, 1, 0), v(1, 0, 0)],
                [v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1)],
                [v(1, 1, 0), v(0, 1, 0), v(0, 1, 1), v(1, 1, 1)],
                [v(0, 1, 0), v(0, 0, 0), v(0, 0, 1), v(0, 1, 1)],
                [v(1, 0, 0), v(1, 1, 0), v(1, 1, 1), v(1, 0, 1)],
            ]
            .iter()
            .flat_map(|[p0, p1, p2, p3]| [[*p0, *p1, *p2], [*p0, *p2, *p3]])
            .collect()
        };

        let wall_solid = cuboid([0.0, 0.0, 0.0], [wall_length, wall_thickness, wall_height]);
        let win_x0 = (wall_length - window_width) * 0.5;
        let win_z0 = ((wall_height - window_height) * 0.45).max(0.1);
        let window_void = cuboid(
            [win_x0, -0.1, win_z0],
            [win_x0 + window_width, wall_thickness + 0.1, (win_z0 + window_height).min(wall_height - 0.05)],
        );
        let mut meter = Meter::default();
        let csg_cut = subtract(&wall_solid, &window_void, &mut meter)
            .map_err(|e| format!("CSG subtract failed: {e}"))?;
        let net_volume_m3 = volume(&csg_cut).abs();

        let total_risers = ((floor_to_floor / riser_height).round().max(2.0)) as u32;
        let stair = generate_straight_stair([0.0, 0.0], 0.0, stair_width, tread_depth, total_risers, riser_height, 0.0);

        let mut vertices = Vec::with_capacity(csg_cut.len() * 3 + (total_risers as usize) * 36);
        let mut triangles = Vec::with_capacity(csg_cut.len() + (total_risers as usize) * 12);
        for tri in &csg_cut {
            let base = vertices.len() as u32;
            for p in tri {
                vertices.push(Point3::new(p[0], p[1], p[2]));
            }
            triangles.push([base, base + 1, base + 2]);
        }
        if let Some(run) = stair.runs.first() {
            let risers = run.risers.max(1);
            for step_idx in 0..risers {
                let x0 = run.start[0] + (step_idx as f64) * tread_depth;
                let x1 = x0 + tread_depth;
                let y0 = wall_thickness + 0.2;
                let y1 = y0 + stair.width;
                let z0 = run.elevation_start + (step_idx as f64) * riser_height;
                let z1 = z0 + riser_height;
                for tri in cuboid([x0, y0, z0], [x1, y1, z1]) {
                    let base = vertices.len() as u32;
                    for p in tri {
                        vertices.push(Point3::new(p[0], p[1], p[2]));
                    }
                    triangles.push([base, base + 1, base + 2]);
                }
            }
        }
        let mesh_handle = self.store_mesh(vertices, triangles)?;

        let ifc_text = export_minimal_building(
            &project_name,
            "Main Civic Building",
            "Ground Floor",
            0.0,
            "North Load-Bearing Wall",
            wall_length,
            wall_height,
            wall_thickness,
        );
        let parsed_step =
            parse_step(ifc_text.as_bytes()).map_err(|e| format!("STEP parse failed: {e}"))?;
        let step_entity_count = parsed_step.entities.len();
        let rt = ifc4_roundtrip_wall(&parsed_step);
        let ifc_handle = self.encode("ifc", ifc_text.into_bytes())?;

        let mut out = BTreeMap::new();
        out.insert("mesh".into(), mesh_handle);
        out.insert("ifc_resource".into(), ifc_handle);
        out.insert("csg_triangle_count".into(), Value::I64(csg_cut.len() as i64));
        out.insert("net_volume_m3".into(), Value::F64(net_volume_m3));
        out.insert("stair_riser_count".into(), Value::I64(stair.runs.first().map(|r| r.risers as i64).unwrap_or(0)));
        out.insert("ifc_step_entity_count".into(), Value::I64(step_entity_count as i64));
        out.insert("ifc_schema".into(), Value::String(parsed_step.schema.clone()));
        out.insert(
            "ifc_has_wall".into(),
            Value::Bool(rt.has_wall),
        );
        if let Some(len) = rt.wall_length_m {
            out.insert("ifc_wall_length_m".into(), Value::F64(len));
        }
        if let Some(thk) = rt.wall_thickness_m {
            out.insert("ifc_wall_thickness_m".into(), Value::F64(thk));
        }
        if let Some(h) = rt.wall_height_m {
            out.insert("ifc_wall_height_m".into(), Value::F64(h));
        }
        Ok(Value::Record(out))
    }

    /// 125: `hypermedia.manifold.erode_geomorphic_heightfield`
    /// (`terrain-erosion-solvers`)
    pub(crate) fn erode_geomorphic_heightfield(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "image",
                "heightfield",
                "grid_size",
                "crater_radius",
                "terrace_spacing",
                "thermal_strength",
                "elevation_scale",
            ],
        )?;
        if a.contains_key("heightfield") && (a.contains_key("image") || a.contains_key("grid_size") || a.contains_key("elevation_scale")) {
            return Err("heightfield cannot be combined with image, grid_size or elevation_scale".into());
        }
        let supplied = a.get("heightfield").map(super::geodesy_ops::parse_heightfield).transpose()?;
        let size = match supplied.as_ref() { Some(v) => v.0, None => count(a, "grid_size", 16, 128)? };
        if size > 128 { return Err("erosion heightfield side exceeds 128".into()); }
        let (spacing, origin) = supplied.as_ref().map(|v| (v.1, v.2)).unwrap_or((10.0 / (size.saturating_sub(1).max(1) as f64), [-5.0, -5.0, 0.0]));
        let crater_radius = number(a, "crater_radius", 4.0)? as f32;
        if !crater_radius.is_finite() || crater_radius < 0.0 || crater_radius > 1000.0 { return Err("crater_radius outside 0..=1000 grid cells".into()); }
        let terrace_spacing = number(a, "terrace_spacing", 0.15)? as f32;
        let thermal_strength = number(a, "thermal_strength", 0.25)?;
        let elevation_scale = number(a, "elevation_scale", 4.0)?.clamp(0.1, 1000.0);

        let mut heights = if let Some((_, _, _, heights)) = supplied {
            heights
        } else if let Some(img_val) = a.get("image") {
            let rgba = self.rgba(img_val)?;
            let mut h = Vec::with_capacity(size * size);
            let w = rgba.width.max(1) as usize;
            let ht = rgba.height.max(1) as usize;
            for y in 0..size {
                for x in 0..size {
                    let sx = (x * w / size).min(w - 1);
                    let sy = (y * ht / size).min(ht - 1);
                    let px = rgba.pixels[sy * w + sx];
                    let luma = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0;
                    h.push(luma);
                }
            }
            h
        } else {
            vec![0.5f32; size * size]
        };

        self.charge(size * size * 8, size * size * 32)?;

        use terrain_erosion_solvers::{
            Crater, HydraulicConfig, TerraceConfig, apply_crater, apply_terraces,
            d8_flow_directions, flow_accumulation, hydraulic_erosion, priority_flood_fill,
            thermal_shape,
        };

        let crater = Crater {
            x: (size as f32) * 0.5,
            y: (size as f32) * 0.5,
            radius: crater_radius,
            depth: 0.3,
        };
        if crater_radius > 0.0 { apply_crater(&mut heights, size, size, &crater, 0.25, 0.1); }
        apply_terraces(
            &mut heights,
            size,
            size,
            &TerraceConfig {
                spacing: terrace_spacing.max(0.02),
                intensity: 0.5,
                ..Default::default()
            },
        );
        let relaxed = thermal_shape(&heights, size, thermal_strength.clamp(0.0, 1.0));
        let mut conditioned = relaxed.clone();
        priority_flood_fill(&mut conditioned, size, size);
        let dirs = d8_flow_directions(&conditioned, size, size);
        let accum = flow_accumulation(&conditioned, &dirs, size, size);
        let max_accum = accum.iter().copied().fold(0.0f32, f32::max);

        let hydro = hydraulic_erosion(
            &mut conditioned,
            size,
            size,
            &HydraulicConfig {
                droplet_count: 128,
                ..Default::default()
            },
        );
        let min_h = hydro.height.iter().copied().fold(f32::INFINITY, f32::min);
        let max_h = hydro.height.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span = (max_h - min_h).max(1e-6);
        let accum_denom = max_accum.max(1.0);

        let mut pixels = Vec::with_capacity(size * size);
        let mut vertices = Vec::with_capacity(size * size);
        for y in 0..size {
            for x in 0..size {
                let idx = y * size + x;
                let h_val = hydro.height[idx];
                let norm_h = ((h_val - min_h) / span).clamp(0.0, 1.0);
                let norm_flow = (accum[idx] / accum_denom).sqrt().clamp(0.0, 1.0);
                let r = ((norm_h * 0.85 + 0.10) * 255.0).round().clamp(0.0, 255.0) as u8;
                let g = ((norm_h * 0.75 + norm_flow * 0.20) * 255.0).round().clamp(0.0, 255.0) as u8;
                let b = ((norm_h * 0.50 + norm_flow * 0.45) * 255.0).round().clamp(0.0, 255.0) as u8;
                pixels.push([r, g, b, 255]);

                let vx = origin[0] + x as f64 * spacing;
                let vy = origin[1] + y as f64 * spacing;
                let vz = origin[2] + (h_val as f64) * if a.contains_key("heightfield") { 1.0 } else { elevation_scale };
                vertices.push(Point3::new(vx, vy, vz));
            }
        }
        let mut triangles = Vec::with_capacity(size.saturating_sub(1) * size.saturating_sub(1) * 2);
        for y in 0..size.saturating_sub(1) {
            for x in 0..size.saturating_sub(1) {
                let i00 = (y * size + x) as u32;
                let i10 = i00 + 1;
                let i01 = ((y + 1) * size + x) as u32;
                let i11 = i01 + 1;
                triangles.push([i00, i10, i11]);
                triangles.push([i00, i11, i01]);
            }
        }
        let image_handle = self.store_rgba(size as u32, size as u32, pixels)?;
        let mesh_handle = self.store_mesh(vertices, triangles)?;

        let mut out = BTreeMap::new();
        out.insert("image".into(), image_handle.clone());
        out.insert("heightfield_image".into(), image_handle);
        let output_heights = if a.contains_key("heightfield") { hydro.height.clone() } else {
            hydro.height.iter().map(|h| *h * elevation_scale as f32).collect()
        };
        out.insert("heightfield".into(), super::geodesy_ops::heightfield_record(size, spacing, origin, &output_heights));
        out.insert("mesh".into(), mesh_handle);
        out.insert("mesh_frame".into(), Value::String("local-east-north-up (x=east,y=north,z=up), metres".into()));
        out.insert("grid_size".into(), Value::I64(size as i64));
        out.insert("cell_count".into(), Value::I64((size * size) as i64));
        out.insert("min_elevation".into(), Value::F64(min_h as f64));
        out.insert("max_elevation".into(), Value::F64(max_h as f64));
        out.insert("max_flow_accumulation".into(), Value::F64(max_accum as f64));
        Ok(Value::Record(out))
    }
}

fn quantize_4096(v: f32) -> i64 {
    if !v.is_finite() {
        0
    } else {
        (v.clamp(-1e6, 1e6) as f64 * 4096.0).round() as i64
    }
}

fn canonical_material_key(
    base_color: [f32; 4],
    roughness: f32,
    metallic: f32,
    shading_model: qualia_core_db::container_10d::ShadingModel,
    opacity_mode: qualia_core_db::container_10d::OpacityMode,
) -> u64 {
    let r = quantize_4096(base_color[0]);
    let g = quantize_4096(base_color[1]);
    let b = quantize_4096(base_color[2]);
    let a = quantize_4096(base_color[3]);
    let ro = quantize_4096(roughness);
    let me = quantize_4096(metallic);
    qualia_core_db::q_hash(&format!(
        "mat5:v1:{r}:{g}:{b}:{a}:{ro}:{me}:{}:{}",
        shading_model as u8, opacity_mode as u8
    ))
    .max(1)
}

/// Metric box-planar UV0 projection matching `surface_bsdf_uv/slim_mikktspace.rs`.
fn compute_box_planar_uv0(
    mesh: &qualia_core_db::render::assets::Mesh,
    normals: &[[f32; 3]],
    tile_size_m: f64,
) -> Vec<[f32; 2]> {
    let origin = [
        mesh.min[0].floor() as f64,
        mesh.min[1].floor() as f64,
        mesh.min[2].floor() as f64,
    ];
    let inv = 1.0 / tile_size_m.max(1e-4);
    mesh.positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let n = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
            let ax = n[0].abs();
            let ay = n[1].abs();
            let az = n[2].abs();
            let plane: u8 = if ay >= ax && ay >= az {
                if n[1] >= 0.0 { 2 } else { 3 }
            } else if ax >= az {
                if n[0] >= 0.0 { 0 } else { 1 }
            } else if n[2] >= 0.0 {
                4
            } else {
                5
            };
            let x = p[0] as f64 - origin[0];
            let y = p[1] as f64 - origin[1];
            let z = p[2] as f64 - origin[2];
            let uv = match plane {
                0 => [-z * inv, y * inv],  // +X: (-Z) x (+Y) = +X
                1 => [z * inv, y * inv],   // -X: (+Z) x (+Y) = -X
                2 => [x * inv, -z * inv],  // +Y: (+X) x (-Z) = +Y
                3 => [x * inv, z * inv],   // -Y: (+X) x (+Z) = -Y
                4 => [x * inv, y * inv],   // +Z: (+X) x (+Y) = +Z
                _ => [-x * inv, y * inv],  // -Z: (-X) x (+Y) = -Z
            };
            [uv[0] as f32, uv[1] as f32]
        })
        .collect()
}

fn catmull_rom_axis(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3], p3: [f64; 3], t: f64) -> [f64; 3] {
    let t2 = t * t;
    let t3 = t2 * t;
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = 0.5
            * ((2.0 * p1[i])
                + (-p0[i] + p2[i]) * t
                + (2.0 * p0[i] - 5.0 * p1[i] + 4.0 * p2[i] - p3[i]) * t2
                + (-p0[i] + 3.0 * p1[i] - 3.0 * p2[i] + p3[i]) * t3);
    }
    out
}

fn densify_axis_cubic(axis: &[[f64; 3]], samples: usize) -> Vec<[f64; 3]> {
    const MAX_STATIONS: usize = 4096;
    let n = axis.len();
    if n < 2 {
        return axis.to_vec();
    }
    // profile_sweep admits 2..=4096; uncapped (n-1)*samples+1 overflows at 257*16.
    let max_steps = (MAX_STATIONS - 1) / (n - 1);
    if max_steps == 0 {
        return axis.to_vec();
    }
    let steps = samples.max(1).min(max_steps);
    let mut out = Vec::with_capacity((n - 1) * steps + 1);
    out.push(axis[0]);
    for seg in 0..(n - 1) {
        let i0 = if seg == 0 { 0 } else { seg - 1 };
        let i1 = seg;
        let i2 = seg + 1;
        let i3 = (seg + 2).min(n - 1);
        for s in 1..=steps {
            if s == steps {
                out.push(axis[i2]);
            } else {
                let t = s as f64 / steps as f64;
                out.push(catmull_rom_axis(axis[i0], axis[i1], axis[i2], axis[i3], t));
            }
        }
    }
    out
}

struct Ifc4WallRoundtrip {
    has_wall: bool,
    wall_length_m: Option<f64>,
    wall_thickness_m: Option<f64>,
    wall_height_m: Option<f64>,
}

fn step_real(v: &manifold_bim_csg::StepVal) -> Option<f64> {
    match v {
        manifold_bim_csg::StepVal::Real(x) => Some(*x),
        manifold_bim_csg::StepVal::Int(x) => Some(*x as f64),
        _ => None,
    }
}

fn ifc4_roundtrip_wall(file: &manifold_bim_csg::StepFile) -> Ifc4WallRoundtrip {
    let mut ids: Vec<u64> = file.entities.keys().copied().collect();
    ids.sort_unstable();
    let mut has_wall = false;
    let mut wall_length_m = None;
    let mut wall_thickness_m = None;
    let mut wall_height_m = None;
    for id in ids {
        let Some(ent) = file.entities.get(&id) else {
            continue;
        };
        let name = ent.name.to_ascii_uppercase();
        if name == "IFCWALLSTANDARDCASE" || name == "IFCWALL" {
            has_wall = true;
        }
        if name == "IFCRECTANGLEPROFILEDEF" && ent.args.len() >= 5 {
            wall_length_m = step_real(&ent.args[3]).or(wall_length_m);
            wall_thickness_m = step_real(&ent.args[4]).or(wall_thickness_m);
        }
        if name == "IFCEXTRUDEDAREASOLID" && ent.args.len() >= 4 {
            wall_height_m = step_real(&ent.args[3]).or(wall_height_m);
        }
    }
    Ifc4WallRoundtrip {
        has_wall,
        wall_length_m,
        wall_thickness_m,
        wall_height_m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    fn make_test_host<'a>(
        limits: &'a ToolLimits,
        cancel: &'a AtomicBool,
    ) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    fn vec3(x: f64, y: f64, z: f64) -> Value {
        Value::List(vec![Value::F64(x), Value::F64(y), Value::F64(z)])
    }

    #[test]
    fn assembly_dedups_materials_seals_uv01_and_mat5() {
        use qualia_core_db::container_10d::{
            Container10dHeader, MAGIC_MAT5, MATERIAL_V5_SECTION_VERSION, MaterialRecord,
            SectionType, SubmeshRange, material_container_counts, parse_section_table,
            read_material_section_into, read_texture_coordinate_section_into,
        };

        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel);
        let color = Value::List(vec![
            Value::F64(0.35),
            Value::F64(0.55),
            Value::F64(0.75),
            Value::F64(1.0),
        ]);
        let args = BTreeMap::from([(
            "parts".into(),
            Value::List(vec![
                Value::Record(BTreeMap::from([
                    ("key".into(), Value::String("leg_a".into())),
                    ("shape".into(), Value::String("box".into())),
                    ("semantic_id".into(), Value::U64(101)),
                    ("color".into(), color.clone()),
                    ("roughness".into(), Value::F64(0.4)),
                    ("metallic".into(), Value::F64(0.1)),
                ])),
                Value::Record(BTreeMap::from([
                    ("key".into(), Value::String("leg_b".into())),
                    ("shape".into(), Value::String("box".into())),
                    ("semantic_id".into(), Value::U64(202)),
                    ("translation".into(), vec3(2.0, 0.0, 0.0)),
                    ("color".into(), color),
                    ("roughness".into(), Value::F64(0.4)),
                    ("metallic".into(), Value::F64(0.1)),
                ])),
            ]),
        )]);
        let res = host.sweep_assembly_profile(&args).expect("assembly");
        let rec = record(&res).expect("record");
        let mesh = host.mesh(required(rec, "mesh").unwrap()).unwrap();
        let bytes = &host
            .workspace
            .encoded(required(rec, "container_10d").unwrap())
            .unwrap()
            .bytes;

        let hdr = Container10dHeader::parse(bytes).unwrap();
        let descs = parse_section_table(bytes, &hdr).unwrap();
        assert!(
            descs
                .iter()
                .any(|d| d.section_type == SectionType::TextureCoordinates as u8),
            "UV01 section (14) must be present"
        );
        let mat_desc = descs
            .iter()
            .find(|d| d.typ() == Some(SectionType::Materials))
            .expect("Materials section present");
        let mat_slice = &bytes[mat_desc.byte_offset as usize
            ..(mat_desc.byte_offset + mat_desc.byte_length) as usize];
        assert_eq!(&mat_slice[..4], &MAGIC_MAT5, "assembly must seal MAT5");
        assert_eq!(
            u16::from_le_bytes([mat_slice[4], mat_slice[5]]),
            MATERIAL_V5_SECTION_VERSION
        );

        let (mc, rc) = material_container_counts(bytes).unwrap();
        assert_eq!(mc, 1, "identical parts must collapse to 1 MaterialRecord");
        assert_eq!(rc, 2, "each part must keep its own SubmeshRange");
        let mut mats = vec![MaterialRecord::legacy_default(); mc];
        let mut ranges = vec![
            SubmeshRange {
                first_index: 0,
                index_count: 0,
                material_id: 0,
                semantic_id: 0,
            };
            rc
        ];
        read_material_section_into(bytes, (mesh.triangles.len() * 3) as u32, &mut mats, &mut ranges)
            .unwrap();
        let sem_ids: Vec<u64> = ranges.iter().map(|r| r.semantic_id).collect();
        assert_eq!(sem_ids, vec![101, 202]);

        let mut uvs = vec![[0.0f32; 2]; mesh.positions.len()];
        let got_uvs = read_texture_coordinate_section_into(bytes, mesh.positions.len(), &mut uvs)
            .expect("read UV01");
        assert_eq!(got_uvs, mesh.positions.len());
        assert!(uvs.iter().any(|uv| uv[0] != 0.0 || uv[1] != 0.0));
    }

    #[test]
    fn assembly_smooth_shading_retains_shared_vertex_normals() {
        let limits = ToolLimits::default(); let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel);
        let make_args = |shading: &str| BTreeMap::from([("parts".into(), Value::List(vec![Value::Record(BTreeMap::from([
            ("key".into(), Value::String("ball".into())), ("shape".into(), Value::String("sphere".into())),
            ("shading".into(), Value::String(shading.into()))
        ]))]))]);
        let flat = host.sweep_assembly_profile(&make_args("flat")).unwrap();
        let smooth = host.sweep_assembly_profile(&make_args("smooth")).unwrap();
        let fm = host.mesh(required(record(&flat).unwrap(), "mesh").unwrap()).unwrap();
        let sm = host.mesh(required(record(&smooth).unwrap(), "mesh").unwrap()).unwrap();
        assert!(sm.positions.len() < fm.positions.len());
        let bytes = &host.workspace.encoded(required(record(&smooth).unwrap(), "container_10d").unwrap()).unwrap().bytes;
        let normals = qualia_core_db::container_10d::read_container_mesh_frames(bytes, sm.positions.len()).unwrap().unwrap().normals.unwrap();
        for tri in &sm.triangles {
            for &v in tri { assert!((normals[v as usize].iter().map(|x| x*x).sum::<f32>() - 1.0).abs() < 1e-4); }
        }
        assert!(sm.triangles.iter().any(|t| normals[t[0] as usize] != normals[t[1] as usize]));
    }

    #[test]
    fn test_manifold_sweep_assembly_linear_and_cubic() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel);

        let mut linear_args = BTreeMap::new();
        linear_args.insert(
            "axis".into(),
            Value::List(vec![
                vec3(0.0, 0.0, 0.0),
                vec3(0.0, 1.0, 1.0),
                vec3(0.0, 0.0, 2.0),
            ]),
        );
        linear_args.insert("interpolation".into(), Value::String("linear".into()));
        linear_args.insert("caps".into(), Value::Bool(true));
        let linear = host
            .sweep_assembly_profile(&linear_args)
            .expect("linear sweep");
        let rec_l = record(&linear).expect("record");
        let mesh_l = rec_l.get("mesh").expect("mesh").clone();
        let n_linear = {
            let Artifact::Mesh(linear_mesh) = host.workspace.get(&mesh_l).expect("linear mesh")
            else {
                panic!("expected mesh");
            };
            assert!(!linear_mesh.triangles.is_empty());
            assert!(linear_mesh.positions.len() >= 8);
            linear_mesh.positions.len()
        };

        let mut cubic_args = linear_args.clone();
        cubic_args.insert("interpolation".into(), Value::String("cubic".into()));
        cubic_args.insert("samples".into(), Value::U64(4));
        let cubic = host
            .sweep_assembly_profile(&cubic_args)
            .expect("cubic sweep");
        let rec_c = record(&cubic).expect("record");
        let mesh_c = rec_c.get("mesh").expect("mesh");
        let Artifact::Mesh(cubic_mesh) = host.workspace.get(mesh_c).expect("cubic mesh") else {
            panic!("expected mesh");
        };
        assert!(
            cubic_mesh.positions.len() > n_linear,
            "cubic densify must add sweep stations"
        );
        for p in &cubic_mesh.positions {
            assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
        }
        let container = rec_c.get("container_10d").expect("10d");
        assert_eq!(host.workspace.encoded(container).unwrap().kind, "10d");
    }

    #[test]
    fn test_manifold_sweep_cubic_densify_caps_at_4096() {
        // 256*16+1 = 4097 without the cap; profile_sweep then rejects 2..=4096.
        let n = 257usize;
        let pts: Vec<[f64; 3]> = (0..n)
            .map(|i| [0.0, 0.0, i as f64 * 0.01])
            .collect();
        let densified = densify_axis_cubic(&pts, 16);
        assert!(
            densified.len() >= 2 && densified.len() <= 4096,
            "cubic densify must stay in 2..=4096, got {}",
            densified.len()
        );
        let linear_4096: Vec<[f64; 3]> = (0..4096).map(|i| [0.0, 0.0, i as f64]).collect();
        assert_eq!(
            densify_axis_cubic(&linear_4096, 16).len(),
            4096,
            "cubic of a 4096-station spine must not grow past the sweep cap"
        );

        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel);
        let axis: Vec<Value> = (0..n)
            .map(|i| vec3(0.0, 0.0, i as f64 * 0.01))
            .collect();
        let mut args = BTreeMap::new();
        args.insert("axis".into(), Value::List(axis));
        args.insert("interpolation".into(), Value::String("cubic".into()));
        args.insert("samples".into(), Value::U64(16));
        args.insert("caps".into(), Value::Bool(true));
        let cubic = host
            .sweep_assembly_profile(&args)
            .expect("cubic samples=16 on a 257-station spine");
        let rec = record(&cubic).expect("record");
        let mesh_h = rec.get("mesh").expect("mesh");
        let Artifact::Mesh(mesh) = host.workspace.get(mesh_h).expect("mesh") else {
            panic!("expected mesh");
        };
        assert!(!mesh.triangles.is_empty());
        assert!(mesh.positions.len() >= 8);
        for p in &mesh.positions {
            assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
        }
    }

    #[test]
    fn test_manifold_compile_bim_ifc4_roundtrip() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel);

        let mut args = BTreeMap::new();
        args.insert(
            "project_name".into(),
            Value::String("Roundtrip Hall".into()),
        );
        args.insert("wall_length_m".into(), Value::F64(8.0));
        args.insert("wall_height_m".into(), Value::F64(3.2));
        args.insert("wall_thickness_m".into(), Value::F64(0.25));
        args.insert("floor_to_floor_m".into(), Value::F64(3.2));
        let res = host.compile_bim_ifc4(&args).expect("ifc4");
        let rec = record(&res).expect("record");
        let mesh_h = rec.get("mesh").expect("mesh");
        let Artifact::Mesh(mesh) = host.workspace.get(mesh_h).expect("bim mesh") else {
            panic!("expected mesh");
        };
        assert!(!mesh.triangles.is_empty());
        assert!(!mesh.positions.is_empty());

        let ifc_h = rec.get("ifc_resource").expect("ifc");
        let encoded = host.workspace.encoded(ifc_h).expect("ifc bytes");
        assert_eq!(encoded.kind, "ifc");
        let text = std::str::from_utf8(&encoded.bytes).unwrap();
        assert!(text.contains("FILE_SCHEMA(('IFC4'))"));
        assert!(text.contains("IFCWALLSTANDARDCASE"));
        assert!(text.contains("IFCEXTRUDEDAREASOLID"));
        assert_eq!(
            rec.get("ifc_schema"),
            Some(&Value::String("IFC4".into()))
        );
        assert_eq!(rec.get("ifc_has_wall"), Some(&Value::Bool(true)));
        let len = match rec.get("ifc_wall_length_m") {
            Some(Value::F64(v)) => *v,
            _ => panic!("missing wall length roundtrip"),
        };
        let thk = match rec.get("ifc_wall_thickness_m") {
            Some(Value::F64(v)) => *v,
            _ => panic!("missing wall thickness roundtrip"),
        };
        let h = match rec.get("ifc_wall_height_m") {
            Some(Value::F64(v)) => *v,
            _ => panic!("missing wall height roundtrip"),
        };
        assert!((len - 8.0).abs() < 1e-6);
        assert!((thk - 0.25).abs() < 1e-6);
        assert!((h - 3.2).abs() < 1e-6);

        let reparsed =
            manifold_bim_csg::parse_step(&encoded.bytes).expect("reparse IFC STEP");
        assert_eq!(reparsed.schema.to_ascii_uppercase(), "IFC4");
        let rt = ifc4_roundtrip_wall(&reparsed);
        assert!(rt.has_wall);
        assert_eq!(rt.wall_length_m, Some(8.0));
    }
}
