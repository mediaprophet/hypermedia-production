//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeMap;
use qualia_core_db::{
    container_10d::{
        header::Container10dHeader,
        section::{SectionType, parse_section_table},
        surface_reading::decode_surface_reading,
    },
    hypermedia_authoring::Camera3D,
    render::compile_10d::{Compile10dExtras, compile_mesh_to_10d_with_extras_and_frames, decode_10d_mesh},
};
use vibe::Value;
use crate::{Args, Artifact, AssetHost, boolean, fields, integer, list, num, number, record, required, text, vector};

impl AssetHost<'_> {
    pub(super) fn manifold_compile_10d_pbr(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mesh",
                "entity_iri",
                "albedo",
                "source_10d",
                "tangents",
                "bsdf_graph",
                "colour_map",
                "normal_map",
                "orm_map",
                "materials",
                "topology",
                "spatial_index",
                "camera_position",
                "camera_target",
                "camera_up",
                "camera_fov",
                "camera_near",
                "dependencies",
                "meshlet_dag",
                "cohort_ids",
                "cohort_count",
                "impostor_atlas",
                "impostor_grid",
                "impostor_view_resolution",
                "runtime_slim",
                "emit_open_master_manifest",
                "output_stem",
                "runtime_10d_filename",
                "offline_master_filename",
            ],
        )?;
        let topology = boolean(a, "topology", true)?;
        let spatial_index = boolean(a, "spatial_index", true)?;
        let impostor_atlas = boolean(a, "impostor_atlas", false)?;
        let runtime_slim = boolean(a, "runtime_slim", false)?;
        let emit_open_master = boolean(a, "emit_open_master_manifest", false)?;

        let mesh = {
            let Artifact::Mesh(m) = self.workspace.get(required(a, "mesh")?)? else {
                return Err("Expected mesh handle for 'mesh'".into());
            };
            m.clone()
        };
        let mesh_index = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(mesh_index).and_then(|v| v.clone());
        let single_binding_requested = ["bsdf_graph", "colour_map", "normal_map", "orm_map"]
            .iter()
            .any(|key| a.contains_key(*key));
        let multi_materials_requested = a.contains_key("materials");
        if single_binding_requested && multi_materials_requested {
            return Err(
                "Specify either 'materials' or single-material binding fields (bsdf_graph/colour_map/normal_map/orm_map), not both"
                    .into(),
            );
        }
        let binding_requested = single_binding_requested || multi_materials_requested;
        if binding_requested
            && imported
                .as_ref()
                .is_some_and(|v| !v.materials.is_empty() && !v.texture_dependencies.is_empty())
        {
            return Err(
                "Explicit material binding cannot replace imported material assignments".into(),
            );
        }

        let total_indices = u32::try_from(mesh.triangles.len().saturating_mul(3))
            .map_err(|_| "Mesh index count exceeds u32")?;
        let mut authored_textures: Vec<Value> = Vec::new();
        let mut seen_texture_digests: std::collections::BTreeSet<[u8; 32]> =
            std::collections::BTreeSet::new();
        let mut any_normal_map = a.contains_key("normal_map");

        let authored_multi: Option<(
            Vec<qualia_core_db::container_10d::MaterialRecord>,
            Vec<qualia_core_db::container_10d::SubmeshRange>,
        )> = if let Some(materials_val) = a.get("materials") {
            let (mats, ranges, textures, has_normal) =
                self.parse_explicit_materials(materials_val, imported.as_deref(), total_indices)?;
            any_normal_map |= has_normal;
            for (digest, dep) in textures {
                if seen_texture_digests.insert(digest) {
                    authored_textures.push(dep);
                }
            }
            Some((mats, ranges))
        } else if single_binding_requested {
            let mut single_mat = qualia_core_db::container_10d::MaterialRecord::legacy_default();
            if let Some(graph) = a.get("bsdf_graph") {
                self.apply_bsdf_graph(graph, &mut single_mat)?;
            }
            let mut colour_digest = [0u8; 32];
            let mut normal_digest = [0u8; 32];
            let mut orm_digest = [0u8; 32];
            for key in ["colour_map", "normal_map", "orm_map"] {
                if let Some(handle) = a.get(key) {
                    let (digest, dep) = self.bind_png_texture_handle(handle, key)?;
                    match key {
                        "colour_map" => {
                            single_mat.base_color_texture = digest;
                            colour_digest = digest;
                        }
                        "normal_map" => {
                            single_mat.normal_texture = digest;
                            normal_digest = digest;
                        }
                        _ => {
                            single_mat.metallic_roughness_texture = digest;
                            single_mat.occlusion_texture = digest;
                            orm_digest = digest;
                        }
                    }
                    if seen_texture_digests.insert(digest) {
                        authored_textures.push(dep);
                    }
                }
            }
            if let Some(data) = imported
                .as_ref()
                .filter(|v| !v.materials.is_empty() && !v.submeshes.is_empty())
            {
                // Preserve per-part assembly materials and ranges while binding shared maps.
                let mut mats = data.materials.clone();
                if mats.len() == 1 && a.contains_key("bsdf_graph") {
                    mats[0].base_color = single_mat.base_color;
                    mats[0].roughness = single_mat.roughness;
                    mats[0].metallic = single_mat.metallic;
                    super::compile_10d_pbr_mat5::copy_mat5_fields(&single_mat, &mut mats[0]);
                }
                for mat in &mut mats {
                    if colour_digest != [0u8; 32] && mat.base_color_texture == [0u8; 32] {
                        mat.base_color_texture = colour_digest;
                    }
                    if normal_digest != [0u8; 32] && mat.normal_texture == [0u8; 32] {
                        mat.normal_texture = normal_digest;
                    }
                    if orm_digest != [0u8; 32] {
                        if mat.metallic_roughness_texture == [0u8; 32] {
                            mat.metallic_roughness_texture = orm_digest;
                        }
                        if mat.occlusion_texture == [0u8; 32] {
                            mat.occlusion_texture = orm_digest;
                        }
                    }
                    super::compile_10d_pbr_mat5::finalize_height_source_flag(mat);
                }
                Some((mats, data.submeshes.clone()))
            } else {
                super::compile_10d_pbr_mat5::finalize_height_source_flag(&mut single_mat);
                let range = qualia_core_db::container_10d::SubmeshRange {
                    first_index: 0,
                    index_count: total_indices,
                    material_id: single_mat.id,
                    semantic_id: 0,
                };
                Some((vec![single_mat], vec![range]))
            }
        } else {
            None
        };

        let albedo = if let Some(av) = a.get("albedo") {
            let Artifact::Rgba(rgba) = self.workspace.get(av)? else {
                return Err("Expected rgba handle for 'albedo'".into());
            };
            Some(rgba.clone())
        } else {
            None
        };

        let source_10d_bytes = if let Some(sv) = a.get("source_10d") {
            Some(self.workspace.encoded(sv)?.bytes.clone())
        } else {
            None
        };
        let source_10d_colors = source_10d_bytes
            .as_deref()
            .and_then(decode_source_10d_vertex_colors);

        let nv = mesh.positions.len();
        let mut atlas_uvs = source_10d_bytes
            .as_deref()
            .and_then(|b| read_uv01_atlas(b, nv))
            .or_else(|| imported.as_ref().and_then(|v| v.texture_coordinates_0.clone()));
        // Auto-unwrap only when the author did not pass source_10d. A present
        // source_10d UV01 count must match the mesh (fail-closed in consume).
        if atlas_uvs.is_none()
            && a.get("source_10d").is_none()
            && albedo.is_some()
            && nv >= 3
            && !mesh.triangles.is_empty()
        {
            let mut unwrap_args = BTreeMap::new();
            unwrap_args.insert("mesh".into(), required(a, "mesh")?.clone());
            unwrap_args.insert("iterations".into(), Value::U64(8));
            if let Ok(Value::Record(rec)) =
                self.surface_bsdf_uv_op("hypermedia.surface.unwrap_slim", &unwrap_args)
            {
                if let Some(uv_val) = rec.get("uvs") {
                    if let Ok(parsed) = crate::surface_bsdf_uv::parse_vertex_uvs(self, uv_val, nv) {
                        atlas_uvs = Some(
                            parsed
                                .into_iter()
                                .map(|uv| [uv[0] as f32, uv[1] as f32])
                                .collect(),
                        );
                    }
                }
                if atlas_uvs.is_none() {
                    if let Some(c10d) = rec.get("container_10d") {
                        if let Ok(res) = self.workspace.encoded(c10d) {
                            atlas_uvs = read_uv01_atlas(&res.bytes, nv);
                        }
                    }
                }
            }
        }

        let n = mesh.positions.len() + mesh.triangles.len();
        self.charge(n * 50 + 2048, n * 256 + 16384)?;

        // Compute smooth area-weighted per-vertex unit normals of length mesh.vertex_count()
        let mut normals = vec![[0.0f32; 3]; mesh.positions.len()];
        for tri in &mesh.triangles {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;
            if i0 >= mesh.positions.len() || i1 >= mesh.positions.len() || i2 >= mesh.positions.len() {
                continue;
            }
            let p0 = mesh.positions[i0];
            let p1 = mesh.positions[i1];
            let p2 = mesh.positions[i2];
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let cross = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            for &idx in &[i0, i1, i2] {
                normals[idx][0] += cross[0];
                normals[idx][1] += cross[1];
                normals[idx][2] += cross[2];
            }
        }
        for n in &mut normals {
            let len_sq = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
            if len_sq > 1e-12 {
                let inv = 1.0 / len_sq.sqrt();
                n[0] *= inv;
                n[1] *= inv;
                n[2] *= inv;
            } else {
                *n = [0.0, 1.0, 0.0];
            }
        }
        if let Some(authored) = imported.as_ref().and_then(|v| v.normals.as_ref()) {
            if authored.len() != nv { return Err("Imported normal count does not match mesh".into()); }
            normals.clone_from(authored);
        }
        let supplied_tangents = a.get("tangents").map(|value| -> Result<Vec<[f32; 4]>, String> {
            list(value)?.iter().map(|item| {
                let t = vector::<4>(item)?;
                if !t.iter().all(|v| v.is_finite()) || (t[3] != 1.0 && t[3] != -1.0) {
                    return Err("tangent must be finite with handedness +1 or -1".into());
                }
                Ok([t[0] as f32, t[1] as f32, t[2] as f32, t[3] as f32])
            }).collect()
        }).transpose()?;
        let tangents = supplied_tangents.as_deref().or_else(|| imported.as_ref().and_then(|v| v.tangents.as_deref()));
        if tangents.is_some_and(|v| v.len() != nv) { return Err("Imported tangent count does not match mesh".into()); }
        if !authored_textures.is_empty() && atlas_uvs.is_none() {
            return Err("Texture binding requires vertex-aligned UV01 via source_10d".into());
        }
        if any_normal_map && tangents.is_none() {
            return Err("Normal map binding requires vertex-aligned tangents".into());
        }

        // Sample albedo: SLIM UV01 atlas, then camera look-at projection, then
        // spherical only when no atlas exists.
        let surface_reading: Option<Vec<[f32; 4]>> = if let Some(rgba) = albedo {
            if rgba.width == 0 || rgba.height == 0 || rgba.pixels.is_empty() {
                return Err("Albedo image has empty dimensions".into());
            }
            let centroid = mesh.centroid();
            let camera_eye = match a.get("camera_position") {
                Some(v) => Some(vector::<3>(v)?),
                None => None,
            };
            let camera_target = match a.get("camera_target") {
                Some(v) => vector::<3>(v)?,
                None => [centroid[0] as f64, centroid[1] as f64, centroid[2] as f64],
            };
            let camera_up = match a.get("camera_up") {
                Some(v) => vector::<3>(v)?,
                None => [0.0, 1.0, 0.0],
            };
            let camera_fov = number(a, "camera_fov", 45.0)?;
            let camera_near = number(a, "camera_near", 0.1)?;
            let mut readings = Vec::with_capacity(mesh.positions.len());
            let pi = std::f64::consts::PI;
            let two_pi = 2.0 * pi;
            let max_x = (rgba.width - 1) as f64;
            let max_y = (rgba.height - 1) as f64;
            let vw = rgba.width as f64;
            let vh = rgba.height as f64;

            let sample_uv = |u: f64, v: f64| -> [f32; 4] {
                let px = ((u * max_x).round() as usize).min(rgba.width as usize - 1);
                let py = ((v * max_y).round() as usize).min(rgba.height as usize - 1);
                let idx = py * rgba.width as usize + px;
                let pix = rgba.pixels.get(idx).copied().unwrap_or([255, 255, 255, 255]);
                [
                    pix[0] as f32 / 255.0,
                    pix[1] as f32 / 255.0,
                    pix[2] as f32 / 255.0,
                    pix[3] as f32 / 255.0,
                ]
            };

            for (i, p) in mesh.positions.iter().enumerate() {
                let dx = (p[0] - centroid[0]) as f64;
                let dy = (p[1] - centroid[1]) as f64;
                let dz = (p[2] - centroid[2]) as f64;
                let r = (dx * dx + dy * dy + dz * dz).sqrt();
                let atlas = atlas_uvs.as_ref().and_then(|uvs| {
                    uvs.get(i).map(|uv| {
                        sample_uv(
                            (uv[0] as f64).clamp(0.0, 1.0),
                            (uv[1] as f64).clamp(0.0, 1.0),
                        )
                    })
                });
                // Camera look-at means albedo is a photograph: do not resample it
                // through auto-unwrap UVs or spherical smear. Authored source_10d
                // UVs remain a valid fallback. Spherical only when no camera and
                // no atlas.
                let use_atlas_albedo =
                    atlas.is_some() && (camera_eye.is_none() || source_10d_bytes.is_some());
                let spherical = if camera_eye.is_some() || atlas.is_some() {
                    None
                } else if r < 1e-9 {
                    Some(sample_uv(0.5, 0.5))
                } else {
                    let phi = dz.atan2(dx);
                    let u = (phi / two_pi + 0.5).clamp(0.0, 1.0);
                    let lat = (dy / r).clamp(-1.0, 1.0).asin();
                    let v = (lat / pi + 0.5).clamp(0.0, 1.0);
                    Some(sample_uv(u, v))
                };
                let atlas = if use_atlas_albedo { atlas } else { None };

                let projected = if let Some(eye) = camera_eye {
                    let world = [p[0] as f64, p[1] as f64, p[2] as f64];
                    let n = normals[i];
                    let view = [eye[0] - world[0], eye[1] - world[1], eye[2] - world[2]];
                    let facing = n[0] as f64 * view[0] + n[1] as f64 * view[1] + n[2] as f64 * view[2];
                    if facing > 0.0 {
                        Camera3D::unproject_position_look_at(
                            eye,
                            camera_target,
                            camera_up,
                            camera_fov,
                            world,
                            (vw, vh),
                            camera_near,
                        )
                        .and_then(|px| {
                            if px[0] < 0.0 || px[1] < 0.0 || px[0] >= vw || px[1] >= vh {
                                return None;
                            }
                            let color = sample_uv(px[0] / vw, px[1] / vh);
                            // Key near-black studio backdrop so it does not stain the mesh.
                            if color[0].max(color[1]).max(color[2]) < 0.05 {
                                None
                            } else {
                                Some(color)
                            }
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };

                readings.push(
                    projected
                        .or(atlas)
                        .or(spherical)
                        .unwrap_or([0.5, 0.5, 0.5, 1.0]),
                );
            }
            Some(readings)
        } else if let Some((ref_pos, ref_cols)) = source_10d_colors {
            Some(transfer_nearest_vertex_colors(
                &mesh.positions,
                &ref_pos,
                &ref_cols,
            ))
        } else {
            None
        };

        let bytes = match compile_mesh_to_10d_with_extras_and_frames(
            &mesh,
            &[],
            None,
            Compile10dExtras {
                topology,
                spatial_index,
            },
            surface_reading.as_deref(),
            Some(&normals),
            tangents,
        ) {
            Ok(b) => b,
            Err(_) if topology => compile_mesh_to_10d_with_extras_and_frames(
                &mesh,
                &[],
                None,
                Compile10dExtras {
                    topology: false,
                    spatial_index,
                },
                surface_reading.as_deref(),
                Some(&normals),
                tangents,
            )
            .map_err(|e| format!("10D PBR compile failed: {e:?}"))?,
            Err(e) => return Err(format!("10D PBR compile failed: {e:?}")),
        };

        let sealed = if let Some(uvs) = atlas_uvs.as_ref() {
            qualia_core_db::container_10d::attach_texture_coordinate_section(&bytes, uvs)
                .map_err(|e| format!("UV01 attach failed: {e:?}"))?
        } else {
            bytes
        };
        let entity_iri = crate::asset_entity_iri(a.get("entity_iri"), &sealed)?;
        let entity_hash = qualia_core_db::q_hash(&entity_iri);
        let mut inherited_source_materials = false;
        let sealed = if let Some((mut mats, mut ranges)) = authored_multi {
            mats.sort_by_key(|m| m.id);
            mats.dedup_by_key(|m| m.id);
            for range in &mut ranges {
                if range.semantic_id == 0 {
                    range.semantic_id = entity_hash;
                }
            }
            qualia_core_db::container_10d::attach_material_section(
                &sealed,
                &mats,
                &ranges,
                total_indices,
            )
            .map_err(|e| format!("Material attachment failed: {e:?}"))?
        } else if let Some(data) = imported.as_ref().filter(|v| !v.materials.is_empty()) {
            let mut mats = data.materials.clone();
            mats.sort_by_key(|m| m.id);
            mats.dedup_by_key(|m| m.id);
            let mut ranges = data.submeshes.clone();
            for range in &mut ranges {
                if range.semantic_id == 0 {
                    range.semantic_id = entity_hash;
                }
            }
            qualia_core_db::container_10d::attach_material_section(
                &sealed,
                &mats,
                &ranges,
                total_indices,
            )
            .map_err(|e| format!("Imported material attachment failed: {e:?}"))?
        } else if let Some((mut mats, mut ranges)) = source_10d_bytes
            .as_deref()
            .and_then(|b| read_source_10d_materials(b, total_indices))
        {
            inherited_source_materials = true;
            mats.sort_by_key(|m| m.id);
            mats.dedup_by_key(|m| m.id);
            for range in &mut ranges {
                if range.semantic_id == 0 {
                    range.semantic_id = entity_hash;
                }
            }
            qualia_core_db::container_10d::attach_material_section(
                &sealed,
                &mats,
                &ranges,
                total_indices,
            )
            .map_err(|e| format!("Source material attachment failed: {e:?}"))?
        } else {
            sealed
        };
        let centroid = mesh.centroid();
        let sealed = qualia_core_db::render::compile_10d::upgrade_legacy_10d_to_holographic_v2(
            &sealed,
            &entity_iri,
            1,
            [0.0, 3.0, 2.0, centroid[0], centroid[1], centroid[2], 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("10D PBR semantic sealing: {e:?}"))?;
        let sealed = super::compile_10d_pbr_meshlet::maybe_attach_mshl_v2_dag(a, &mesh, sealed)?;
        let sealed = if impostor_atlas {
            let grid = match a.get("impostor_grid") {
                Some(v) => u16::try_from(integer(v, "impostor_grid")?)
                    .map_err(|_| "impostor_grid exceeds u16")?,
                None => 4,
            };
            let vres = match a.get("impostor_view_resolution") {
                Some(v) => u16::try_from(integer(v, "impostor_view_resolution")?)
                    .map_err(|_| "impostor_view_resolution exceeds u16")?,
                None => 16,
            };
            super::compile_10d_impostor_lod::attach_impostor_atlas_v2_section(
                &sealed, &mesh, grid, vres,
            )?
        } else {
            sealed
        };
        let (final_bytes, offline_sidecar_val, open_master_val, slim_meta) = if runtime_slim {
            let derived_stem = match a.get("output_stem") {
                Some(v) => text(v)?.to_owned(),
                None => entity_iri
                    .rsplit(['/', ':', '#'])
                    .find(|seg| !seg.is_empty())
                    .map(|seg| {
                        seg.chars()
                            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                            .collect::<String>()
                    })
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("entity_{entity_hash:016x}")),
            };
            let runtime_fname = match a.get("runtime_10d_filename") {
                Some(v) => text(v)?.to_owned(),
                None => format!("{derived_stem}.runtime.10d"),
            };
            let offline_fname = match a.get("offline_master_filename") {
                Some(v) => text(v)?.to_owned(),
                None => format!(
                    "{derived_stem}.10d{}",
                    super::compile_10d_slim_wire::OFFLINE_MASTER_SIDECAR_SUFFIX
                ),
            };
            let split = super::compile_10d_slim_wire::split_10d_slim_wire(&sealed, true)?;
            let manifest_handle = if emit_open_master {
                let manifest = super::compile_10d_slim_wire::emit_open_master_manifest(
                    &super::compile_10d_slim_wire::OpenMasterManifestInput {
                        asset_uri: &entity_iri,
                        quality_profile: "production16",
                        spdx_license: "CC-BY-NC-ND-4.0",
                        creator: "Timothy Charles Holborn",
                        attribution_notice: "Copyright (c) 2026 Timothy Charles Holborn",
                        runtime_10d_filename: &runtime_fname,
                        offline_master_filename: &offline_fname,
                        runtime_10d_bytes: &split.runtime_10d,
                        offline_master_bytes: &split.offline_master_sidecar,
                        open_master_bytes: &sealed,
                        metrics: &split.metrics,
                    },
                )?;
                let mbytes = serde_json::to_vec_pretty(&manifest)
                    .map_err(|e| format!("Open-master manifest JSON encode failed: {e}"))?;
                Some(self.encode("json", mbytes)?)
            } else {
                None
            };
            let sidecar_handle = self.encode("10d", split.offline_master_sidecar)?;
            (
                split.runtime_10d,
                Some(sidecar_handle),
                manifest_handle,
                Some((split.metrics, runtime_fname, offline_fname)),
            )
        } else {
            (sealed, None, None, None)
        };
        let mut result = self.encode("10d", final_bytes)?;
        if let Value::Record(ref mut handle) = result {
            if let Some(sidecar) = offline_sidecar_val {
                handle.insert("offline_master_sidecar".into(), sidecar);
            }
            if let Some(manifest) = open_master_val {
                handle.insert("open_master_manifest".into(), manifest);
            }
            if let Some((m, rt_name, off_name)) = slim_meta {
                handle.insert("runtime_10d_filename".into(), Value::String(rt_name));
                handle.insert("offline_master_filename".into(), Value::String(off_name));
                handle.insert("wire_reduction_ratio".into(), Value::F64(m.wire_reduction_ratio));
                handle.insert("non_render_ratio".into(), Value::F64(m.non_render_ratio));
            }
        }
        let mut textures = authored_textures;
        if let Some(data) = imported {
            for dependency in &data.texture_dependencies {
                let kind = match dependency.mime_type.as_str() {
                    "image/png" => "png", "image/jpeg" => "jpeg", "image/webp" => "webp", "image/ktx2" => "ktx2",
                    other => return Err(format!("Unsupported imported texture MIME type: {other}")),
                };
                let resource = self.encode(kind, dependency.bytes.clone())?;
                let digest = dependency.digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
                textures.push(Value::Record(BTreeMap::from([
                    ("digest".into(), Value::String(digest)),
                    ("mime_type".into(), Value::String(dependency.mime_type.clone())),
                    ("resource".into(), resource),
                ])));
            }
        }
        if !textures.is_empty() {
            if let Value::Record(ref mut handle) = result { handle.insert("textures".into(), Value::List(textures)); }
        }
        if let Some(deps_val) = a.get("dependencies") {
            let deps_list = list(deps_val)?;
            if !deps_list.is_empty() {
                if let Value::Record(ref mut handle) = result {
                    handle.insert("dependencies".into(), Value::List(deps_list.to_vec()));
                }
            }
        }
        if inherited_source_materials {
            if let Some(src_val) = a.get("source_10d") {
                crate::propagate_textures(src_val, &mut result);
            }
        }
        Ok(result)
    }

    fn apply_bsdf_graph(
        &self,
        graph_val: &Value,
        mat: &mut qualia_core_db::container_10d::MaterialRecord,
    ) -> Result<(), String> {
        let resource = self.workspace.encoded(graph_val)?;
        if resource.kind != "json" {
            return Err("bsdf_graph must be the encoded JSON graph handle".into());
        }
        let graph: serde_json::Value = serde_json::from_slice(&resource.bytes)
            .map_err(|e| format!("Invalid BSDF graph: {e}"))?;
        if graph["schema"] != "cycles.bsdf.closure/v2" || graph["closure"] != "principled_v2" {
            return Err("Only principled_v2 graphs can bind to MAT4/MAT5".into());
        }
        let color = graph["base_color"]
            .as_array()
            .filter(|v| v.len() == 3)
            .ok_or("Invalid BSDF base_color")?;
        for (i, c) in color.iter().enumerate() {
            let value = c
                .as_f64()
                .filter(|v| (0.0..=1.0).contains(v))
                .ok_or("Invalid BSDF base_color")?;
            mat.base_color[i] = value as f32;
        }
        mat.roughness = graph["roughness"]
            .as_f64()
            .filter(|v| (0.0..=1.0).contains(v))
            .ok_or("Invalid BSDF roughness")? as f32;
        mat.metallic = graph["metallic"]
            .as_f64()
            .filter(|v| (0.0..=1.0).contains(v))
            .ok_or("Invalid BSDF metallic")? as f32;
        super::compile_10d_pbr_mat5::apply_bsdf_graph_mat5_fields(&graph, mat)?;
        Ok(())
    }

    fn bind_png_texture_handle(
        &self,
        handle: &Value,
        key: &str,
    ) -> Result<([u8; 32], Value), String> {
        use sha2::{Digest, Sha256};
        let resource = self.workspace.encoded(handle)?;
        if resource.kind != "png" || !resource.bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(format!("{key} requires an encoded PNG handle"));
        }
        let decoder = png::Decoder::new_with_limits(
            std::io::Cursor::new(&resource.bytes),
            png::Limits {
                bytes: self.limits.total_resource_bytes,
            },
        );
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("Invalid {key} PNG: {e}"))?;
        if reader.info().animation_control.is_some() {
            return Err(format!("{key} cannot be animated"));
        }
        let size = reader
            .output_buffer_size()
            .ok_or("Texture PNG size overflow")?;
        if size > self.limits.resource_bytes {
            return Err(format!("{key} decoded PNG exceeds resource budget"));
        }
        let mut pixels = vec![0; size];
        reader
            .next_frame(&mut pixels)
            .map_err(|e| format!("Invalid {key} PNG: {e}"))?;
        let digest: [u8; 32] = Sha256::digest(&resource.bytes).into();
        let dep = Value::Record(BTreeMap::from([
            (
                "digest".into(),
                Value::String(digest.iter().map(|b| format!("{b:02x}")).collect()),
            ),
            ("mime_type".into(), Value::String("image/png".into())),
            ("resource".into(), handle.clone()),
        ]));
        Ok((digest, dep))
    }

    fn apply_material_entry_fields(
        &self,
        entry: &Args,
        mat: &mut qualia_core_db::container_10d::MaterialRecord,
        textures: &mut Vec<([u8; 32], Value)>,
        any_normal_map: &mut bool,
    ) -> Result<(), String> {
        if let Some(graph) = entry.get("bsdf_graph") {
            self.apply_bsdf_graph(graph, mat)?;
        }
        if let Some(color_val) = entry.get("base_color").or_else(|| entry.get("color")) {
            let items = list(color_val)?;
            if items.len() != 3 && items.len() != 4 {
                return Err("Material base_color/color must have 3 or 4 components".into());
            }
            for (i, item) in items.iter().enumerate() {
                let c = num(item)?;
                if !(0.0..=1.0).contains(&c) {
                    return Err("Material base_color component must be in [0,1]".into());
                }
                mat.base_color[i] = c as f32;
            }
            if items.len() == 3 {
                mat.base_color[3] = 1.0;
            }
        }
        if let Some(r_val) = entry.get("roughness") {
            let r = num(r_val)?;
            if !(0.0..=1.0).contains(&r) {
                return Err("Material roughness must be in [0,1]".into());
            }
            mat.roughness = r as f32;
        }
        if let Some(m_val) = entry.get("metallic") {
            let m = num(m_val)?;
            if !(0.0..=1.0).contains(&m) {
                return Err("Material metallic must be in [0,1]".into());
            }
            mat.metallic = m as f32;
        }
        if let Some(e_val) = entry.get("emissive") {
            let e = vector::<3>(e_val)?;
            if e.iter().any(|v| !v.is_finite() || *v < 0.0 || *v > 100.0) {
                return Err("Material emissive components must be finite in [0,100]".into());
            }
            mat.emissive = [e[0] as f32, e[1] as f32, e[2] as f32];
        }
        super::compile_10d_pbr_mat5::apply_material_entry_mat5_fields(entry, mat)?;
        for (field_name, slot) in [
            ("colour_map", "colour_map"),
            ("base_color_map", "base_color_map"),
            ("normal_map", "normal_map"),
            ("orm_map", "orm_map"),
            ("emissive_map", "emissive_map"),
        ] {
            if let Some(handle) = entry.get(field_name) {
                let (digest, dep) = self.bind_png_texture_handle(handle, field_name)?;
                match slot {
                    "colour_map" | "base_color_map" => mat.base_color_texture = digest,
                    "normal_map" => {
                        mat.normal_texture = digest;
                        *any_normal_map = true;
                    }
                    "orm_map" => {
                        mat.metallic_roughness_texture = digest;
                        mat.occlusion_texture = digest;
                    }
                    "emissive_map" => mat.emissive_texture = digest,
                    _ => {}
                }
                textures.push((digest, dep));
            }
        }
        super::compile_10d_pbr_mat5::finalize_height_source_flag(mat);
        Ok(())
    }

    fn parse_explicit_materials(
        &self,
        materials_val: &Value,
        imported: Option<&qualia_core_db::render::assets::ImportedMesh>,
        total_indices: u32,
    ) -> Result<
        (
            Vec<qualia_core_db::container_10d::MaterialRecord>,
            Vec<qualia_core_db::container_10d::SubmeshRange>,
            Vec<([u8; 32], Value)>,
            bool,
        ),
        String,
    > {
        use qualia_core_db::container_10d::{
            MaterialRecord, OpacityMode, ShadingModel, SubmeshRange,
        };
        use qualia_core_db::q_hash;

        let items = list(materials_val)?;
        if items.is_empty() || items.len() > 512 {
            return Err("materials must contain 1..=512 entries".into());
        }
        const BASE_ALLOWED: &[&str] = &[
            "id",
            "key",
            "part_key",
            "part_index",
            "semantic_id",
            "first_triangle",
            "triangle_count",
            "first_index",
            "index_count",
            "bsdf_graph",
            "base_color",
            "color",
            "roughness",
            "metallic",
            "emissive",
            "colour_map",
            "base_color_map",
            "normal_map",
            "orm_map",
            "emissive_map",
        ];
        let allowed_keys: Vec<&str> = BASE_ALLOWED
            .iter()
            .copied()
            .chain(super::compile_10d_pbr_mat5::MAT5_MATERIAL_ENTRY_KEYS.iter().copied())
            .collect();

        let mut entries = Vec::with_capacity(items.len());
        let mut any_explicit_range = false;
        let mut all_explicit_range = true;
        for item in items {
            let rec = record(item)?;
            fields(rec, &allowed_keys)?;
            let has_range = rec.contains_key("first_triangle")
                || rec.contains_key("triangle_count")
                || rec.contains_key("first_index")
                || rec.contains_key("index_count");
            any_explicit_range |= has_range;
            all_explicit_range &= has_range;
            entries.push(rec);
        }
        if any_explicit_range && !all_explicit_range {
            return Err(
                "Either all materials entries must specify explicit triangle/index ranges or none"
                    .into(),
            );
        }

        let mut textures = Vec::new();
        let mut any_normal_map = false;

        if all_explicit_range {
            let mut materials_by_id: BTreeMap<u64, MaterialRecord> = BTreeMap::new();
            let mut ranges = Vec::with_capacity(entries.len());
            for (idx, entry) in entries.iter().enumerate() {
                let (first_index, index_count) = if entry.contains_key("first_triangle")
                    || entry.contains_key("triangle_count")
                {
                    let ft = integer(required(entry, "first_triangle")?, "first_triangle")?;
                    let tc = integer(required(entry, "triangle_count")?, "triangle_count")?;
                    let fi = u32::try_from(ft.saturating_mul(3))
                        .map_err(|_| "first_triangle index overflow")?;
                    let ic = u32::try_from(tc.saturating_mul(3))
                        .map_err(|_| "triangle_count index overflow")?;
                    (fi, ic)
                } else {
                    let fi = u32::try_from(integer(required(entry, "first_index")?, "first_index")?)
                        .map_err(|_| "first_index overflow")?;
                    let ic = u32::try_from(integer(required(entry, "index_count")?, "index_count")?)
                        .map_err(|_| "index_count overflow")?;
                    (fi, ic)
                };
                if index_count == 0
                    || first_index % 3 != 0
                    || index_count % 3 != 0
                    || first_index.checked_add(index_count).is_none_or(|end| end > total_indices)
                {
                    return Err(format!("Material entry {idx} has out-of-bounds triangle/index range"));
                }
                let mat_id = match entry.get("id") {
                    Some(Value::String(s)) => q_hash(s).max(1),
                    Some(v) => (integer(v, "id")? as u64).max(1),
                    None => match entry.get("key").or_else(|| entry.get("part_key")) {
                        Some(v) => q_hash(&format!("mat_part_{}", text(v)?)).max(1),
                        None => q_hash(&format!("mat_explicit_{idx}")).max(1),
                    },
                };
                let semantic_id = match entry.get("semantic_id") {
                    Some(Value::String(s)) => q_hash(s).max(1),
                    Some(v) => (integer(v, "semantic_id")? as u64).max(1),
                    None => 0,
                };
                let mut mat = MaterialRecord::legacy_default();
                mat.id = mat_id;
                mat.shading_model = ShadingModel::MetallicRoughness;
                mat.opacity_mode = OpacityMode::Opaque;
                self.apply_material_entry_fields(entry, &mut mat, &mut textures, &mut any_normal_map)?;
                materials_by_id.insert(mat.id, mat);
                ranges.push(SubmeshRange {
                    first_index,
                    index_count,
                    material_id: mat_id,
                    semantic_id,
                });
            }
            return Ok((
                materials_by_id.into_values().collect(),
                ranges,
                textures,
                any_normal_map,
            ));
        }

        // Per-part override mode against existing imported/assembly submeshes.
        let Some(data) = imported.filter(|v| !v.materials.is_empty() && !v.submeshes.is_empty()) else {
            return Err(
                "materials without explicit triangle/index ranges require a multi-part mesh with existing submeshes"
                    .into(),
            );
        };
        let mut materials_by_id: BTreeMap<u64, MaterialRecord> = data
            .materials
            .iter()
            .cloned()
            .map(|m| (m.id, m))
            .collect();
        let mut ranges = data.submeshes.clone();

        for (entry_idx, entry) in entries.iter().enumerate() {
            let target_indices: Vec<usize> = if let Some(pi_val) = entry.get("part_index") {
                let pi = integer(pi_val, "part_index")?;
                if pi >= ranges.len() {
                    return Err(format!("Material part_index {pi} out of range (len={})", ranges.len()));
                }
                vec![pi]
            } else if let Some(key_val) = entry.get("key").or_else(|| entry.get("part_key")) {
                let k = text(key_val)?;
                let mat_hash = q_hash(&format!("mat_part_{k}"));
                let sem_hash = q_hash(k);
                let matched: Vec<usize> = ranges
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.material_id == mat_hash || r.semantic_id == sem_hash)
                    .map(|(i, _)| i)
                    .collect();
                if matched.is_empty() {
                    return Err(format!("No submesh matched material key '{k}'"));
                }
                matched
            } else if let Some(id_val) = entry.get("id") {
                let target_id = match id_val {
                    Value::String(s) => q_hash(s).max(1),
                    v => (integer(v, "id")? as u64).max(1),
                };
                let matched: Vec<usize> = ranges
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.material_id == target_id)
                    .map(|(i, _)| i)
                    .collect();
                if matched.is_empty() {
                    return Err(format!("No submesh matched material id {target_id}"));
                }
                matched
            } else if let Some(sem_val) = entry.get("semantic_id") {
                let target_sem = match sem_val {
                    Value::String(s) => q_hash(s).max(1),
                    v => (integer(v, "semantic_id")? as u64).max(1),
                };
                let matched: Vec<usize> = ranges
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.semantic_id == target_sem)
                    .map(|(i, _)| i)
                    .collect();
                if matched.is_empty() {
                    return Err(format!("No submesh matched semantic_id {target_sem}"));
                }
                matched
            } else if entries.len() == ranges.len() {
                vec![entry_idx]
            } else {
                return Err(
                    "Material override entry requires part_index, key, id, semantic_id, or 1:1 count matching submeshes"
                        .into(),
                );
            };

            for range_idx in target_indices {
                let orig_mat_id = ranges[range_idx].material_id;
                let mut mat = materials_by_id
                    .get(&orig_mat_id)
                    .cloned()
                    .unwrap_or_else(|| {
                        let mut m = MaterialRecord::legacy_default();
                        m.id = orig_mat_id;
                        m
                    });
                self.apply_material_entry_fields(entry, &mut mat, &mut textures, &mut any_normal_map)?;
                // If multiple ranges shared orig_mat_id and only one is targeted by part_index,
                // mint a unique material id for the overridden range so siblings remain untouched.
                let shared_by_others = ranges
                    .iter()
                    .enumerate()
                    .any(|(i, r)| i != range_idx && r.material_id == orig_mat_id);
                if shared_by_others && entry.contains_key("part_index") {
                    let unique_id = q_hash(&format!("mat_override_{orig_mat_id}_{range_idx}")).max(1);
                    mat.id = unique_id;
                    ranges[range_idx].material_id = unique_id;
                }
                materials_by_id.insert(mat.id, mat);
            }
        }

        let used_ids: std::collections::BTreeSet<u64> =
            ranges.iter().map(|r| r.material_id).collect();
        let mats: Vec<MaterialRecord> = materials_by_id
            .into_values()
            .filter(|m| used_ids.contains(&m.id))
            .collect();
        Ok((mats, ranges, textures, any_normal_map))
    }
}

