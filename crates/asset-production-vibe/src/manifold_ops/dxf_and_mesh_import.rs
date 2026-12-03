//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::{collections::BTreeMap, sync::Arc};
use qualia_core_db::specialized_libs::computational_geometry::Point3;
use vibe::Value;
use crate::{Args, Artifact, AssetHost, fields, integer, record, required, text};

impl AssetHost<'_> {
    pub(super) fn manifold_import_mesh(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["input", "format"])?;
        let key = text(required(a, "input")?)?;
        let explicit_format = if let Some(f_val) = a.get("format") {
            let f = text(f_val)?;
            match f {
                "obj" | "stl" | "glb" => Some(f.to_string()),
                _ => return Err(format!("Unsupported format: {f}; expected 'obj', 'stl', or 'glb'")),
            }
        } else {
            None
        };

        let (bytes, key_ext) = {
            let res = self
                .inputs
                .iter()
                .find(|r| r.key == key)
                .ok_or_else(|| format!("Missing retained input: {key}"))?;
            let ext = std::path::Path::new(&res.key)
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase());
            (res.bytes.clone(), ext)
        };

        let n = bytes.len();
        self.charge(n * 4, n * 8)?;

        let hint = explicit_format.as_deref().or(key_ext.as_deref());
        if hint == Some("glb") || (hint.is_none() && bytes.starts_with(b"glTF")) {
            validate_imported_glb_features(&bytes)?;
        }
        if hint == Some("obj") {
            let source = std::str::from_utf8(&bytes).map_err(|_| "OBJ is not UTF-8")?;
            for line in source.lines() {
                let keyword = line.split_whitespace().next().unwrap_or("");
                if ["vt", "vn", "mtllib", "usemtl"].contains(&keyword) {
                    return Err(format!("OBJ {keyword} attributes cannot be preserved by this import route; use an attributed GLB"));
                }
            }
        }
        let imported = if hint == Some("glb") || (hint.is_none() && bytes.starts_with(b"glTF")) {
            qualia_core_db::render::assets::import_glb_static_scene(&bytes, 200_000, 400_000)
        } else {
            qualia_core_db::render::assets::import_asset_with_normals(&bytes, hint)
        }.map_err(|e| format!("Import mesh failed: {e}"))?;
        self.mesh_budget(imported.mesh.positions.len(), imported.mesh.triangles.len())?;
        // Keep the original streams associated with this immutable handle. Geometry-only
        // operations create new handles and cannot accidentally inherit stale attributes.
        let extra = imported.mesh.positions.len() * 12 + imported.mesh.triangles.len() * 12
            + imported.normals.as_ref().map_or(0, |v| v.len() * 12)
            + imported.tangents.as_ref().map_or(0, |v| v.len() * 16)
            + imported.texture_coordinates_0.as_ref().map_or(0, |v| v.len() * 8)
            + imported.texture_dependencies.iter().map(|d| d.bytes.len() + d.mime_type.len()).sum::<usize>()
            + imported.materials.len() * std::mem::size_of::<qualia_core_db::container_10d::MaterialRecord>()
            + imported.submeshes.len() * std::mem::size_of::<qualia_core_db::container_10d::SubmeshRange>();
        let mesh_handle = self.workspace.insert(Artifact::Mesh(imported.mesh.clone()), self.limits)?;
        let total = self.workspace.bytes.checked_add(extra).ok_or("Workspace size overflow")?;
        if extra > self.limits.resource_bytes || total > self.limits.total_resource_bytes {
            return Err("Imported attributes exceed workspace byte budget".into());
        }
        let index = integer(required(record(&mesh_handle)?, "handle")?, "handle")?;
        self.workspace.imported[index] = Some(Arc::new(imported));
        self.workspace.bytes = total;
        Ok(mesh_handle)
    }

    pub(super) fn manifold_project_dxf(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["profile", "mesh", "layer", "dxf", "input"])?;
        let layer = match a.get("layer") {
            Some(v) => text(v)?,
            None => "0",
        };

        if a.get("mesh").is_none() && a.get("profile").is_none() {
            if let Some(dxf_val) = a.get("dxf").or_else(|| a.get("input")) {
                return self.manifold_parse_dxf(dxf_val);
            }
        }

        let profile_opt = if let Some(pv) = a.get("profile") {
            let Artifact::Profile(pts) = self.workspace.get(pv)? else {
                return Err("Expected profile handle for 'profile'".into());
            };
            Some(pts.clone())
        } else {
            None
        };

        let mesh_opt = if let Some(mv) = a.get("mesh") {
            let Artifact::Mesh(m) = self.workspace.get(mv)? else {
                return Err("Expected mesh handle for 'mesh'".into());
            };
            Some(m.clone())
        } else {
            None
        };

        if profile_opt.is_none() && mesh_opt.is_none() {
            return Err("project_dxf requires at least one of 'profile' or 'mesh'".into());
        }

        let n_profile = profile_opt.as_ref().map(|p| p.len()).unwrap_or(0);
        let n_mesh = mesh_opt.as_ref().map(|m| m.triangles.len()).unwrap_or(0);
        let total_entities = n_profile + n_mesh;
        self.charge(total_entities * 10 + 1024, total_entities * 256 + 4096)?;

        use std::fmt::Write;
        let mut dxf = String::with_capacity(total_entities * 128 + 256);
        dxf.push_str("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");

        if let Some(profile) = profile_opt {
            dxf.push_str("0\nLWPOLYLINE\n8\n");
            dxf.push_str(layer);
            dxf.push_str("\n90\n");
            let _ = write!(&mut dxf, "{}\n", profile.len());
            dxf.push_str("70\n1\n");
            for p in &profile {
                dxf.push_str("10\n");
                let _ = write!(&mut dxf, "{}\n", p[0]);
                dxf.push_str("20\n");
                let _ = write!(&mut dxf, "{}\n", p[1]);
            }
        }

        if let Some(mesh) = mesh_opt {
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

                dxf.push_str("0\n3DFACE\n8\n");
                dxf.push_str(layer);
                dxf.push('\n');

                dxf.push_str("10\n");
                let _ = write!(&mut dxf, "{}\n", p0[0]);
                dxf.push_str("20\n");
                let _ = write!(&mut dxf, "{}\n", p0[1]);
                dxf.push_str("30\n");
                let _ = write!(&mut dxf, "{}\n", p0[2]);

                dxf.push_str("11\n");
                let _ = write!(&mut dxf, "{}\n", p1[0]);
                dxf.push_str("21\n");
                let _ = write!(&mut dxf, "{}\n", p1[1]);
                dxf.push_str("31\n");
                let _ = write!(&mut dxf, "{}\n", p1[2]);

                dxf.push_str("12\n");
                let _ = write!(&mut dxf, "{}\n", p2[0]);
                dxf.push_str("22\n");
                let _ = write!(&mut dxf, "{}\n", p2[1]);
                dxf.push_str("32\n");
                let _ = write!(&mut dxf, "{}\n", p2[2]);

                // AutoCAD 3DFACE repeats vertex 3 as vertex 4 for triangles
                dxf.push_str("13\n");
                let _ = write!(&mut dxf, "{}\n", p2[0]);
                dxf.push_str("23\n");
                let _ = write!(&mut dxf, "{}\n", p2[1]);
                dxf.push_str("33\n");
                let _ = write!(&mut dxf, "{}\n", p2[2]);
                dxf.push('\n');
            }
        }

        dxf.push_str("0\nENDSEC\n0\nEOF\n");
        self.encode("dxf", dxf.into_bytes())
    }

    fn manifold_parse_dxf(&mut self, dxf_val: &Value) -> Result<Value, String> {
        let resource = self.workspace.encoded(dxf_val)?;
        if resource.kind != "dxf" {
            return Err("Expected encoded 'dxf' resource handle".into());
        }
        let parsed = parse_ascii_dxf(&resource.bytes)?;
        self.charge(
            parsed.positions.len() * 8 + parsed.profile.len() * 4 + 256,
            parsed.positions.len() * 48 + parsed.triangles.len() * 12 + 1024,
        )?;

        let mut out = BTreeMap::new();
        out.insert(
            "lwpolyline_count".into(),
            Value::U64(parsed.lwpolyline_count as u64),
        );
        out.insert("face_count".into(), Value::U64(parsed.triangles.len() as u64));
        if !parsed.profile.is_empty() {
            out.insert("profile".into(), self.store_profile(parsed.profile)?);
        }
        if !parsed.positions.is_empty() && !parsed.triangles.is_empty() {
            let vertices: Vec<Point3> = parsed
                .positions
                .iter()
                .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                .collect();
            out.insert("mesh".into(), self.store_mesh(vertices, parsed.triangles)?);
        }
        Ok(Value::Record(out))
    }
}

