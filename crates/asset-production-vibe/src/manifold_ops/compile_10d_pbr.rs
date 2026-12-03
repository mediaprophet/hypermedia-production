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
use crate::{Args, Artifact, AssetHost, boolean, fields, integer, list, number, record, required, vector};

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
                "topology",
                "spatial_index",
                "camera_position",
                "camera_target",
                "camera_up",
                "camera_fov",
                "camera_near",
            ],
        )?;
        let topology = boolean(a, "topology", true)?;
        let spatial_index = boolean(a, "spatial_index", true)?;

        let mesh = {
            let Artifact::Mesh(m) = self.workspace.get(required(a, "mesh")?)? else {
                return Err("Expected mesh handle for 'mesh'".into());
            };
            m.clone()
        };
        let mesh_index = integer(required(record(required(a, "mesh")?)?, "handle")?, "handle")?;
        let imported = self.workspace.imported.get(mesh_index).and_then(|v| v.clone());
        let binding_requested = ["bsdf_graph", "colour_map", "normal_map", "orm_map"].iter().any(|key| a.contains_key(*key));
        if binding_requested && imported.as_ref().is_some_and(|v| !v.materials.is_empty()) {
            return Err("Explicit material binding cannot replace imported material assignments".into());
        }
        let mut authored_material = if binding_requested {
            Some(qualia_core_db::container_10d::MaterialRecord::legacy_default())
        } else { None };
        if let Some(graph) = a.get("bsdf_graph") {
            let resource = self.workspace.encoded(graph)?;
            if resource.kind != "json" { return Err("bsdf_graph must be the encoded JSON graph handle".into()); }
            let graph: serde_json::Value = serde_json::from_slice(&resource.bytes).map_err(|e| format!("Invalid BSDF graph: {e}"))?;
            if graph["schema"] != "cycles.bsdf.closure/v2" || graph["closure"] != "principled_v2" {
                return Err("Only principled_v2 graphs can bind to MAT1".into());
            }
            if graph["coat_weight"].as_f64() != Some(0.0) || graph["thin_film_nm"].as_f64() != Some(0.0) || graph["ior"].as_f64() != Some(1.5) {
                return Err("MAT1 binding requires coat_weight=0, thin_film_nm=0 and ior=1.5".into());
            }
            let color = graph["base_color"].as_array().filter(|v| v.len() == 3).ok_or("Invalid BSDF base_color")?;
            let mat = authored_material.as_mut().unwrap();
            for (i, c) in color.iter().enumerate() {
                let value = c.as_f64().filter(|v| (0.0..=1.0).contains(v)).ok_or("Invalid BSDF base_color")?;
                mat.base_color[i] = value as f32;
            }
            mat.roughness = graph["roughness"].as_f64().filter(|v| (0.0..=1.0).contains(v)).ok_or("Invalid BSDF roughness")? as f32;
            mat.metallic = graph["metallic"].as_f64().filter(|v| (0.0..=1.0).contains(v)).ok_or("Invalid BSDF metallic")? as f32;
        }
        let mut authored_textures = Vec::new();
        for key in ["colour_map", "normal_map", "orm_map"] {
            if let Some(handle) = a.get(key) {
                use sha2::{Digest, Sha256};
                let resource = self.workspace.encoded(handle)?;
                if resource.kind != "png" || !resource.bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                    return Err(format!("{key} requires an encoded PNG handle"));
                }
                let decoder = png::Decoder::new_with_limits(std::io::Cursor::new(&resource.bytes), png::Limits { bytes: self.limits.total_resource_bytes });
                let mut reader = decoder.read_info().map_err(|e| format!("Invalid {key} PNG: {e}"))?;
                if reader.info().animation_control.is_some() { return Err(format!("{key} cannot be animated")); }
                let size = reader.output_buffer_size().ok_or("Texture PNG size overflow")?;
                if size > self.limits.resource_bytes { return Err(format!("{key} decoded PNG exceeds resource budget")); }
                let mut pixels = vec![0; size];
                reader.next_frame(&mut pixels).map_err(|e| format!("Invalid {key} PNG: {e}"))?;
                let digest: [u8; 32] = Sha256::digest(&resource.bytes).into();
                let mat = authored_material.as_mut().unwrap();
                match key {
                    "colour_map" => mat.base_color_texture = digest,
                    "normal_map" => mat.normal_texture = digest,
                    _ => { mat.metallic_roughness_texture = digest; mat.occlusion_texture = digest; }
                }
                authored_textures.push(Value::Record(BTreeMap::from([
                    ("digest".into(), Value::String(digest.iter().map(|b| format!("{b:02x}")).collect())),
                    ("mime_type".into(), Value::String("image/png".into())),
                    ("resource".into(), handle.clone()),
                ])));
            }
        }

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
        if a.contains_key("normal_map") && tangents.is_none() {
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
        let sealed = if let Some(mat) = authored_material {
            let range = qualia_core_db::container_10d::SubmeshRange {
                first_index: 0,
                index_count: (mesh.triangles.len() * 3) as u32,
                material_id: mat.id,
                semantic_id: entity_hash,
            };
            qualia_core_db::container_10d::attach_material_section(&sealed, &[mat], &[range], (mesh.triangles.len() * 3) as u32)
                .map_err(|e| format!("Material attachment failed: {e:?}"))?
        } else if let Some(data) = imported.as_ref().filter(|v| !v.materials.is_empty()) {
            let mut ranges = data.submeshes.clone();
            for range in &mut ranges {
                if range.semantic_id == 0 {
                    range.semantic_id = entity_hash;
                }
            }
            qualia_core_db::container_10d::attach_material_section(&sealed, &data.materials, &ranges, (mesh.triangles.len() * 3) as u32)
                .map_err(|e| format!("Imported material attachment failed: {e:?}"))?
        } else { sealed };
        let centroid = mesh.centroid();
        let sealed = qualia_core_db::render::compile_10d::upgrade_legacy_10d_to_holographic_v2(
            &sealed,
            &entity_iri,
            1,
            [0.0, 3.0, 2.0, centroid[0], centroid[1], centroid[2], 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("10D PBR semantic sealing: {e:?}"))?;
        let mut result = self.encode("10d", sealed)?;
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
        Ok(result)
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