fn read_source_10d_materials(
    bytes: &[u8],
    mesh_index_count: u32,
) -> Option<(
    Vec<qualia_core_db::container_10d::MaterialRecord>,
    Vec<qualia_core_db::container_10d::SubmeshRange>,
)> {
    let (mat_count, range_count) =
        qualia_core_db::container_10d::material_container_counts(bytes).ok()?;
    if mat_count == 0 || range_count == 0 {
        return None;
    }
    let mut mats = vec![qualia_core_db::container_10d::MaterialRecord::legacy_default(); mat_count];
    let mut ranges = vec![
        qualia_core_db::container_10d::SubmeshRange {
            first_index: 0,
            index_count: 0,
            material_id: 0,
            semantic_id: 0,
        };
        range_count
    ];
    let (got_m, got_r) = qualia_core_db::container_10d::read_material_section_into(
        bytes,
        mesh_index_count,
        &mut mats,
        &mut ranges,
    )
    .ok()?;
    if got_m == mat_count && got_r == range_count {
        Some((mats, ranges))
    } else {
        None
    }
}

fn read_uv01_atlas(bytes: &[u8], nv: usize) -> Option<Vec<[f32; 2]>> {
    if nv == 0 {
        return None;
    }
    let mut uvs = vec![[0.0f32; 2]; nv];
    let n = qualia_core_db::container_10d::read_texture_coordinate_section_into(bytes, nv, &mut uvs)
        .ok()?;
    if n == nv {
        Some(uvs)
    } else {
        None
    }
}

