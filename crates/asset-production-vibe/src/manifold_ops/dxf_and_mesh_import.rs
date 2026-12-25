//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::{collections::BTreeMap, sync::Arc};
use qualia_core_db::{
    container_10d::{
        self as ten, MaterialRecord, OpacityMode, SectionType, SubmeshRange,
        SymbolicRdfCborLdPayload, TypedFieldRecord, TypedPayloadResolver,
        FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_INSTANCE_BATCH, FIELD_KIND_INSTANCE_OVERRIDES,
        FIELD_KIND_SYMBOLIC_RDF_CBOR_LD, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
        MAX_INSTANCE_SSM_COEFFS,
        skeletal_container::{ContainerSkeletalSection, read_skeletal_section_payload},
        skeletal_section::SKL2_NONE_INDEX,
    },
    etalon_render::{
        skeletal::{Motor, SkinWeight},
        surface_frames::tangents_from_uvs_into,
    },
    q_hash,
    render::assets::TextureDependency,
    specialized_libs::computational_geometry::Point3,
};
use sha2::{Digest, Sha256};
use vibe::Value;
use crate::{Args, Artifact, AssetHost, TypedArtifact, boolean, fields, integer, record, required, text};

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

// ─────────────────────────────────────────────────────────────────────────────
// Binary glTF 2.0 (.glb) Exporter (`AREF`/`INST`, MikkT Tangents, `SKL2`, `CBLD`)
// ─────────────────────────────────────────────────────────────────────────────

const GLB_MAGIC_BYTES: [u8; 4] = *b"glTF";
const GLB_CHUNK_JSON_BYTES: [u8; 4] = *b"JSON";
const GLB_CHUNK_BIN_BYTES: [u8; 4] = *b"BIN\0";

#[derive(Clone)]
struct GlbProvenanceMeta {
    licence: String,
    source_media_type: String,
    timestamp_epoch_s: u64,
    source_digest: u32,
    has_vc: bool,
    version_hash_hex: String,
}

#[derive(Clone)]
enum GlbRigSource {
    Skl1 {
        joints: Vec<qualia_core_db::etalon_render::skeletal::Joint>,
        joint_ids: Vec<u64>,
        skin: Vec<SkinWeight>,
    },
    Skl2 {
        payload: ten::skeletal_section::SkeletalSectionPayload,
        skin: Vec<SkinWeight>,
    },
}

#[derive(Clone)]
struct GlbMeshSpec {
    name: String,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    normals: Option<Vec<[f32; 3]>>,
    tangents: Option<Vec<[f32; 4]>>,
    uv0: Option<Vec<[f32; 2]>>,
    materials: Vec<MaterialRecord>,
    submeshes: Vec<SubmeshRange>,
    textures: Vec<TextureDependency>,
    rig: Option<GlbRigSource>,
    cbld: Vec<SymbolicRdfCborLdPayload>,
    provenance: Option<GlbProvenanceMeta>,
    identity_extras: Option<serde_json::Value>,
}

struct GlbInstanceNode {
    name: String,
    mesh_idx: usize,
    translation: [f32; 3],
    rotation_xyzw: [f32; 4],
    scale: [f32; 3],
    extras: Option<serde_json::Value>,
}