// The underlying importer deliberately exposes a static triangle subset. Reject source
// features outside that subset instead of presenting a lossy import as faithful.
pub(super) fn validate_imported_glb_features(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 20 || &bytes[..4] != b"glTF" { return Err("Invalid GLB header".into()); }
    if u32::from_le_bytes(bytes[4..8].try_into().unwrap()) != 2
        || u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize != bytes.len() {
        return Err("GLB requires version 2 and an exact declared length".into());
    }
    let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let end = 20usize.checked_add(len).ok_or("GLB JSON length overflow")?;
    if end > bytes.len() || &bytes[16..20] != b"JSON" { return Err("Invalid GLB JSON chunk".into()); }
    // The native importer selects the last JSON chunk. Refuse duplicates so its
    // interpreted document is exactly the document whose capabilities we validate.
    let mut offset = end;
    while offset < bytes.len() {
        if bytes.len() - offset < 8 { return Err("Truncated GLB chunk".into()); }
        let size = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        if &bytes[offset + 4..offset + 8] == b"JSON" { return Err("GLB must contain exactly one JSON chunk".into()); }
        offset = offset.checked_add(8).and_then(|v| v.checked_add(size)).ok_or("GLB chunk length overflow")?;
        if offset > bytes.len() { return Err("Truncated GLB chunk".into()); }
    }
    let json: serde_json::Value = serde_json::from_slice(&bytes[20..end]).map_err(|e| format!("GLB JSON: {e}"))?;
    let supported = ["KHR_texture_transform", "KHR_texture_basisu", "EXT_texture_webp"];
    for declaration in ["extensionsUsed", "extensionsRequired"] {
        if let Some(value) = json.get(declaration) {
            for entry in value.as_array().ok_or_else(|| format!("GLB {declaration} must be an array"))? {
                let name = entry.as_str().ok_or("GLB extension names must be strings")?;
                if !supported.contains(&name) {
                    return Err(format!("GLB extension {name} cannot be preserved by static mesh import"));
                }
            }
        }
    }
    validate_imported_glb_extensions(&json, "$")?;
    for key in ["skins", "animations"] {
        if json[key].as_array().is_some_and(|v| !v.is_empty()) {
            return Err(format!("GLB {key} cannot be preserved by static mesh import"));
        }
    }
    for mesh in json["meshes"].as_array().into_iter().flatten() {
        for prim in mesh["primitives"].as_array().into_iter().flatten() {
            if prim["mode"].as_u64().unwrap_or(4) != 4 || prim.get("targets").is_some() {
                return Err("GLB non-triangle primitives or morph targets cannot be preserved by static mesh import".into());
            }
            if let Some(attributes) = prim["attributes"].as_object() {
                for key in attributes.keys() {
                    if !["POSITION", "NORMAL", "TANGENT", "TEXCOORD_0"].contains(&key.as_str()) {
                        return Err(format!("GLB attribute {key} cannot be preserved by static mesh import"));
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_imported_glb_extensions(value: &serde_json::Value, path: &str) -> Result<(), String> {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(extensions) = object.get("extensions") {
                for (name, data) in extensions.as_object().ok_or("GLB extensions must be an object")? {
                    let allowed = match name.as_str() {
                        "KHR_texture_basisu" | "EXT_texture_webp" => path == "$.textures[]",
                        "KHR_texture_transform" => [
                            "$.materials[].pbrMetallicRoughness.baseColorTexture",
                            "$.materials[].pbrMetallicRoughness.metallicRoughnessTexture",
                            "$.materials[].normalTexture", "$.materials[].occlusionTexture",
                            "$.materials[].emissiveTexture",
                        ].contains(&path),
                        _ => false,
                    };
                    if !allowed || !data.is_object() {
                        return Err(format!("GLB extension {name} at {path} cannot be preserved by static mesh import"));
                    }
                }
            }
            for (key, child) in object {
                // extras is application metadata, not part of glTF capability dispatch.
                if key != "extras" { validate_imported_glb_extensions(child, &format!("{path}.{key}"))?; }
            }
        }
        serde_json::Value::Array(array) => {
            for child in array { validate_imported_glb_extensions(child, &format!("{path}[]"))?; }
        }
        _ => {}
    }
    Ok(())
}

struct ParsedDxf {
    profile: Vec<[f64; 2]>,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    lwpolyline_count: usize,
}

fn parse_ascii_dxf(bytes: &[u8]) -> Result<ParsedDxf, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "DXF is not valid UTF-8")?;
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() < 4 {
        return Err("DXF payload too short".into());
    }
    let mut weld: BTreeMap<(i64, i64, i64), u32> = BTreeMap::new();
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    let mut profile: Vec<[f64; 2]> = Vec::new();
    let mut lwpolyline_count = 0usize;

    let weld_vertex = |weld: &mut BTreeMap<(i64, i64, i64), u32>,
                       positions: &mut Vec<[f32; 3]>,
                       p: [f32; 3]|
     -> u32 {
        let key = (
            (p[0] as f64 * 1e5).round() as i64,
            (p[1] as f64 * 1e5).round() as i64,
            (p[2] as f64 * 1e5).round() as i64,
        );
        if let Some(&idx) = weld.get(&key) {
            idx
        } else {
            let idx = positions.len() as u32;
            weld.insert(key, idx);
            positions.push(p);
            idx
        }
    };

    let mut i = 0usize;
    let mut entity = "";
    let mut face = [[0.0f32; 3]; 4];
    let mut poly: Vec<[f64; 2]> = Vec::new();
    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut z = 0.0f64;
    while i + 1 < lines.len() {
        let code: i32 = lines[i].parse().unwrap_or(i32::MIN);
        let val = lines[i + 1];
        i += 2;
        if code == i32::MIN {
            continue;
        }
        match code {
            0 => {
                if entity == "3DFACE" {
                    let i0 = weld_vertex(&mut weld, &mut positions, face[0]);
                    let i1 = weld_vertex(&mut weld, &mut positions, face[1]);
                    let i2 = weld_vertex(&mut weld, &mut positions, face[2]);
                    let i3 = weld_vertex(&mut weld, &mut positions, face[3]);
                    if i0 != i1 && i1 != i2 && i2 != i0 {
                        triangles.push([i0, i1, i2]);
                    }
                    if i3 != i2 && i3 != i0 && i0 != i2 {
                        triangles.push([i0, i2, i3]);
                    }
                    face = [[0.0; 3]; 4];
                }
                if entity == "LWPOLYLINE" && !poly.is_empty() {
                    if profile.is_empty() {
                        profile = poly.clone();
                    }
                    lwpolyline_count += 1;
                    poly.clear();
                }
                entity = val;
            }
            10 => x = val.parse().unwrap_or(0.0),
            20 => {
                y = val.parse().unwrap_or(0.0);
                if entity == "LWPOLYLINE" {
                    poly.push([x, y]);
                }
            }
            30 => z = val.parse().unwrap_or(0.0),
            11 | 12 | 13 | 21 | 22 | 23 | 31 | 32 | 33 => {
                let n = val.parse().unwrap_or(0.0) as f32;
                match code {
                    11 => face[1][0] = n,
                    21 => face[1][1] = n,
                    31 => face[1][2] = n,
                    12 => face[2][0] = n,
                    22 => face[2][1] = n,
                    32 => face[2][2] = n,
                    13 => face[3][0] = n,
                    23 => face[3][1] = n,
                    33 => face[3][2] = n,
                    _ => {}
                }
            }
            _ => {}
        }
        if entity == "3DFACE" {
            match code {
                10 => face[0][0] = x as f32,
                20 => face[0][1] = y as f32,
                30 => face[0][2] = z as f32,
                _ => {}
            }
        }
    }
    if entity == "3DFACE" {
        let i0 = weld_vertex(&mut weld, &mut positions, face[0]);
        let i1 = weld_vertex(&mut weld, &mut positions, face[1]);
        let i2 = weld_vertex(&mut weld, &mut positions, face[2]);
        let i3 = weld_vertex(&mut weld, &mut positions, face[3]);
        if i0 != i1 && i1 != i2 && i2 != i0 {
            triangles.push([i0, i1, i2]);
        }
        if i3 != i2 && i3 != i0 && i0 != i2 {
            triangles.push([i0, i2, i3]);
        }
    }
    if entity == "LWPOLYLINE" && !poly.is_empty() {
        if profile.is_empty() {
            profile = poly;
        }
        lwpolyline_count += 1;
    }
    if positions.is_empty() && profile.is_empty() {
        return Err("DXF contained no LWPOLYLINE or 3DFACE entities".into());
    }
    Ok(ParsedDxf {
        profile,
        positions,
        triangles,
        lwpolyline_count,
    })
}