fn decode_source_10d_vertex_colors(bytes: &[u8]) -> Option<(Vec<[f32; 3]>, Vec<[f32; 4]>)> {
    let header = Container10dHeader::parse(bytes).ok()?;
    let descs = parse_section_table(bytes, &header).ok()?;
    let ref_mesh = decode_10d_mesh(bytes).ok()?;
    for d in descs {
        if d.typ() == Some(SectionType::SurfaceReading) {
            let start = d.byte_offset as usize;
            let end = start.saturating_add(d.byte_length as usize);
            let slice = bytes.get(start..end)?;
            let cols = decode_surface_reading(slice)?;
            if cols.len() == ref_mesh.positions.len() && !cols.is_empty() {
                return Some((ref_mesh.positions, cols));
            }
        }
    }
    None
}

fn transfer_nearest_vertex_colors(
    target_positions: &[[f32; 3]],
    ref_positions: &[[f32; 3]],
    ref_colors: &[[f32; 4]],
) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(target_positions.len());
    for p in target_positions {
        let mut best_d2 = f32::INFINITY;
        let mut best_col = [0.65, 0.72, 0.68, 1.0];
        for (rp, rc) in ref_positions.iter().zip(ref_colors.iter()) {
            let dx = p[0] - rp[0];
            let dy = p[1] - rp[1];
            let dz = p[2] - rp[2];
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 < best_d2 {
                best_d2 = d2;
                best_col = *rc;
            }
        }
        out.push(best_col);
    }
    out
}