impl AssetHost<'_> {
    /// Exports a `.10d` container (Mode-A leaf or Mode-B `AREF`/`INST`/`IOVR` assembly) or
    /// workspace mesh handle into a strict Khronos binary glTF 2.0 (`.glb`) asset preserving
    /// node instancing, orthogonal normals/MikkTSpace-aligned tangents, `SKL1`/`SKL2` skinning,
    /// `MAT1..MAT4` PBR materials, and `CBLD` / `ProvenanceSidecar` metadata in `extras`.
    pub(crate) fn export_gltf_glb_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "source",
                "source_10d",
                "mesh",
                "archetypes",
                "scene_name",
                "include_tangents",
                "include_cbld_extras",
            ],
        )?;
        let scene_name = match args.get("scene_name") {
            Some(v) => text(v)?.to_string(),
            None => "QualiaScene".to_string(),
        };
        let include_tangents = boolean(args, "include_tangents", true)?;
        let include_cbld_extras = boolean(args, "include_cbld_extras", true)?;

        let (meshes, nodes, root_extras) =
            match (args.get("source").or_else(|| args.get("source_10d")), args.get("mesh")) {
                (Some(src_val), None) => {
                    let bytes = resolve_10d_bytes(self, src_val)?;
                    self.extract_glb_scene_from_10d(&bytes, args.get("archetypes"), &scene_name)?
                }
                (None, Some(mesh_val)) => {
                    let spec = self.extract_glb_mesh_from_handle(mesh_val, &scene_name)?;
                    let node = GlbInstanceNode {
                        name: spec.name.clone(),
                        mesh_idx: 0,
                        translation: [0.0, 0.0, 0.0],
                        rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
                        scale: [1.0, 1.0, 1.0],
                        extras: None,
                    };
                    (vec![spec], vec![node], None)
                }
                _ => {
                    return Err(
                        "export_gltf_glb_10d requires exactly one of 'source' / 'source_10d' or 'mesh'"
                            .into(),
                    )
                }
            };

        let total_verts: usize = meshes.iter().map(|m| m.positions.len()).sum();
        let total_tris: usize = meshes.iter().map(|m| m.triangles.len()).sum();
        if total_verts > 200_000 || total_tris > 400_000 {
            return Err("GLB export exceeds 200k vertex / 400k triangle production budget".into());
        }
        self.charge(
            total_verts * 32 + total_tris * 16 + nodes.len() * 64 + 4096,
            total_verts * 128 + total_tris * 32 + 16384,
        )?;

        let stats = build_glb_binary(
            &scene_name,
            &meshes,
            &nodes,
            root_extras,
            include_tangents,
            include_cbld_extras,
        )?;

        let digest = format!("{:x}", Sha256::digest(&stats.glb_bytes));
        let asset_iri = format!("urn:qualia:export:glb:sha256:{digest}");
        let mut graph =
            crate::qualia_symbolic_and_network_ops::ReceiptGraph::new("urn:qualia:gltf-glb:v2");
        graph.fact(
            &asset_iri,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            "https://qualiadb.org/ontology/interchange#GltfBinaryExport",
        )?;
        for m in &meshes {
            for payload in &m.cbld {
                if !payload.context_iri.is_empty() {
                    graph.fact(
                        &asset_iri,
                        "https://qualiadb.org/ontology/interchange#preservesCbldContext",
                        &payload.context_iri,
                    )?;
                }
            }
        }
        let receipt = graph.seal(self.limits.resource_bytes.min(4 * 1024 * 1024))?;
        let asset = self.admit_encoded("glb", stats.glb_bytes)?;
        let receipt_handle = self.admit_encoded("q42", receipt)?;
        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("receipt".into(), receipt_handle),
            ("glb_sha256".into(), Value::String(digest)),
            ("mesh_count".into(), Value::U64(stats.mesh_count as u64)),
            ("node_count".into(), Value::U64(stats.node_count as u64)),
            ("skin_count".into(), Value::U64(stats.skin_count as u64)),
            (
                "material_count".into(),
                Value::U64(stats.material_count as u64),
            ),
            (
                "cbld_triple_count".into(),
                Value::U64(stats.cbld_triple_count as u64),
            ),
        ])))
    }

    fn extract_glb_mesh_from_handle(
        &self,
        handle: &Value,
        default_name: &str,
    ) -> Result<GlbMeshSpec, String> {
        if let Ok(TypedArtifact::AttributedMesh(am)) = self.workspace.typed(handle) {
            let s = &am.surface;
            return Ok(GlbMeshSpec {
                name: default_name.to_string(),
                positions: s.mesh.positions.clone(),
                triangles: s.mesh.triangles.clone(),
                normals: s.normals.clone(),
                tangents: s.tangents.clone(),
                uv0: s.texture_coordinates_0.clone(),
                materials: s.materials.clone(),
                submeshes: s.submeshes.clone(),
                textures: s.texture_dependencies.clone(),
                rig: None,
                cbld: Vec::new(),
                provenance: None,
                identity_extras: None,
            });
        }
        if let Ok(Artifact::Mesh(m)) = self.workspace.get(handle) {
            let idx = integer(required(record(handle)?, "handle")?, "handle")?;
            if let Some(Some(imported)) = self.workspace.imported.get(idx) {
                return Ok(GlbMeshSpec {
                    name: default_name.to_string(),
                    positions: imported.mesh.positions.clone(),
                    triangles: imported.mesh.triangles.clone(),
                    normals: imported.normals.clone(),
                    tangents: imported.tangents.clone(),
                    uv0: imported.texture_coordinates_0.clone(),
                    materials: imported.materials.clone(),
                    submeshes: imported.submeshes.clone(),
                    textures: imported.texture_dependencies.clone(),
                    rig: None,
                    cbld: Vec::new(),
                    provenance: None,
                    identity_extras: None,
                });
            }
            return Ok(GlbMeshSpec {
                name: default_name.to_string(),
                positions: m.positions.clone(),
                triangles: m.triangles.clone(),
                normals: None,
                tangents: None,
                uv0: None,
                materials: Vec::new(),
                submeshes: Vec::new(),
                textures: Vec::new(),
                rig: None,
                cbld: Vec::new(),
                provenance: None,
                identity_extras: None,
            });
        }
        Err("Expected attributed_mesh or mesh handle for GLB export".into())
    }

    fn extract_glb_scene_from_10d(
        &self,
        bytes: &[u8],
        archetypes_val: Option<&Value>,
        scene_name: &str,
    ) -> Result<(Vec<GlbMeshSpec>, Vec<GlbInstanceNode>, Option<serde_json::Value>), String> {
        ten::integrity::check_whole_file_crc32c(bytes)
            .map_err(|e| format!("Invalid .10d checksum: {e}"))?;
        let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let mut records = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
        let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut records)
            .map_err(|e| format!("Invalid .10d manifest/sections: {e}"))?;

        let root_cbld = extract_cbld_payloads(&view)?;
        let root_prov = extract_provenance_meta(&view);
        let root_identity = identity_to_json(view.identity());
        let arefs: Vec<_> = view
            .payloads_of_kind(FIELD_KIND_ARCHETYPE_REF)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let inst_batches: Vec<_> = view
            .payloads_of_kind(FIELD_KIND_INSTANCE_BATCH)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        // Mode-A standalone or leaf `.10d` (or `.10d` with QuantizedMesh directly and no AREF instances).
        if arefs.is_empty() && view.section_payload(SectionType::QuantizedMesh).is_some() {
            let mut spec = decode_10d_to_glb_mesh_spec(bytes, scene_name)?;
            spec.cbld = root_cbld;
            spec.provenance = root_prov;
            spec.identity_extras = root_identity;
            let node = GlbInstanceNode {
                name: scene_name.to_string(),
                mesh_idx: 0,
                translation: [0.0, 0.0, 0.0],
                rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0, 1.0, 1.0],
                extras: None,
            };
            return Ok((vec![spec], vec![node], None));
        }

        if arefs.is_empty() {
            return Err(
                "10D GLB export requires either QuantizedMesh (Mode-A) or AREF records (Mode-B)"
                    .into(),
            );
        }

        // Mode-B AREF / INST / IOVR instanced scene assembly.
        let mut by_digest: BTreeMap<[u8; 32], usize> = BTreeMap::new();
        let mut by_entity_id: BTreeMap<[u8; 16], usize> = BTreeMap::new();
        let mut by_key_hash: BTreeMap<u64, usize> = BTreeMap::new();
        let mut meshes: Vec<GlbMeshSpec> = Vec::new();

        let mut register_10d = |arch_bytes: &[u8], key_label: Option<&str>| -> Result<(), String> {
            let sha: [u8; 32] = Sha256::digest(arch_bytes).into();
            let b3: [u8; 32] = *blake3::hash(arch_bytes).as_bytes();
            let spec_name = key_label
                .filter(|k| !k.is_empty())
                .map(|k| k.to_string())
                .unwrap_or_else(|| format!("Archetype_{}", meshes.len()));
            let spec = decode_10d_to_glb_mesh_spec(arch_bytes, &spec_name)?;
            let idx = meshes.len();
            let mut sc = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
            let mut rd = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
            if let Ok(av) = TypedPayloadResolver::new(arch_bytes, &[], &mut sc, &mut rd) {
                if let Some(id) = av.identity() {
                    by_entity_id.insert(id.entity_id.0, idx);
                }
            }
            by_digest.insert(sha, idx);
            by_digest.insert(b3, idx);
            if let Some(k) = key_label {
                if !k.is_empty() {
                    by_key_hash.insert(q_hash(k), idx);
                    if let Some(d) = decode_hex32_str(k) {
                        by_digest.insert(d, idx);
                    }
                }
            }
            meshes.push(spec);
            Ok(())
        };

        for res in self.inputs {
            if res.kind == "10d" {
                let _ = register_10d(&res.bytes, Some(&res.key));
            }
        }
        if let Some(arch_val) = archetypes_val {
            match arch_val {
                Value::Record(map) => {
                    for (k, v) in map {
                        let arch_bytes = resolve_10d_bytes(self, v)?;
                        register_10d(&arch_bytes, Some(k))?;
                    }
                }
                Value::List(items) => {
                    for v in items {
                        let arch_bytes = resolve_10d_bytes(self, v)?;
                        let label = self
                            .workspace
                            .encoded(v)
                            .ok()
                            .and_then(|r| (!r.key.is_empty()).then_some(r.key.as_str()));
                        register_10d(&arch_bytes, label)?;
                    }
                }
                _ => return Err("archetypes must be a record or list of .10d handles".into()),
            }
        }

        let mut inst_records: Vec<ten::InstanceBatchRecord> = Vec::new();
        for batch_payload in inst_batches {
            let count = if batch_payload.bytes.len() >= ten::INSTANCE_BATCH_HEADER_SIZE {
                let n = u32::from_le_bytes(batch_payload.bytes[8..12].try_into().unwrap()) as usize;
                n.min(8192)
            } else {
                0
            };
            let mut buf = vec![ten::InstanceBatchRecord::default(); count];
            let (_, n) = ten::decode_instance_batch_into(batch_payload.bytes, &mut buf)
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
        let mut nodes = Vec::with_capacity(slot_count);

        for slot in 0..slot_count {
            let aref_payload = &arefs[slot.min(arefs.len() - 1)];
            let aref = ten::decode_archetype_ref_record(aref_payload.bytes)
                .map_err(|e| format!("Invalid AREF at slot {slot}: {e:?}"))?;
            let mesh_idx = by_digest
                .get(&aref.archetype_digest)
                .copied()
                .or_else(|| by_entity_id.get(&aref.archetype_entity_id).copied())
                .or_else(|| by_key_hash.get(&aref.subresource_key_hash).copied())
                .or_else(|| by_key_hash.get(&aref.taxon_or_class_iri_hash).copied())
                .or_else(|| (slot < meshes.len()).then_some(slot))
                .or_else(|| (meshes.len() == 1).then_some(0))
                .ok_or_else(|| format!("Unresolved AREF archetype at slot {slot}"))?;

            let node_offset = if let Some(np) = node_payload {
                ten::read_node(np, slot)
                    .map(|t| [t.x, t.y, t.z])
                    .unwrap_or([0.0; 3])
            } else {
                [0.0; 3]
            };

            let (rot_wxyz, local_t, scale, inst_extra) = if slot < iovr_count {
                if let Some(bound) = view
                    .instance_override_into(slot, &mut coeff_scratch)
                    .map_err(|e| e.to_string())?
                {
                    let m = decode_pga_motor_to_f64(bound.header.local_pga_motor);
                    let (rw, tr) = m.to_rotation_translation();
                    let s = bound.header.uniform_scale;
                    let ex = serde_json::json!({
                        "age_days": bound.header.age_days,
                        "uniform_scale": s,
                        "ssm_coeff_count": bound.coefficient_count,
                    });
                    (rw, [tr[0] as f32, tr[1] as f32, tr[2] as f32], [s, s, s], Some(ex))
                } else {
                    ([1.0, 0.0, 0.0, 0.0], [0.0; 3], [1.0; 3], None)
                }
            } else if let Some(inst) = inst_records.get(slot) {
                let rw = inst.pga_rotor.map(f64::from);
                let s = inst.uniform_scale;
                let ex = serde_json::json!({
                    "entity_id_hash": format!("{:#018x}", inst.entity_id_hash),
                    "proc_seed": inst.proc_seed,
                    "age_days": inst.age_days,
                    "stage": inst.stage,
                    "material_variant": inst.material_variant,
                    "energy_permill": inst.energy_permill,
                    "damage_permill": inst.damage_permill,
                    "hydration_permill": inst.hydration_permill,
                    "wear_permill": inst.wear_permill,
                });
                (rw, [0.0; 3], [s, s, s], Some(ex))
            } else {
                ([1.0, 0.0, 0.0, 0.0], [0.0; 3], [1.0; 3], None)
            };

            let qlen = (rot_wxyz[0] * rot_wxyz[0]
                + rot_wxyz[1] * rot_wxyz[1]
                + rot_wxyz[2] * rot_wxyz[2]
                + rot_wxyz[3] * rot_wxyz[3])
                .sqrt()
                .max(1e-12);
            let rotation_xyzw = [
                (rot_wxyz[1] / qlen) as f32,
                (rot_wxyz[2] / qlen) as f32,
                (rot_wxyz[3] / qlen) as f32,
                (rot_wxyz[0] / qlen) as f32,
            ];
            let translation = [
                node_offset[0] + local_t[0],
                node_offset[1] + local_t[1],
                node_offset[2] + local_t[2],
            ];
            let node_name = inst_records
                .get(slot)
                .map(|r| format!("Instance_{slot}_{:#018x}", r.entity_id_hash))
                .unwrap_or_else(|| format!("ArchetypeInstance_{slot}"));
            let combined_extras = serde_json::json!({
                "qualia": {
                    "aref_digest": bytes_to_hex(&aref.archetype_digest),
                    "taxon_or_class_iri_hash": format!("{:#018x}", aref.taxon_or_class_iri_hash),
                    "instance": inst_extra,
                }
            });
            nodes.push(GlbInstanceNode {
                name: node_name,
                mesh_idx,
                translation,
                rotation_xyzw,
                scale,
                extras: Some(combined_extras),
            });
        }

        let root_extras = if include_any_metadata(&root_cbld, &root_prov, &root_identity) {
            Some(build_qualia_extras_json(
                &root_cbld,
                root_prov.as_ref(),
                root_identity.as_ref(),
                Some(serde_json::json!({
                    "aref_count": arefs.len(),
                    "instance_count": nodes.len(),
                    "unique_mesh_count": meshes.len(),
                })),
            ))
        } else {
            None
        };

        Ok((meshes, nodes, root_extras))
    }
}

fn include_any_metadata(
    cbld: &[SymbolicRdfCborLdPayload],
    prov: &Option<GlbProvenanceMeta>,
    ident: &Option<serde_json::Value>,
) -> bool {
    !cbld.is_empty() || prov.is_some() || ident.is_some()
}

fn resolve_10d_bytes(host: &AssetHost<'_>, val: &Value) -> Result<Vec<u8>, String> {
    if let Value::String(key) = val {
        let res = host
            .inputs
            .iter()
            .find(|r| &r.key == key)
            .ok_or_else(|| format!("Unknown retained .10d key '{key}'"))?;
        if res.kind != "10d" {
            return Err(format!("Retained input '{key}' is not a .10d resource"));
        }
        return Ok(res.bytes.clone());
    }
    if let Ok(typed) = host.workspace.typed(val) {
        match typed {
            TypedArtifact::SceneGraph10d(sg) => return Ok(sg.fields().as_10d_bytes().to_vec()),
            TypedArtifact::FieldLattice(fl) => {
                if let crate::artifact::FieldLattice::TenD(fields) = fl.as_ref() {
                    return Ok(fields.as_10d_bytes().to_vec());
                }
            }
            _ => {}
        }
    }
    let res = host.workspace.encoded(val)?;
    if res.kind != "10d" {
        return Err("Expected an encoded .10d resource".into());
    }
    Ok(res.bytes.clone())
}

fn decode_10d_to_glb_mesh_spec(bytes: &[u8], name: &str) -> Result<GlbMeshSpec, String> {
    ten::integrity::check_whole_file_crc32c(bytes)
        .map_err(|e| format!("10D CRC check failed: {e}"))?;
    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut records = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut records)
        .map_err(|e| format!("10D typed resolver failed: {e}"))?;

    let qmesh = view
        .section_payload(SectionType::QuantizedMesh)
        .ok_or("10D container lacks QuantizedMesh section")?;
    let mesh = ten::decode_mesh_section(qmesh).map_err(|e| format!("Decode 10D mesh: {e:?}"))?;
    let nv = mesh.positions.len();

    let (normals, tangents) = match ten::read_container_mesh_frames(bytes, nv) {
        Ok(Some(frames)) => (frames.normals, frames.tangents),
        _ => (None, None),
    };

    let mut uv0 = vec![[0.0f32; 2]; nv];
    let has_uv0 = ten::read_texture_coordinate_section_into(bytes, nv, &mut uv0).is_ok();

    let mut materials = Vec::new();
    let mut submeshes = Vec::new();
    if let Some(mat_payload) = view.section_payload(SectionType::Materials) {
        if let Ok((mc, rc)) = ten::material_section_counts(mat_payload) {
            let mut m_buf = vec![MaterialRecord::legacy_default(); mc];
            let mut r_buf = vec![
                SubmeshRange {
                    first_index: 0,
                    index_count: 0,
                    material_id: 0,
                    semantic_id: 0,
                };
                rc
            ];
            if let Ok((m_len, r_len)) = ten::decode_material_section_into(
                mat_payload,
                (mesh.triangles.len() * 3) as u32,
                &mut m_buf,
                &mut r_buf,
            ) {
                materials = m_buf[..m_len].to_vec();
                submeshes = r_buf[..r_len].to_vec();
            }
        }
    }

    let rig = match read_skeletal_section_payload(bytes) {
        Ok(ContainerSkeletalSection::Skl1(skl1)) => {
            let c = skl1.counts();
            let mut joints = Vec::with_capacity(c.joints);
            let mut joint_ids = Vec::with_capacity(c.joints);
            for i in 0..c.joints {
                if let (Some(j), Some(jid)) = (skl1.joint(i), skl1.joint_id(i)) {
                    joints.push(j);
                    joint_ids.push(jid);
                }
            }
            let mut skin = Vec::with_capacity(c.vertices);
            for v in 0..c.vertices {
                if let Some(sw) = skl1.skin(v) {
                    skin.push(sw);
                }
            }
            if !joints.is_empty() && skin.len() == nv {
                Some(GlbRigSource::Skl1 {
                    joints,
                    joint_ids,
                    skin,
                })
            } else {
                None
            }
        }
        Ok(ContainerSkeletalSection::Skl2(skl2)) if !skl2.joints.is_empty() => {
            Some(GlbRigSource::Skl2 {
                payload: skl2,
                skin: Vec::new(),
            })
        }
        _ => None,
    };

    let cbld = extract_cbld_payloads(&view)?;
    let provenance = extract_provenance_meta(&view);
    let identity_extras = identity_to_json(view.identity());

    Ok(GlbMeshSpec {
        name: name.to_string(),
        positions: mesh.positions,
        triangles: mesh.triangles,
        normals,
        tangents,
        uv0: has_uv0.then_some(uv0),
        materials,
        submeshes,
        textures: Vec::new(),
        rig,
        cbld,
        provenance,
        identity_extras,
    })
}

fn extract_cbld_payloads(
    view: &TypedPayloadResolver<'_, '_>,
) -> Result<Vec<SymbolicRdfCborLdPayload>, String> {
    let mut out = Vec::new();
    for entry in view.payloads_of_kind(FIELD_KIND_SYMBOLIC_RDF_CBOR_LD) {
        let payload = entry.map_err(|e| e.to_string())?;
        if let Ok(decoded) = ten::decode_symbolic_rdf_cbor_ld(payload.bytes) {
            out.push(decoded);
        }
    }
    Ok(out)
}

fn extract_provenance_meta(view: &TypedPayloadResolver<'_, '_>) -> Option<GlbProvenanceMeta> {
    let raw = view.section_payload(SectionType::ProvenanceSidecar)?;
    let p = ten::decode_provenance_section(raw).ok()?;
    Some(GlbProvenanceMeta {
        licence: p.licence().to_string(),
        source_media_type: p.source_media_type().to_string(),
        timestamp_epoch_s: p.timestamp_epoch_s(),
        source_digest: p.source_digest(),
        has_vc: p.vc().is_some(),
        version_hash_hex: bytes_to_hex(p.version_hash()),
    })
}

fn identity_to_json(identity: Option<&ten::ManifoldIdentityV2>) -> Option<serde_json::Value> {
    let id = identity?;
    Some(serde_json::json!({
        "entity_id_hex": bytes_to_hex(&id.entity_id.0),
        "profile_id": id.profile_id,
        "domain_id": id.domain_id,
        "coordinate_convention_id": id.coordinate_convention_id,
        "coordinates_10d": id.coordinates,
    }))
}

fn build_qualia_extras_json(
    cbld: &[SymbolicRdfCborLdPayload],
    prov: Option<&GlbProvenanceMeta>,
    identity: Option<&serde_json::Value>,
    extra_block: Option<serde_json::Value>,
) -> serde_json::Value {
    let cbld_json: Vec<serde_json::Value> = cbld
        .iter()
        .map(|p| {
            let lexicon: Vec<serde_json::Value> = p
                .lexicon
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "term_hash": format!("{:#018x}", t.term_hash),
                        "iri": t.iri_utf8,
                        "lang": t.lang_bcp47,
                        "label": t.label_utf8,
                    })
                })
                .collect();
            serde_json::json!({
                "context_iri": p.context_iri,
                "nquin_count": p.nquins.len(),
                "lexicon": lexicon,
                "n3_logic_rules": p.n3_logic_rules_utf8,
                "shacl_shape_iris": p.shacl_shape_iris_utf8,
            })
        })
        .collect();
    let prov_json = prov.map(|p| {
        serde_json::json!({
            "licence": p.licence,
            "source_media_type": p.source_media_type,
            "timestamp_epoch_s": p.timestamp_epoch_s,
            "source_digest_crc32c": format!("{:#010x}", p.source_digest),
            "has_vc": p.has_vc,
            "version_hash": p.version_hash_hex,
        })
    });
    serde_json::json!({
        "cbld": cbld_json,
        "provenance": prov_json,
        "manifold_identity": identity,
        "scene": extra_block,
    })
}

struct BuiltGlb {
    glb_bytes: Vec<u8>,
    mesh_count: usize,
    node_count: usize,
    skin_count: usize,
    material_count: usize,
    cbld_triple_count: usize,
}

fn build_glb_binary(
    scene_name: &str,
    meshes: &[GlbMeshSpec],
    instance_nodes: &[GlbInstanceNode],
    root_extras: Option<serde_json::Value>,
    include_tangents: bool,
    include_cbld_extras: bool,
) -> Result<BuiltGlb, String> {
    if meshes.is_empty() || instance_nodes.is_empty() {
        return Err("GLB exporter requires at least one mesh and one node".into());
    }

    let mut bin: Vec<u8> = Vec::with_capacity(65536);
    let mut buffer_views: Vec<serde_json::Value> = Vec::new();
    let mut accessors: Vec<serde_json::Value> = Vec::new();
    let mut gltf_materials: Vec<serde_json::Value> = Vec::new();
    let mut gltf_textures: Vec<serde_json::Value> = Vec::new();
    let mut gltf_images: Vec<serde_json::Value> = Vec::new();
    let mut gltf_meshes: Vec<serde_json::Value> = Vec::with_capacity(meshes.len());
    let mut gltf_nodes: Vec<serde_json::Value> = Vec::new();
    let mut gltf_skins: Vec<serde_json::Value> = Vec::new();
    let mut scene_root_nodes: Vec<usize> = Vec::new();
    let mut cbld_triple_count = 0usize;

    let mut append_bv = |data: &[u8], target: Option<u32>| -> usize {
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let byte_offset = bin.len();
        bin.extend_from_slice(data);
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let bv_idx = buffer_views.len();
        let mut obj = serde_json::Map::from_iter([
            ("buffer".into(), serde_json::json!(0)),
            ("byteOffset".into(), serde_json::json!(byte_offset)),
            ("byteLength".into(), serde_json::json!(data.len())),
        ]);
        if let Some(t) = target {
            obj.insert("target".into(), serde_json::json!(t));
        }
        buffer_views.push(serde_json::Value::Object(obj));
        bv_idx
    };

    let mut append_accessor = |bv: usize,
                               component_type: u32,
                               count: usize,
                               acc_type: &str,
                               min_max: Option<([f32; 3], [f32; 3])>|
     -> usize {
        let idx = accessors.len();
        let mut obj = serde_json::Map::from_iter([
            ("bufferView".into(), serde_json::json!(bv)),
            ("componentType".into(), serde_json::json!(component_type)),
            ("count".into(), serde_json::json!(count)),
            ("type".into(), serde_json::json!(acc_type)),
        ]);
        if let Some((mn, mx)) = min_max {
            obj.insert("min".into(), serde_json::json!(mn));
            obj.insert("max".into(), serde_json::json!(mx));
        }
        accessors.push(serde_json::Value::Object(obj));
        idx
    };

    // Per-mesh skin index if the mesh carried SKL1 or SKL2.
    let mut mesh_skin_idx: Vec<Option<usize>> = vec![None; meshes.len()];
    let mut mesh_default_skin_weights: Vec<Option<(usize, usize)>> = vec![None; meshes.len()];

    for (mesh_i, spec) in meshes.iter().enumerate() {
        let nv = spec.positions.len();
        if nv == 0 || spec.triangles.is_empty() {
            return Err(format!("Mesh '{0}' has empty geometry", spec.name));
        }
        cbld_triple_count += spec.cbld.iter().map(|c| c.nquins.len()).sum::<usize>();

        // 1. Positions
        let mut p_min = [f32::INFINITY; 3];
        let mut p_max = [f32::NEG_INFINITY; 3];
        let mut pos_bytes = Vec::with_capacity(nv * 12);
        for p in &spec.positions {
            for k in 0..3 {
                if !p[k].is_finite() {
                    return Err("GLB export encountered non-finite vertex position".into());
                }
                p_min[k] = p_min[k].min(p[k]);
                p_max[k] = p_max[k].max(p[k]);
                pos_bytes.extend_from_slice(&p[k].to_le_bytes());
            }
        }
        let pos_bv = append_bv(&pos_bytes, Some(34962));
        let pos_acc = append_accessor(pos_bv, 5126, nv, "VEC3", Some((p_min, p_max)));

        // 2. Normals
        let normals: Vec<[f32; 3]> = match &spec.normals {
            Some(ns) if ns.len() == nv => ns
                .iter()
                .map(|n| normalize_vec3_f32(*n).unwrap_or([0.0, 1.0, 0.0]))
                .collect(),
            _ => generate_smooth_normals(&spec.positions, &spec.triangles),
        };
        let mut norm_bytes = Vec::with_capacity(nv * 12);
        for n in &normals {
            for k in 0..3 {
                norm_bytes.extend_from_slice(&n[k].to_le_bytes());
            }
        }
        let norm_bv = append_bv(&norm_bytes, Some(34962));
        let norm_acc = append_accessor(norm_bv, 5126, nv, "VEC3", None);

        // 3. TEXCOORD_0
        let uv_acc = if let Some(uvs) = &spec.uv0 {
            if uvs.len() == nv {
                let mut uv_bytes = Vec::with_capacity(nv * 8);
                for uv in uvs {
                    uv_bytes.extend_from_slice(&uv[0].to_le_bytes());
                    uv_bytes.extend_from_slice(&uv[1].to_le_bytes());
                }
                let bv = append_bv(&uv_bytes, Some(34962));
                Some(append_accessor(bv, 5126, nv, "VEC2", None))
            } else {
                None
            }
        } else {
            None
        };

        // 4. TANGENT (orthogonalized authored / MikkTSpace UV-aligned / fallback)
        let tan_acc = if include_tangents {
            let tangents = resolve_orthogonal_tangents(
                &spec.positions,
                &normals,
                spec.uv0.as_deref(),
                spec.tangents.as_deref(),
                &spec.triangles,
            );
            let mut t_bytes = Vec::with_capacity(nv * 16);
            for t in &tangents {
                for k in 0..4 {
                    t_bytes.extend_from_slice(&t[k].to_le_bytes());
                }
            }
            let bv = append_bv(&t_bytes, Some(34962));
            Some(append_accessor(bv, 5126, nv, "VEC4", None))
        } else {
            None
        };

        // 5. Embedded texture dependencies & materials
        let mut digest_to_tex: BTreeMap<[u8; 32], usize> = BTreeMap::new();
        for dep in &spec.textures {
            if matches!(dep.mime_type.as_str(), "image/png" | "image/jpeg") {
                let bv = append_bv(&dep.bytes, None);
                let img_idx = gltf_images.len();
                gltf_images.push(serde_json::json!({
                    "bufferView": bv,
                    "mimeType": dep.mime_type,
                }));
                let tex_idx = gltf_textures.len();
                gltf_textures.push(serde_json::json!({ "source": img_idx }));
                digest_to_tex.insert(dep.digest, tex_idx);
            }
        }
        let mut mat_id_to_gltf: BTreeMap<u64, usize> = BTreeMap::new();
        for mat in &spec.materials {
            let gidx = gltf_materials.len();
            mat_id_to_gltf.insert(mat.id, gidx);
            let mut pbr = serde_json::Map::from_iter([
                ("baseColorFactor".into(), serde_json::json!(mat.base_color)),
                ("metallicFactor".into(), serde_json::json!(mat.metallic)),
                ("roughnessFactor".into(), serde_json::json!(mat.roughness)),
            ]);
            if let Some(&t) = digest_to_tex.get(&mat.base_color_texture) {
                pbr.insert("baseColorTexture".into(), serde_json::json!({ "index": t }));
            }
            if let Some(&t) = digest_to_tex.get(&mat.metallic_roughness_texture) {
                pbr.insert(
                    "metallicRoughnessTexture".into(),
                    serde_json::json!({ "index": t }),
                );
            }
            let mut mat_obj = serde_json::Map::from_iter([(
                "pbrMetallicRoughness".into(),
                serde_json::Value::Object(pbr),
            )]);
            if mat.double_sided {
                mat_obj.insert("doubleSided".into(), serde_json::json!(true));
            }
            if mat.emissive.iter().any(|&v| v > 0.0) {
                mat_obj.insert("emissiveFactor".into(), serde_json::json!(mat.emissive));
            }
            match mat.opacity_mode {
                OpacityMode::Opaque => {}
                OpacityMode::Mask => {
                    mat_obj.insert("alphaMode".into(), serde_json::json!("MASK"));
                    mat_obj.insert("alphaCutoff".into(), serde_json::json!(mat.alpha_cutoff));
                }
                OpacityMode::Blend => {
                    mat_obj.insert("alphaMode".into(), serde_json::json!("BLEND"));
                }
            }
            if let Some(&t) = digest_to_tex.get(&mat.normal_texture) {
                mat_obj.insert(
                    "normalTexture".into(),
                    serde_json::json!({ "index": t, "scale": mat.normal_scale }),
                );
            }
            if let Some(&t) = digest_to_tex.get(&mat.occlusion_texture) {
                mat_obj.insert(
                    "occlusionTexture".into(),
                    serde_json::json!({ "index": t, "strength": mat.occlusion_strength }),
                );
            }
            gltf_materials.push(serde_json::Value::Object(mat_obj));
        }

        // 6. Skeletal rig & vertex skin weights (SKL1 / SKL2)
        if let Some(rig) = &spec.rig {
            let (skin_weights, skin_idx) = {
                let mut f32_acc =
                    |bv: usize, count: usize, acc_type: &str, min_max: Option<([f32; 3], [f32; 3])>| -> usize {
                        append_accessor(bv, 5126, count, acc_type, min_max)
                    };
                emit_rig_nodes_and_skin(
                    rig,
                    nv,
                    &mut gltf_nodes,
                    &mut gltf_skins,
                    &mut scene_root_nodes,
                    &mut append_bv,
                    &mut f32_acc,
                )
            };
            if skin_weights.len() == nv {
                let mut j_bytes = Vec::with_capacity(nv * 8);
                let mut w_bytes = Vec::with_capacity(nv * 16);
                for sw in &skin_weights {
                    for j in sw.joints {
                        j_bytes.extend_from_slice(&j.to_le_bytes());
                    }
                    let sum: f32 = sw.weights.iter().sum();
                    let norm_w = if sum > 1e-6 {
                        sw.weights.map(|w| w / sum)
                    } else {
                        [1.0, 0.0, 0.0, 0.0]
                    };
                    for w in norm_w {
                        w_bytes.extend_from_slice(&w.to_le_bytes());
                    }
                }
                let j_bv = append_bv(&j_bytes, Some(34962));
                let j_acc = append_accessor(j_bv, 5123, nv, "VEC4", None);
                let w_bv = append_bv(&w_bytes, Some(34962));
                let w_acc = append_accessor(w_bv, 5126, nv, "VEC4", None);
                mesh_skin_idx[mesh_i] = Some(skin_idx);
                mesh_default_skin_weights[mesh_i] = Some((j_acc, w_acc));
            }
        }

        // 7. Build primitives (per submesh range if present, otherwise one primitive).
        let flat_indices: Vec<u32> = spec.triangles.iter().flatten().copied().collect();
        let ranges: Vec<(usize, usize, Option<usize>)> = if spec.submeshes.is_empty() {
            let mat = spec
                .materials
                .first()
                .and_then(|m| mat_id_to_gltf.get(&m.id).copied());
            vec![(0, flat_indices.len(), mat)]
        } else {
            spec.submeshes
                .iter()
                .filter_map(|sr| {
                    let s = sr.first_index as usize;
                    let e = (s + sr.index_count as usize).min(flat_indices.len());
                    (s < e && (e - s) % 3 == 0)
                        .then_some((s, e, mat_id_to_gltf.get(&sr.material_id).copied()))
                })
                .collect()
        };

        let mut prims = Vec::with_capacity(ranges.len());
        let use_u16 = nv <= 65534;
        for (start, end, mat_idx) in ranges {
            let slice = &flat_indices[start..end];
            let mut idx_bytes = Vec::with_capacity(slice.len() * if use_u16 { 2 } else { 4 });
            let comp_type = if use_u16 {
                for &i in slice {
                    idx_bytes.extend_from_slice(&(i as u16).to_le_bytes());
                }
                5123u32
            } else {
                for &i in slice {
                    idx_bytes.extend_from_slice(&i.to_le_bytes());
                }
                5125u32
            };
            let idx_bv = append_bv(&idx_bytes, Some(34963));
            let idx_acc = append_accessor(idx_bv, comp_type, slice.len(), "SCALAR", None);

            let mut attrs = serde_json::Map::from_iter([
                ("POSITION".into(), serde_json::json!(pos_acc)),
                ("NORMAL".into(), serde_json::json!(norm_acc)),
            ]);
            if let Some(ta) = tan_acc {
                attrs.insert("TANGENT".into(), serde_json::json!(ta));
            }
            if let Some(ua) = uv_acc {
                attrs.insert("TEXCOORD_0".into(), serde_json::json!(ua));
            }
            if let Some((ja, wa)) = mesh_default_skin_weights[mesh_i] {
                attrs.insert("JOINTS_0".into(), serde_json::json!(ja));
                attrs.insert("WEIGHTS_0".into(), serde_json::json!(wa));
            }
            let mut prim = serde_json::Map::from_iter([
                ("attributes".into(), serde_json::Value::Object(attrs)),
                ("indices".into(), serde_json::json!(idx_acc)),
                ("mode".into(), serde_json::json!(4)),
            ]);
            if let Some(mi) = mat_idx {
                prim.insert("material".into(), serde_json::json!(mi));
            }
            prims.push(serde_json::Value::Object(prim));
        }

        let mut mesh_obj = serde_json::Map::from_iter([
            ("name".into(), serde_json::json!(spec.name)),
            ("primitives".into(), serde_json::Value::Array(prims)),
        ]);
        if include_cbld_extras
            && include_any_metadata(&spec.cbld, &spec.provenance, &spec.identity_extras)
        {
            let ex = build_qualia_extras_json(
                &spec.cbld,
                spec.provenance.as_ref(),
                spec.identity_extras.as_ref(),
                None,
            );
            mesh_obj.insert("extras".into(), serde_json::json!({ "qualia": ex }));
        }
        gltf_meshes.push(serde_json::Value::Object(mesh_obj));
    }

    // Emit scene instance nodes (referencing deduplicated `gltf_meshes` and optional `skin`).
    for inode in instance_nodes {
        let node_idx = gltf_nodes.len();
        let mut obj = serde_json::Map::from_iter([
            ("name".into(), serde_json::json!(inode.name)),
            ("mesh".into(), serde_json::json!(inode.mesh_idx)),
        ]);
        if inode.translation.iter().any(|&v| v != 0.0) {
            obj.insert("translation".into(), serde_json::json!(inode.translation));
        }
        if inode.rotation_xyzw != [0.0, 0.0, 0.0, 1.0] {
            obj.insert("rotation".into(), serde_json::json!(inode.rotation_xyzw));
        }
        if inode.scale != [1.0, 1.0, 1.0] {
            obj.insert("scale".into(), serde_json::json!(inode.scale));
        }
        if let Some(skin_idx) = mesh_skin_idx[inode.mesh_idx] {
            obj.insert("skin".into(), serde_json::json!(skin_idx));
        }
        if include_cbld_extras {
            if let Some(ex) = &inode.extras {
                obj.insert("extras".into(), ex.clone());
            }
        }
        gltf_nodes.push(serde_json::Value::Object(obj));
        scene_root_nodes.push(node_idx);
    }

    while bin.len() % 4 != 0 {
        bin.push(0);
    }

    let asset_extras = if include_cbld_extras {
        if let Some(re) = root_extras {
            Some(serde_json::json!({ "qualia": re }))
        } else if let Some(first) = meshes.first() {
            if include_any_metadata(&first.cbld, &first.provenance, &first.identity_extras) {
                Some(serde_json::json!({
                    "qualia": build_qualia_extras_json(
                        &first.cbld,
                        first.provenance.as_ref(),
                        first.identity_extras.as_ref(),
                        None,
                    )
                }))
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    let mut asset_obj = serde_json::Map::from_iter([
        ("version".into(), serde_json::json!("2.0")),
        (
            "generator".into(),
            serde_json::json!("QualiaDB Hypermedia-Production GlbExporter/1.0"),
        ),
    ]);
    if let Some(ae) = asset_extras {
        asset_obj.insert("extras".into(), ae);
    }

    let mut doc = serde_json::Map::from_iter([
        ("asset".into(), serde_json::Value::Object(asset_obj)),
        ("scene".into(), serde_json::json!(0)),
        (
            "scenes".into(),
            serde_json::json!([{
                "name": scene_name,
                "nodes": scene_root_nodes,
            }]),
        ),
        ("nodes".into(), serde_json::Value::Array(gltf_nodes.clone())),
        ("meshes".into(), serde_json::Value::Array(gltf_meshes)),
        ("accessors".into(), serde_json::Value::Array(accessors)),
        ("bufferViews".into(), serde_json::Value::Array(buffer_views)),
        (
            "buffers".into(),
            serde_json::json!([{ "byteLength": bin.len() }]),
        ),
    ]);
    let mat_count = gltf_materials.len();
    let skin_count = gltf_skins.len();
    let mesh_count = meshes.len();
    let node_count = gltf_nodes.len();
    if !gltf_materials.is_empty() {
        doc.insert(
            "materials".into(),
            serde_json::Value::Array(gltf_materials),
        );
    }
    if !gltf_textures.is_empty() {
        doc.insert("textures".into(), serde_json::Value::Array(gltf_textures));
    }
    if !gltf_images.is_empty() {
        doc.insert("images".into(), serde_json::Value::Array(gltf_images));
    }
    if !gltf_skins.is_empty() {
        doc.insert("skins".into(), serde_json::Value::Array(gltf_skins));
    }

    let mut json_bytes = serde_json::to_vec(&serde_json::Value::Object(doc))
        .map_err(|e| format!("GLB JSON serialize failed: {e}"))?;
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut glb = Vec::with_capacity(total_len);
    glb.extend_from_slice(&GLB_MAGIC_BYTES);
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&(total_len as u32).to_le_bytes());
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(&GLB_CHUNK_JSON_BYTES);
    glb.extend_from_slice(&json_bytes);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(&GLB_CHUNK_BIN_BYTES);
    glb.extend_from_slice(&bin);

    Ok(BuiltGlb {
        glb_bytes: glb,
        mesh_count,
        node_count,
        skin_count,
        material_count: mat_count,
        cbld_triple_count,
    })
}

fn emit_rig_nodes_and_skin<F1, F2>(
    rig: &GlbRigSource,
    vertex_count: usize,
    gltf_nodes: &mut Vec<serde_json::Value>,
    gltf_skins: &mut Vec<serde_json::Value>,
    scene_roots: &mut Vec<usize>,
    append_bv: &mut F1,
    append_f32_accessor: &mut F2,
) -> (Vec<SkinWeight>, usize)
where
    F1: FnMut(&[u8], Option<u32>) -> usize,
    F2: FnMut(usize, usize, &str, Option<([f32; 3], [f32; 3])>) -> usize,
{
    let base_node = gltf_nodes.len();
    match rig {
        GlbRigSource::Skl1 {
            joints,
            joint_ids,
            skin,
        } => {
            let jc = joints.len();
            let mut children: Vec<Vec<usize>> = vec![Vec::new(); jc];
            let mut roots = Vec::new();
            for (i, j) in joints.iter().enumerate() {
                if let Some(p) = j.parent.filter(|&p| (p as usize) < jc) {
                    children[p as usize].push(base_node + i);
                } else {
                    roots.push(base_node + i);
                }
            }
            let mut ibm_bytes = Vec::with_capacity(jc * 64);
            for (i, j) in joints.iter().enumerate() {
                let (rw, tr) = j.rest_local.to_rotation_translation();
                let mut obj = serde_json::Map::from_iter([
                    (
                        "name".into(),
                        serde_json::json!(format!("Joint_{i}_{:#018x}", joint_ids[i])),
                    ),
                    (
                        "translation".into(),
                        serde_json::json!([tr[0] as f32, tr[1] as f32, tr[2] as f32]),
                    ),
                    (
                        "rotation".into(),
                        serde_json::json!([rw[1] as f32, rw[2] as f32, rw[3] as f32, rw[0] as f32]),
                    ),
                ]);
                if !children[i].is_empty() {
                    obj.insert("children".into(), serde_json::json!(children[i]));
                }
                gltf_nodes.push(serde_json::Value::Object(obj));

                let o = j.inverse_bind.transform_point([0.0, 0.0, 0.0]);
                let ex = j.inverse_bind.transform_point([1.0, 0.0, 0.0]);
                let ey = j.inverse_bind.transform_point([0.0, 1.0, 0.0]);
                let ez = j.inverse_bind.transform_point([0.0, 0.0, 1.0]);
                let mat: [f32; 16] = [
                    (ex[0] - o[0]) as f32,
                    (ex[1] - o[1]) as f32,
                    (ex[2] - o[2]) as f32,
                    0.0,
                    (ey[0] - o[0]) as f32,
                    (ey[1] - o[1]) as f32,
                    (ey[2] - o[2]) as f32,
                    0.0,
                    (ez[0] - o[0]) as f32,
                    (ez[1] - o[1]) as f32,
                    (ez[2] - o[2]) as f32,
                    0.0,
                    o[0] as f32,
                    o[1] as f32,
                    o[2] as f32,
                    1.0,
                ];
                for val in mat {
                    ibm_bytes.extend_from_slice(&val.to_le_bytes());
                }
            }
            for r in &roots {
                scene_roots.push(*r);
            }
            let joint_node_indices: Vec<usize> = (base_node..base_node + jc).collect();
            let ibm_bv = append_bv(&ibm_bytes, None);
            let ibm_acc = append_f32_accessor(ibm_bv, jc, "MAT4", None);
            let skin_idx = gltf_skins.len();
            let mut skin_obj = serde_json::Map::from_iter([
                ("joints".into(), serde_json::json!(joint_node_indices)),
                ("inverseBindMatrices".into(), serde_json::json!(ibm_acc)),
            ]);
            if let Some(&skel_root) = roots.first() {
                skin_obj.insert("skeleton".into(), serde_json::json!(skel_root));
            }
            gltf_skins.push(serde_json::Value::Object(skin_obj));
            (skin.clone(), skin_idx)
        }
        GlbRigSource::Skl2 { payload, skin } => {
            let jc = payload.joints.len();
            let mut children: Vec<Vec<usize>> = vec![Vec::new(); jc];
            let mut roots = Vec::new();
            let mut world_y = vec![0.0f32; jc];
            for (i, j) in payload.joints.iter().enumerate() {
                if j.parent_index != SKL2_NONE_INDEX && (j.parent_index as usize) < jc {
                    let p = j.parent_index as usize;
                    children[p].push(base_node + i);
                    world_y[i] = world_y[p] + payload.joints[p].bone_length_m;
                } else {
                    roots.push(base_node + i);
                }
            }
            let mut ibm_bytes = Vec::with_capacity(jc * 64);
            for (i, j) in payload.joints.iter().enumerate() {
                let local_y = if j.parent_index != SKL2_NONE_INDEX
                    && (j.parent_index as usize) < jc
                {
                    payload.joints[j.parent_index as usize].bone_length_m
                } else {
                    0.0
                };
                let mut obj = serde_json::Map::from_iter([
                    (
                        "name".into(),
                        serde_json::json!(format!("Skl2Joint_{i}_{:#018x}", j.joint_id)),
                    ),
                    ("translation".into(), serde_json::json!([0.0f32, local_y, 0.0])),
                    (
                        "extras".into(),
                        serde_json::json!({
                            "qualia_skl2": {
                                "joint_id": format!("{:#018x}", j.joint_id),
                                "solver_regime": j.solver_regime,
                                "bone_length_m": j.bone_length_m,
                                "segment_mass_kg": j.segment_mass_kg,
                                "swing_twist_rad": [
                                    j.swing_twist.swing_y_rad,
                                    j.swing_twist.swing_z_rad,
                                    j.swing_twist.twist_min_rad,
                                    j.swing_twist.twist_max_rad,
                                ],
                            }
                        }),
                    ),
                ]);
                if !children[i].is_empty() {
                    obj.insert("children".into(), serde_json::json!(children[i]));
                }
                gltf_nodes.push(serde_json::Value::Object(obj));
                let ibm: [f32; 16] = [
                    1.0, 0.0, 0.0, 0.0,
                    0.0, 1.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 0.0,
                    0.0, -world_y[i], 0.0, 1.0,
                ];
                for val in ibm {
                    ibm_bytes.extend_from_slice(&val.to_le_bytes());
                }
            }
            for r in &roots {
                scene_roots.push(*r);
            }
            let joint_node_indices: Vec<usize> = (base_node..base_node + jc).collect();
            let ibm_bv = append_bv(&ibm_bytes, None);
            let ibm_acc = append_f32_accessor(ibm_bv, jc, "MAT4", None);
            let skin_idx = gltf_skins.len();
            let mut skin_obj = serde_json::Map::from_iter([
                ("joints".into(), serde_json::json!(joint_node_indices)),
                ("inverseBindMatrices".into(), serde_json::json!(ibm_acc)),
                (
                    "extras".into(),
                    serde_json::json!({
                        "qualia_skl2": {
                            "source_version": payload.source_version,
                            "loop_closure_count": payload.loop_closures.len(),
                            "landmark_count": payload.landmarks.len(),
                            "actuation_pathway_count": payload.actuation_pathways.len(),
                            "ssm_mode_count": payload.ssm_modes.len(),
                        }
                    }),
                ),
            ]);
            if let Some(&skel_root) = roots.first() {
                skin_obj.insert("skeleton".into(), serde_json::json!(skel_root));
            }
            gltf_skins.push(serde_json::Value::Object(skin_obj));
            let resolved_skin = if skin.len() == vertex_count {
                skin.clone()
            } else {
                vec![
                    SkinWeight {
                        joints: [0, 0, 0, 0],
                        weights: [1.0, 0.0, 0.0, 0.0],
                    };
                    vertex_count
                ]
            };
            (resolved_skin, skin_idx)
        }
    }
}

fn generate_smooth_normals(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let mut accum = vec![[0.0f64; 3]; positions.len()];
    for tri in triangles {
        let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let p0 = positions[i0].map(f64::from);
        let p1 = positions[i1].map(f64::from);
        let p2 = positions[i2].map(f64::from);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for &idx in &[i0, i1, i2] {
            for k in 0..3 {
                accum[idx][k] += n[k];
            }
        }
    }
    accum
        .into_iter()
        .map(|n| {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if l > 1e-12 && l.is_finite() {
                [(n[0] / l) as f32, (n[1] / l) as f32, (n[2] / l) as f32]
            } else {
                [0.0, 1.0, 0.0]
            }
        })
        .collect()
}

fn resolve_orthogonal_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uv0: Option<&[[f32; 2]]>,
    authored: Option<&[[f32; 4]]>,
    triangles: &[[u32; 3]],
) -> Vec<[f32; 4]> {
    let nv = positions.len();
    if let Some(auth) = authored.filter(|a| a.len() == nv) {
        return auth
            .iter()
            .zip(normals)
            .map(|(&t, &n)| orthogonalize_tangent_f32(t, n))
            .collect();
    }
    if let Some(uv) = uv0.filter(|u| u.len() == nv) {
        let flat_indices: Vec<u32> = triangles.iter().flatten().copied().collect();
        let mut tangents = vec![[0.0f32; 4]; nv];
        let mut scratch = vec![[0.0f32; 6]; nv];
        if tangents_from_uvs_into(positions, uv, normals, &flat_indices, &mut tangents, &mut scratch)
            .is_ok()
        {
            return tangents
                .iter()
                .zip(normals)
                .map(|(&t, &n)| orthogonalize_tangent_f32(t, n))
                .collect();
        }
    }
    normals
        .iter()
        .copied()
        .map(fallback_tangent_for_normal_f32)
        .collect()
}

fn orthogonalize_tangent_f32(t: [f32; 4], n: [f32; 3]) -> [f32; 4] {
    let dot_tn = t[0] * n[0] + t[1] * n[1] + t[2] * n[2];
    let dir = [t[0] - dot_tn * n[0], t[1] - dot_tn * n[1], t[2] - dot_tn * n[2]];
    if let Some(u) = normalize_vec3_f32(dir) {
        let w = if t[3] < 0.0 { -1.0 } else { 1.0 };
        [u[0], u[1], u[2], w]
    } else {
        fallback_tangent_for_normal_f32(n)
    }
}

fn normalize_vec3_f32(v: [f32; 3]) -> Option<[f32; 3]> {
    if v.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-12 && l.is_finite() {
        Some([v[0] / l, v[1] / l, v[2] / l])
    } else {
        None
    }
}

fn fallback_tangent_for_normal_f32(n: [f32; 3]) -> [f32; 4] {
    let axis = if n[0].abs() < 0.8 {
        [1.0f32, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let c = [
        n[1] * axis[2] - n[2] * axis[1],
        n[2] * axis[0] - n[0] * axis[2],
        n[0] * axis[1] - n[1] * axis[0],
    ];
    let u = normalize_vec3_f32(c).unwrap_or([1.0, 0.0, 0.0]);
    [u[0], u[1], u[2], 1.0]
}

fn decode_pga_motor_to_f64(pga: [f32; 8]) -> Motor {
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

fn decode_hex32_str(s: &str) -> Option<[u8; 32]> {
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

fn bytes_to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod glb_exporter_tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use qualia_core_db::container_10d::Container10dHeader;
    use qualia_core_db::{
        container_10d::{
            encode_archetype_ref_record, encode_container_with_manifold_identity,
            encode_instance_batch, encode_mesh_section, encode_provenance_section,
            encode_symbolic_rdf_cbor_ld, holographic_phase_encoded_len,
            holographic_phase_section::encode_holographic_phase_section, provenance_encoded_len,
            skeletal_container::attach_skl2_section_into,
            skeletal_section::{
                KinematicSolverRegime, SkeletalSectionPayload, Skl2JointDescriptorV2,
                SwingTwistConeLimits, SKL2_NONE_INDEX,
            },
            write_node_section_aos, AlignmentTier, ArchetypeDigestAlg, ArchetypeRefRecord,
            ArchetypeTargetKind, InstanceBatchRecord, ManifoldIdentityV2, MultilingualLexicalTerm,
            ProvenanceSidecar, SectionInput, StableEntityId, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
            MANIFOLD_IDENTITY_V2_MAX_BYTES,
        },
        render::{
            assets::{import_glb_static_scene, parse_glb_living_scene, Mesh},
            compile_10d::compile_mesh_to_10d,
        },
        tensor::Tensor10D,
    };
    use std::sync::atomic::AtomicBool;

    fn build_mode_a_10d_with_skl2_cbld() -> Vec<u8> {
        let mesh = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            min: [0.0, 0.0, 0.0],
            max: [1.0, 1.0, 0.0],
        };
        let mut mesh_sec = vec![0u8; 4096];
        let mesh_len = encode_mesh_section(&mesh, &mut mesh_sec).unwrap();
        let (holo_hdr, holo) = qualia_core_db::container_10d::fit_m64_holo_record_from_mesh_zero_heap(
            &mesh,
            None,
            1,
            0,
            0,
        );
        let mut holo_sec = vec![0u8; holographic_phase_encoded_len(1, 0).unwrap()];
        let holo_len = encode_holographic_phase_section(holo_hdr, &[holo], &[], &mut holo_sec).unwrap();
        let cbld_payload = SymbolicRdfCborLdPayload {
            context_iri: "https://qualiadb.org/contexts/10d-symbolic-v2.cbor-ld".into(),
            lexicon: vec![MultilingualLexicalTerm {
                term_hash: q_hash("https://qualiadb.org/taxa/Corymbia_aparrerinja"),
                iri_utf8: "https://qualiadb.org/taxa/Corymbia_aparrerinja".into(),
                lang_bcp47: Some("en".into()),
                label_utf8: "Ghost Gum".into(),
            }],
            nquins: vec![[1, 2, 3, 4, 0, 1 ^ 2 ^ 3 ^ 4]],
            n3_logic_rules_utf8: vec!["{ ?a :partOf ?b } => { ?b :hasPart ?a }.".into()],
            shacl_shape_iris_utf8: Vec::new(),
        };
        let cbld_bytes = encode_symbolic_rdf_cbor_ld(&cbld_payload).unwrap();
        let mut sidecar = cbld_bytes.clone();
        let holo_offset = sidecar.len() as u64;
        sidecar.extend_from_slice(&holo_sec[..holo_len]);
        let prov = ProvenanceSidecar::new(b"test-mesh-src".to_vec(), "model/10d", "CC-BY-NC-ND-4.0");
        let mut prov_bytes = vec![0u8; provenance_encoded_len(&prov)];
        let prov_len = encode_provenance_section(&prov, &mut prov_bytes).unwrap();
        let uv = vec![[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let uv_len = ten::texture_coordinate_section::encoded_len(3).unwrap();
        let mut uv_bytes = vec![0u8; uv_len];
        let uv_written = ten::encode_texture_coordinate_section(&uv, &mut uv_bytes).unwrap();

        let identity = ManifoldIdentityV2 {
            entity_id: StableEntityId([0x42; 16]),
            profile_id: 1,
            domain_id: 1,
            coordinate_convention_id: 1,
            coordinates: [0.0; 10],
            external_digest: None,
        };
        let fields = [
            TypedFieldRecord {
                field_id: 1,
                kind: FIELD_KIND_SYMBOLIC_RDF_CBOR_LD,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: 0,
                payload_length: cbld_bytes.len() as u64,
            },
            TypedFieldRecord {
                field_id: 2,
                kind: FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: holo_offset,
                payload_length: holo_len as u64,
            },
        ];
        let other = [
            SectionInput {
                section_type: SectionType::QuantizedMesh,
                alignment_tier: AlignmentTier::Word,
                stride: 0,
                element_count: 0,
                payload: &mesh_sec[..mesh_len],
            },
            SectionInput {
                section_type: SectionType::TextureCoordinates,
                alignment_tier: AlignmentTier::Word,
                stride: 0,
                element_count: 0,
                payload: &uv_bytes[..uv_written],
            },
            SectionInput {
                section_type: SectionType::ProvenanceSidecar,
                alignment_tier: AlignmentTier::Word,
                stride: 0,
                element_count: 0,
                payload: &prov_bytes[..prov_len],
            },
            SectionInput {
                section_type: SectionType::FieldSidecar,
                alignment_tier: AlignmentTier::Page,
                stride: 0,
                element_count: 0,
                payload: &sidecar,
            },
        ];
        let mut m_scratch = [0u8; MANIFOLD_IDENTITY_V2_MAX_BYTES];
        let mut s_scratch = [other[0]; 8];
        let mut out = vec![0u8; 65536];
        let used = encode_container_with_manifold_identity(
            &Container10dHeader::default(),
            &other,
            &identity,
            &fields,
            &mut m_scratch,
            &mut s_scratch,
            &mut out,
        )
        .unwrap();
        out.truncate(used);
        ten::integrity::seal_whole_file_crc32c(&mut out);

        // Attach SKL2 2-joint rig.
        let skl2 = SkeletalSectionPayload::new(vec![
            Skl2JointDescriptorV2::new(
                1001,
                SKL2_NONE_INDEX,
                SwingTwistConeLimits::symmetric(0.4, 0.2),
                KinematicSolverRegime::ArticulatedRigidBodyDca,
                1100.0,
                0.3,
                0.5,
                2.0,
                0,
                1,
                240,
            ),
            Skl2JointDescriptorV2::new(
                1002,
                0,
                SwingTwistConeLimits::symmetric(0.5, 0.3),
                KinematicSolverRegime::ArticulatedRigidBodyDca,
                950.0,
                0.25,
                0.4,
                1.2,
                0,
                1,
                220,
            ),
        ]);
        let mut skl2_scratch = [0u8; 512];
        let mut with_skl2 = vec![0u8; 65536];
        let skl_used = attach_skl2_section_into(&out, &skl2, &mut skl2_scratch, &mut with_skl2).unwrap();
        with_skl2.truncate(skl_used);
        with_skl2
    }

    #[test]
    fn export_gltf_glb_10d_preserves_tangents_skl2_cbld_and_aref_instancing() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // 1. Mode-A with UV tangents, SKL2 rig, ProvenanceSidecar, and CBLD extras.
        let mode_a_bytes = build_mode_a_10d_with_skl2_cbld();
        let mode_a_h = host.admit_encoded("10d", mode_a_bytes).unwrap();
        let mut args = Args::new();
        args.insert("source".into(), mode_a_h);
        args.insert("scene_name".into(), Value::String("GhostGumLeaf".into()));

        let res = host.export_gltf_glb_10d(&args).unwrap();
        let r = record(&res).unwrap();
        assert_eq!(r.get("skin_count"), Some(&Value::U64(1)));
        assert_eq!(r.get("cbld_triple_count"), Some(&Value::U64(1)));
        let glb_bytes = &host.workspace.encoded(r.get("asset").unwrap()).unwrap().bytes;
        assert_eq!(&glb_bytes[..4], b"glTF");
        assert_eq!(u32::from_le_bytes(glb_bytes[4..8].try_into().unwrap()), 2);

        let living = parse_glb_living_scene(glb_bytes).unwrap();
        assert!(living.imported_mesh.tangents.is_some());
        assert_eq!(living.joints.len(), 2);
        let j_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb_bytes[20..20 + j_len]).unwrap();
        let extras_str = json["asset"]["extras"]["qualia"].to_string();
        assert!(extras_str.contains("Corymbia_aparrerinja"));
        assert!(extras_str.contains("CC-BY-NC-ND-4.0"));

        // 2. Mode-B AREF + INST multi-node instancing referencing shared archetype mesh.
        let arch_mesh = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            min: [0.0, 0.0, 0.0],
            max: [1.0, 1.0, 0.0],
        };
        let arch_bytes = compile_mesh_to_10d(&arch_mesh).unwrap();
        let arch_sha: [u8; 32] = Sha256::digest(&arch_bytes).into();
        let arch_h = host.admit_encoded("10d", arch_bytes).unwrap();

        let aref = ArchetypeRefRecord::new(
            ArchetypeDigestAlg::Sha256,
            ArchetypeTargetKind::Archetype10D,
            0,
            arch_sha,
            [0x11; 16],
            q_hash("urn:qualia:part:unit-tri"),
            0,
        );
        let mut aref_bytes = [0u8; ten::ARCHETYPE_REF_RECORD_SIZE];
        encode_archetype_ref_record(&aref, &mut aref_bytes).unwrap();
        let insts = [
            InstanceBatchRecord {
                entity_id_hash: 0xAA01,
                uniform_scale: 1.0,
                ..InstanceBatchRecord::default()
            },
            InstanceBatchRecord {
                entity_id_hash: 0xAA02,
                uniform_scale: 2.0,
                ..InstanceBatchRecord::default()
            },
        ];
        let mut inst_bytes = vec![
            0u8;
            ten::INSTANCE_BATCH_HEADER_SIZE
                + insts.len() * ten::INSTANCE_BATCH_RECORD_SIZE
        ];
        let inst_len = encode_instance_batch(&insts, &mut inst_bytes).unwrap();
        let (holo_hdr, holo) = qualia_core_db::container_10d::fit_m64_holo_record_from_mesh_zero_heap(
            &arch_mesh,
            None,
            1,
            0,
            0,
        );
        let mut holo_bytes = vec![0u8; holographic_phase_encoded_len(1, 0).unwrap()];
        let holo_len = encode_holographic_phase_section(holo_hdr, &[holo], &[], &mut holo_bytes).unwrap();

        let mut sidecar = Vec::new();
        let o_aref = 0u64;
        sidecar.extend_from_slice(&aref_bytes);
        let o_inst = sidecar.len() as u64;
        sidecar.extend_from_slice(&inst_bytes[..inst_len]);
        let o_holo = sidecar.len() as u64;
        sidecar.extend_from_slice(&holo_bytes[..holo_len]);

        let t0 = Tensor10D {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            ..Default::default()
        };
        let t1 = Tensor10D {
            x: 5.0,
            y: 0.0,
            z: 0.0,
            ..Default::default()
        };
        let mut node_sec = vec![0u8; ten::NodeMiniHeader::payload_bytes(2)];
        let node_len = write_node_section_aos(&[t0, t1], &mut node_sec).unwrap();

        let mid2 = ManifoldIdentityV2 {
            entity_id: StableEntityId([0x77; 16]),
            profile_id: 1,
            domain_id: 1,
            coordinate_convention_id: 1,
            coordinates: [0.0; 10],
            external_digest: None,
        };
        let m_fields = [
            TypedFieldRecord {
                field_id: 1,
                kind: FIELD_KIND_ARCHETYPE_REF,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: o_aref,
                payload_length: aref_bytes.len() as u64,
            },
            TypedFieldRecord {
                field_id: 2,
                kind: FIELD_KIND_INSTANCE_BATCH,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: o_inst,
                payload_length: inst_len as u64,
            },
            TypedFieldRecord {
                field_id: 3,
                kind: FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
                flags: 0,
                unit_id: 0,
                payload_section_id: SectionType::FieldSidecar as u32,
                payload_offset: o_holo,
                payload_length: holo_len as u64,
            },
        ];
        let other_sections = [
            SectionInput {
                section_type: SectionType::Tensor10DNodes,
                alignment_tier: AlignmentTier::CacheLine,
                stride: 0,
                element_count: 0,
                payload: &node_sec[..node_len],
            },
            SectionInput {
                section_type: SectionType::FieldSidecar,
                alignment_tier: AlignmentTier::Page,
                stride: 0,
                element_count: 0,
                payload: &sidecar,
            },
        ];
        let mut m_buf = [0u8; MANIFOLD_IDENTITY_V2_MAX_BYTES];
        let mut s_buf = [other_sections[0]; 4];
        let mut scene_bytes = vec![0u8; 65536];
        let scene_used = encode_container_with_manifold_identity(
            &Container10dHeader::default(),
            &other_sections,
            &mid2,
            &m_fields,
            &mut m_buf,
            &mut s_buf,
            &mut scene_bytes,
        )
        .unwrap();
        scene_bytes.truncate(scene_used);
        ten::integrity::seal_whole_file_crc32c(&mut scene_bytes);
        let scene_h = host.admit_encoded("10d", scene_bytes).unwrap();

        let mut b_args = Args::new();
        b_args.insert("source_10d".into(), scene_h);
        b_args.insert("archetypes".into(), Value::List(vec![arch_h]));
        let b_res = host.export_gltf_glb_10d(&b_args).unwrap();
        let br = record(&b_res).unwrap();
        assert_eq!(br.get("mesh_count"), Some(&Value::U64(1)));
        assert_eq!(br.get("node_count"), Some(&Value::U64(2)));
        let b_glb = &host.workspace.encoded(br.get("asset").unwrap()).unwrap().bytes;
        let static_imported = import_glb_static_scene(b_glb, 1000, 1000).unwrap();
        assert_eq!(static_imported.mesh.triangles.len(), 2);
        assert!(static_imported
            .mesh
            .positions
            .iter()
            .any(|p| (p[0] - 5.0).abs() < 1e-4));
    }
}
