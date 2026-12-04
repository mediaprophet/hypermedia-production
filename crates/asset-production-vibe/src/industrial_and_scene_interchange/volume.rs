//! OpenVDB level-set leaves to v3 SDFB and full OpenUSD ASCII (`.usda`) export/import interchange.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{
    artifact::{AttributedMesh, FieldLattice},
    hmc_pack_and_diff::encoded_resource,
    qualia_symbolic_and_network_ops::ReceiptGraph,
    *,
};
use qualia_core_db::{
    container_10d::{
        sdf_brick_section as sdf, MaterialRecord, OpacityMode, ShadingModel, SubmeshRange,
    },
    q_hash,
    render::assets::{ImportedMesh, Mesh},
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

impl AssetHost<'_> {
    pub(crate) fn transcode_openusd_openvdb_alembic(&mut self, a: &Args) -> Result<Value, String> {
        let mode = text(required(a, "mode")?)?;
        match mode {
            "openvdb_levelset_leaf_arrays" => self.transcode_openvdb_leaves(a),
            "export_usda" => self.export_usda_scene(a),
            "import_usda" => self.import_usda_scene(a),
            other => Err(format!(
                "Unsupported mode '{other}'; expected 'openvdb_levelset_leaf_arrays', 'export_usda', or 'import_usda'"
            )),
        }
    }

    fn transcode_openvdb_leaves(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mode",
                "carrier_10d",
                "origin_m",
                "voxel_spacing_m",
                "quantization_m",
                "wall_iri",
                "lumen_iri",
                "leaves",
            ],
        )?;
        let leaves = list(required(a, "leaves")?)?;
        if !(1..=8_192).contains(&leaves.len()) {
            return Err("Supply 1 to 8,192 extracted 8³ level-set leaves".into());
        }
        let carrier_handle = required(a, "carrier_10d")?;
        let carrier = encoded_resource(self, carrier_handle)?;
        if carrier.kind != "10d" || carrier.bytes.len() > 32 * 1024 * 1024 {
            return Err("Expected a retained 10D carrier of at most 32 MiB".into());
        }
        let field_len = sdf::sdfb_openvdb_encoded_len(leaves.len()).map_err(|e| e.to_string())?;
        let base_size = carrier.bytes.len();
        self.charge(
            leaves.len() * 4_096 + base_size,
            leaves.len() * 4_096 + base_size * 3 + field_len * 2,
        )?;
        let carrier = encoded_resource(self, carrier_handle)?;
        let origin = vector::<3>(required(a, "origin_m")?)?;
        let spacing = vector::<3>(required(a, "voxel_spacing_m")?)?;
        let step = num(required(a, "quantization_m")?)? as f32;
        if origin.iter().any(|v| v.abs() > 1e6)
            || spacing.iter().any(|v| !(1e-6..=1e4).contains(v))
            || !(1e-12..=1.0).contains(&step)
        {
            return Err(
                "Invalid level-set grid origin, voxel spacing, or positive I16 quantum".into(),
            );
        }
        let wall_iri = text(required(a, "wall_iri")?)?;
        let lumen_iri = text(required(a, "lumen_iri")?)?;
        let wall = q_hash(wall_iri);
        let lumen = q_hash(lumen_iri);
        if wall == 0 || lumen == 0 || wall == lumen {
            return Err("Wall and lumen require distinct nonzero semantic identities".into());
        }
        let mut records = Vec::with_capacity(leaves.len());
        let mut minimum = [i32::MAX; 3];
        let mut maximum = [i32::MIN; 3];
        let mut max_error = 0.0_f64;
        let mut active = 0u64;
        for item in leaves {
            let leaf = record(item)?;
            fields(leaf, &["index_origin", "distances_m", "active_mask_le_hex"])?;
            let at = grid_coordinate(required(leaf, "index_origin")?)?;
            for axis in 0..3 {
                minimum[axis] = minimum[axis].min(at[axis]);
                maximum[axis] = maximum[axis].max(at[axis]);
            }
            let TypedArtifact::FieldLattice(lattice) =
                self.workspace.typed(required(leaf, "distances_m")?)?
            else {
                return Err("Leaf distances require a retained DenseF32 field lattice".into());
            };
            let FieldLattice::DenseF32 { axes, samples } = lattice.as_ref() else {
                return Err("Leaf distances require a retained DenseF32 field lattice".into());
            };
            if axes.as_slice() != [8, 8, 8] || samples.len() != sdf::SDFB_SAMPLES {
                return Err(
                    "Each leaf requires 512 Z-fast Float32 samples in [8,8,8] shape".into(),
                );
            }
            let mask = decode_mask(text(required(leaf, "active_mask_le_hex")?)?)?;
            active += mask.iter().map(|v| u64::from(v.count_ones())).sum::<u64>();
            let mut record = sdf::SdfBrickRecord {
                key: sdf::SdfBrickKey {
                    refinement_level: 0,
                    coordinate: [0; 3],
                },
                wall_semantic_id: wall,
                lumen_semantic_id: lumen,
                samples: [0; sdf::SDFB_SAMPLES],
                occupancy: [0; sdf::SDFB_OCCUPANCY_BYTES],
            };
            for (j, &v) in samples.iter().enumerate() {
                let bits = (f64::from(v) / f64::from(step)).round();
                if !(-32768.0..=32767.0).contains(&bits) {
                    return Err(
                        "Level-set sample is nonfinite or outside the I16 quantum range".into(),
                    );
                }
                let bits = bits as i16;
                let [x, y, z] = [j / 64, (j / 8) % 8, j % 8];
                let out = x + 8 * y + 64 * z;
                record.samples[out] = bits as u16;
                if v < 0.0 {
                    record.occupancy[out / 8] |= 1 << (out % 8);
                }
                max_error = max_error.max((f64::from(v) - f64::from(f32::from(bits) * step)).abs());
            }
            records.push((at, record, mask));
        }
        records.sort_unstable_by_key(|(at, _, _)| *at);
        if records.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err("Duplicate OpenVDB leaf origin".into());
        }
        let mut bricks = Vec::with_capacity(leaves.len());
        let mut masks = Vec::with_capacity(leaves.len());
        for (at, mut record, mask) in records {
            record.key.coordinate =
                std::array::from_fn(|axis| ((at[axis] - minimum[axis]) / 8) as u32);
            bricks.push(record);
            masks.push(mask);
        }
        let physical_origin =
            std::array::from_fn(|i| (origin[i] + f64::from(minimum[i]) * spacing[i]) as f32);
        if (0..3).any(|i| {
            let span = (f64::from(maximum[i]) + 7.0) * spacing[i];
            let magnitude = f64::from(physical_origin[i])
                .abs()
                .max((origin[i] + span).abs());
            magnitude * f64::from(f32::EPSILON) > spacing[i] / 8.0
        }) {
            return Err(
                "Recenter the level-set origin to preserve voxel spacing in the SDFB grid".into(),
            );
        }
        let grid = sdf::SdfBrickGrid {
            origin_m: physical_origin,
            voxel_spacing_m: spacing.map(|v| v as f32),
            base_bricks: std::array::from_fn(|i| ((maximum[i] - minimum[i]) / 8 + 1) as u32),
            encoding: sdf::SdfSampleEncoding::ScaledI16,
            meters_per_i16: step,
        };
        let mut bytes = vec![0; field_len];
        sdf::encode_sdfb_with_openvdb_active_masks_into(grid, &bricks, &masks, &mut bytes)
            .map_err(|e| e.to_string())?;
        let asset = sdf::seal_10d_with_sdfb(&carrier.bytes, &bytes, wall_iri, lumen_iri)?;
        let digest = format!("{:x}", Sha256::digest(&asset));
        let subject = format!("urn:qualia:sdfb-leaf-import:sha256:{digest}");
        let mut graph = ReceiptGraph::new(&subject);
        graph.fact(
            &subject,
            "urn:qualia:sdfb:layout",
            "urn:qualia:sdfb:v3:openvdb-mask-z-fast",
        )?;
        graph.fact(&subject, "urn:qualia:sdfb:wall", wall_iri)?;
        graph.fact(&subject, "urn:qualia:sdfb:lumen", lumen_iri)?;
        let receipt = graph.seal(self.limits.resource_bytes)?;
        Ok(Value::Record(Args::from([
            ("asset".into(), self.encode("10d", asset)?),
            ("field".into(), self.encode("sdfb", bytes)?),
            ("receipt".into(), self.encode("q42", receipt)?),
            ("leaf_count".into(), Value::U64(leaves.len() as u64)),
            ("active_count".into(), Value::U64(active)),
            ("max_distance_error_m".into(), Value::F64(max_error)),
        ])))
    }
}

fn grid_coordinate(value: &Value) -> Result<[i32; 3], String> {
    let components = list(value)?;
    if components.len() != 3 {
        return Err("Leaf origin requires three integer coordinates".into());
    }
    let mut origin = [0; 3];
    for (axis, component) in components.iter().enumerate() {
        let value = match component {
            Value::I64(value) => *value,
            Value::U64(value) => {
                i64::try_from(*value).map_err(|_| "Leaf coordinate exceeds signed range")?
            }
            _ => return Err("Leaf coordinate requires a signed integer".into()),
        };
        if !(-1_000_000..=1_000_000).contains(&value) || value % 8 != 0 {
            return Err("Leaf origins must be multiples of 8 in the bounded index frame".into());
        }
        origin[axis] = value as i32;
    }
    Ok(origin)
}

fn decode_mask(input: &str) -> Result<sdf::OpenVdbActiveMask, String> {
    let mut mask = [0; sdf::SDFB_OPENVDB_ACTIVE_MASK_BYTES];
    if input.len() != mask.len() * 2 {
        return Err("OpenVDB mask needs 128 hexadecimal digits".into());
    }
    for (byte, digits) in mask.iter_mut().zip(input.as_bytes().chunks_exact(2)) {
        let high = (digits[0] as char)
            .to_digit(16)
            .ok_or("Invalid hexadecimal mask")?;
        let low = (digits[1] as char)
            .to_digit(16)
            .ok_or("Invalid hexadecimal mask")?;
        *byte = (high * 16 + low) as u8;
    }
    Ok(mask)
}

// ─────────────────────────────────────────────────────────────────────────────
// OpenUSD ASCII (`.usda`) Exporter & Importer
// ─────────────────────────────────────────────────────────────────────────────

struct UsdaExportPart {
    name: String,
    material_name: String,
    positions: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Option<Vec<[f32; 2]>>,
    translation_m: [f64; 3],
    rotate_xyz_deg: [f64; 3],
    scale: [f64; 3],
    diffuse_color: [f32; 3],
    metallic: f32,
    roughness: f32,
    opacity: f32,
}

#[derive(Clone, Copy)]
struct Mat4x4([[f64; 4]; 4]);

impl Mat4x4 {
    fn identity() -> Self {
        Self([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn mul(&self, rhs: &Self) -> Self {
        let mut out = [[0.0f64; 4]; 4];
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] = (0..4).map(|k| self.0[r][k] * rhs.0[k][c]).sum();
            }
        }
        Self(out)
    }

    fn from_translation(t: [f64; 3]) -> Self {
        Self([
            [1.0, 0.0, 0.0, t[0]],
            [0.0, 1.0, 0.0, t[1]],
            [0.0, 0.0, 1.0, t[2]],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn from_scale(s: [f64; 3]) -> Self {
        Self([
            [s[0], 0.0, 0.0, 0.0],
            [0.0, s[1], 0.0, 0.0],
            [0.0, 0.0, s[2], 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn from_euler_xyz_deg(deg: [f64; 3]) -> Self {
        let rx = deg[0].to_radians();
        let ry = deg[1].to_radians();
        let rz = deg[2].to_radians();
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let (sz, cz) = rz.sin_cos();
        let mx = Self([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, cx, -sx, 0.0],
            [0.0, sx, cx, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let my = Self([
            [cy, 0.0, sy, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-sy, 0.0, cy, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let mz = Self([
            [cz, -sz, 0.0, 0.0],
            [sz, cz, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Extrinsic XYZ: Rz * Ry * Rx
        mz.mul(&my).mul(&mx)
    }

    fn from_quat_wxyz(w: f64, x: f64, y: f64, z: f64) -> Self {
        let len = (w * w + x * x + y * y + z * z).sqrt().max(1e-12);
        let (w, x, y, z) = (w / len, x / len, y / len, z / len);
        Self([
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - z * w),
                2.0 * (x * z + y * w),
                0.0,
            ],
            [
                2.0 * (x * y + z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - x * w),
                0.0,
            ],
            [
                2.0 * (x * z - y * w),
                2.0 * (y * z + x * w),
                1.0 - 2.0 * (x * x + y * y),
                0.0,
            ],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn transform_point(&self, p: [f64; 3]) -> [f64; 3] {
        [
            self.0[0][0] * p[0] + self.0[0][1] * p[1] + self.0[0][2] * p[2] + self.0[0][3],
            self.0[1][0] * p[0] + self.0[1][1] * p[1] + self.0[1][2] * p[2] + self.0[1][3],
            self.0[2][0] * p[0] + self.0[2][1] * p[1] + self.0[2][2] * p[2] + self.0[2][3],
        ]
    }

    fn transform_normal(&self, n: [f64; 3]) -> [f32; 3] {
        let r = [
            self.0[0][0] * n[0] + self.0[0][1] * n[1] + self.0[0][2] * n[2],
            self.0[1][0] * n[0] + self.0[1][1] * n[1] + self.0[1][2] * n[2],
            self.0[2][0] * n[0] + self.0[2][1] * n[1] + self.0[2][2] * n[2],
        ];
        let l = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if l > 1e-12 && l.is_finite() {
            [(r[0] / l) as f32, (r[1] / l) as f32, (r[2] / l) as f32]
        } else {
            [0.0, 1.0, 0.0]
        }
    }

    fn det3(&self) -> f64 {
        let a = self.0[0];
        let b = self.0[1];
        let c = self.0[2];
        a[0] * (b[1] * c[2] - b[2] * c[1])
            - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0])
    }
}

impl AssetHost<'_> {
    fn export_usda_scene(&mut self, a: &Args) -> Result<Value, String> {
        fields(
            a,
            &[
                "mode",
                "mesh",
                "nodes",
                "parts",
                "root_name",
                "up_axis",
                "meters_per_unit",
                "provenance_iri",
                "merge_coplanar_ngons",
            ],
        )?;
        let root_name = match a.get("root_name") {
            Some(v) => sanitize_usd_ident(text(v)?),
            None => "QualiaScene".to_string(),
        };
        let up_axis = match a.get("up_axis") {
            Some(v) => {
                let u = text(v)?;
                if u != "Y" && u != "Z" {
                    return Err("OpenUSD up_axis must be 'Y' or 'Z'".into());
                }
                u.to_string()
            }
            None => "Y".to_string(),
        };
        let meters_per_unit = number(a, "meters_per_unit", 1.0)?;
        if !meters_per_unit.is_finite() || !(1e-4..=1e3).contains(&meters_per_unit) {
            return Err("OpenUSD meters_per_unit must be in [1e-4, 1e3]".into());
        }
        let provenance_iri = a.get("provenance_iri").map(text).transpose()?;
        let merge_ngons = boolean(a, "merge_coplanar_ngons", true)?;

        let mut parts: Vec<UsdaExportPart> = Vec::new();
        if let Some(node_list) = a.get("nodes").or_else(|| a.get("parts")) {
            let items = list(node_list)?;
            if items.is_empty() || items.len() > 256 {
                return Err("export_usda expects 1..=256 entries in 'nodes'/'parts'".into());
            }
            for (idx, item) in items.iter().enumerate() {
                parts.push(extract_usda_part_item(self, idx, item)?);
            }
        } else if let Some(mesh_val) = a.get("mesh") {
            let mut rec = Args::new();
            rec.insert("mesh".into(), mesh_val.clone());
            rec.insert("name".into(), Value::String(format!("{root_name}_Mesh")));
            parts.push(extract_usda_part_item(self, 0, &Value::Record(rec))?);
        } else {
            return Err("export_usda requires 'mesh', 'nodes', or 'parts'".into());
        }

        let total_verts: usize = parts.iter().map(|p| p.positions.len()).sum();
        let total_tris: usize = parts.iter().map(|p| p.triangles.len()).sum();
        self.charge(
            total_verts * 24 + total_tris * 32 + 2048,
            total_verts * 128 + total_tris * 64 + 8192,
        )?;

        let inv_unit = (1.0 / meters_per_unit) as f32;
        let mut usda = String::with_capacity(total_verts * 48 + total_tris * 32 + 1024);
        let _ = writeln!(usda, "#usda 1.0\n(");
        let _ = writeln!(usda, "    defaultPrim = \"{root_name}\"");
        let _ = writeln!(usda, "    metersPerUnit = {meters_per_unit}");
        let _ = writeln!(usda, "    upAxis = \"{up_axis}\"");
        if let Some(prov) = provenance_iri {
            let escaped = escape_usda_string(prov);
            let _ = writeln!(
                usda,
                "    customLayerData = {{\n        string qualiaProvenance = \"{escaped}\"\n    }}"
            );
        }
        let _ = writeln!(usda, ")\n\ndef Xform \"{root_name}\"\n{{");

        // Materials scope
        let _ = writeln!(usda, "    def Scope \"Materials\"\n    {{");
        let mut emitted_mats: BTreeMap<String, usize> = BTreeMap::new();
        for (pi, part) in parts.iter().enumerate() {
            if emitted_mats.contains_key(&part.material_name) {
                continue;
            }
            emitted_mats.insert(part.material_name.clone(), pi);
            let mat = &part.material_name;
            let _ = writeln!(usda, "        def Material \"{mat}\"");
            let _ = writeln!(usda, "        {{");
            let _ = writeln!(
                usda,
                "            token outputs:surface.connect = </{root_name}/Materials/{mat}/PbrShader.outputs:surface>"
            );
            let _ = writeln!(usda, "            def Shader \"PbrShader\"");
            let _ = writeln!(usda, "            {{");
            let _ = writeln!(
                usda,
                "                uniform token info:id = \"UsdPreviewSurface\""
            );
            let _ = writeln!(
                usda,
                "                color3f inputs:diffuseColor = ({:.6}, {:.6}, {:.6})",
                part.diffuse_color[0], part.diffuse_color[1], part.diffuse_color[2]
            );
            let _ = writeln!(
                usda,
                "                float inputs:metallic = {:.6}",
                part.metallic
            );
            let _ = writeln!(
                usda,
                "                float inputs:roughness = {:.6}",
                part.roughness
            );
            let _ = writeln!(
                usda,
                "                float inputs:opacity = {:.6}",
                part.opacity
            );
            let _ = writeln!(usda, "                token outputs:surface");
            let _ = writeln!(usda, "            }}");
            let _ = writeln!(usda, "        }}");
        }
        let _ = writeln!(usda, "    }}\n");

        let mut total_face_count = 0usize;
        for part in &parts {
            let (face_counts, face_indices) = if merge_ngons {
                group_coplanar_usda_faces(&part.positions, &part.triangles)
            } else {
                (
                    vec![3u32; part.triangles.len()],
                    part.triangles.iter().flatten().copied().collect(),
                )
            };
            total_face_count += face_counts.len();

            let has_xform = part.translation_m.iter().any(|&v| v.abs() > 1e-12)
                || part.rotate_xyz_deg.iter().any(|&v| v.abs() > 1e-12)
                || part.scale.iter().any(|&v| (v - 1.0).abs() > 1e-12);
            let indent = if has_xform {
                let _ = writeln!(usda, "    def Xform \"{}_xform\"\n    {{", part.name);
                let _ = writeln!(
                    usda,
                    "        double3 xformOp:translate = ({:.6}, {:.6}, {:.6})",
                    part.translation_m[0] / meters_per_unit,
                    part.translation_m[1] / meters_per_unit,
                    part.translation_m[2] / meters_per_unit
                );
                let _ = writeln!(
                    usda,
                    "        float3 xformOp:rotateXYZ = ({:.6}, {:.6}, {:.6})",
                    part.rotate_xyz_deg[0], part.rotate_xyz_deg[1], part.rotate_xyz_deg[2]
                );
                let _ = writeln!(
                    usda,
                    "        float3 xformOp:scale = ({:.6}, {:.6}, {:.6})",
                    part.scale[0], part.scale[1], part.scale[2]
                );
                let _ = writeln!(
                    usda,
                    "        uniform token[] xformOpOrder = [\"xformOp:translate\", \"xformOp:rotateXYZ\", \"xformOp:scale\"]"
                );
                "        "
            } else {
                "    "
            };

            let _ = writeln!(
                usda,
                "{indent}def Mesh \"{}\" (\n{indent}    prepend apiSchemas = [\"MaterialBindingAPI\"]\n{indent})\n{indent}{{",
                part.name
            );
            let _ = writeln!(
                usda,
                "{indent}    rel material:binding = </{root_name}/Materials/{}>",
                part.material_name
            );

            let _ = write!(usda, "{indent}    int[] faceVertexCounts = [");
            for (i, c) in face_counts.iter().enumerate() {
                if i > 0 {
                    usda.push_str(", ");
                }
                let _ = write!(usda, "{c}");
            }
            usda.push_str("]\n");

            let _ = write!(usda, "{indent}    int[] faceVertexIndices = [");
            for (i, idx) in face_indices.iter().enumerate() {
                if i > 0 {
                    usda.push_str(", ");
                }
                let _ = write!(usda, "{idx}");
            }
            usda.push_str("]\n");

            let _ = write!(usda, "{indent}    point3f[] points = [");
            for (i, p) in part.positions.iter().enumerate() {
                if i > 0 {
                    usda.push_str(", ");
                }
                let _ = write!(
                    usda,
                    "({:.6}, {:.6}, {:.6})",
                    p[0] * inv_unit,
                    p[1] * inv_unit,
                    p[2] * inv_unit
                );
            }
            usda.push_str("]\n");

            let _ = write!(usda, "{indent}    normal3f[] normals = [");
            for (i, n) in part.normals.iter().enumerate() {
                if i > 0 {
                    usda.push_str(", ");
                }
                let _ = write!(usda, "({:.6}, {:.6}, {:.6})", n[0], n[1], n[2]);
            }
            let _ = writeln!(
                usda,
                "] (\n{indent}        interpolation = \"vertex\"\n{indent}    )"
            );

            if let Some(uvs) = &part.uvs {
                if uvs.len() == part.positions.len() {
                    let _ = write!(usda, "{indent}    texCoord2f[] primvars:st = [");
                    for (i, uv) in uvs.iter().enumerate() {
                        if i > 0 {
                            usda.push_str(", ");
                        }
                        let _ = write!(usda, "({:.6}, {:.6})", uv[0], uv[1]);
                    }
                    let _ = writeln!(
                        usda,
                        "] (\n{indent}        interpolation = \"vertex\"\n{indent}    )"
                    );
                }
            }

            let _ = writeln!(usda, "{indent}}}");
            if has_xform {
                let _ = writeln!(usda, "    }}");
            }
        }
        let _ = writeln!(usda, "}}");

        let out_bytes = usda.into_bytes();
        let digest = format!("{:x}", Sha256::digest(&out_bytes));
        let subj = format!("urn:qualia:usda-export:sha256:{digest}");
        let mut receipt = ReceiptGraph::new("urn:qualia:openusd-usda:v1");
        receipt.fact(
            &subj,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            "https://qualiadb.org/ontology/interchange#OpenUsdAsciiExport",
        )?;
        if let Some(prov) = provenance_iri {
            receipt.fact(&subj, "http://www.w3.org/ns/prov#wasDerivedFrom", prov)?;
        }
        let q42 = receipt.seal(self.limits.resource_bytes.min(4 * 1024 * 1024))?;
        let asset = self.encode("usda", out_bytes)?;
        let receipt_h = self.encode("q42", q42)?;
        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset),
            ("receipt".into(), receipt_h),
            ("part_count".into(), Value::U64(parts.len() as u64)),
            ("face_count".into(), Value::U64(total_face_count as u64)),
            ("vertex_count".into(), Value::U64(total_verts as u64)),
            ("usda_sha256".into(), Value::String(digest)),
        ])))
    }

    fn import_usda_scene(&mut self, a: &Args) -> Result<Value, String> {
        fields(a, &["mode", "usda", "source", "input"])?;
        let raw_bytes: Vec<u8> = if let Some(v) = a.get("usda") {
            match v {
                Value::String(s) => s.as_bytes().to_vec(),
                _ => encoded_resource(self, v)?.bytes.clone(),
            }
        } else if let Some(v) = a.get("source") {
            encoded_resource(self, v)?.bytes.clone()
        } else if let Some(v) = a.get("input") {
            let key = text(v)?;
            self.inputs
                .iter()
                .find(|r| r.key == key)
                .ok_or_else(|| format!("Unknown retained input key '{key}'"))?
                .bytes
                .clone()
        } else {
            return Err("import_usda requires one of 'usda', 'source', or 'input'".into());
        };

        if raw_bytes.len() > self.limits.resource_bytes {
            return Err("OpenUSD ASCII source exceeds workspace resource byte limit".into());
        }
        self.charge(
            raw_bytes.len() * 6 + 2048,
            raw_bytes.len() * 8 + 16384,
        )?;
        let src_text = std::str::from_utf8(&raw_bytes)
            .map_err(|_| "OpenUSD .usda input must be valid UTF-8".to_string())?;
        let parsed = parse_usda_document(src_text)?;
        if parsed.meshes.is_empty() {
            return Err("OpenUSD .usda document contained no valid Mesh prims".into());
        }

        let mut merged_positions: Vec<[f32; 3]> = Vec::new();
        let mut merged_triangles: Vec<[u32; 3]> = Vec::new();
        let mut merged_normals: Vec<[f32; 3]> = Vec::new();
        let mut merged_uvs: Vec<[f32; 2]> = Vec::new();
        let mut materials: Vec<MaterialRecord> = Vec::new();
        let mut submeshes: Vec<SubmeshRange> = Vec::new();
        let mut mat_path_to_id: BTreeMap<String, u64> = BTreeMap::new();
        let mut saw_any_uv = false;
        let mut saw_any_normals = false;

        for mat in &parsed.materials {
            let id = q_hash(&mat.path).max(1) + materials.len() as u64;
            let mut rec = MaterialRecord::legacy_default();
            rec.id = id;
            rec.shading_model = ShadingModel::MetallicRoughness;
            rec.base_color = [
                mat.diffuse_color[0],
                mat.diffuse_color[1],
                mat.diffuse_color[2],
                mat.opacity,
            ];
            rec.metallic = mat.metallic;
            rec.roughness = mat.roughness;
            if mat.opacity < 0.999 {
                rec.opacity_mode = OpacityMode::Blend;
            }
            mat_path_to_id.insert(mat.path.clone(), id);
            materials.push(rec);
        }
        if materials.is_empty() {
            let mut def_mat = MaterialRecord::legacy_default();
            def_mat.id = 1;
            materials.push(def_mat);
        }
        let default_mat_id = materials[0].id;

        for mesh_prim in &parsed.meshes {
            if mesh_prim.points.is_empty() || mesh_prim.face_counts.is_empty() {
                continue;
            }
            let base_v = merged_positions.len() as u32;
            let first_idx = (merged_triangles.len() * 3) as u32;
            let flip_winding = mesh_prim.world_transform.det3() < 0.0;

            let world_pts_f64: Vec<[f64; 3]> = mesh_prim
                .points
                .iter()
                .map(|p| {
                    let wp = mesh_prim.world_transform.transform_point(*p);
                    [
                        wp[0] * parsed.meters_per_unit,
                        wp[1] * parsed.meters_per_unit,
                        wp[2] * parsed.meters_per_unit,
                    ]
                })
                .collect();
            for p in &world_pts_f64 {
                merged_positions.push([p[0] as f32, p[1] as f32, p[2] as f32]);
            }

            let mut local_tris: Vec<[u32; 3]> = Vec::new();
            let mut cursor = 0usize;
            for &fc in &mesh_prim.face_counts {
                let count = fc as usize;
                let end = cursor
                    .checked_add(count)
                    .ok_or("OpenUSD faceVertexIndices overflow")?;
                if end > mesh_prim.face_indices.len() {
                    return Err("OpenUSD faceVertexCounts sum exceeds faceVertexIndices".into());
                }
                if count >= 3 {
                    let poly = &mesh_prim.face_indices[cursor..end];
                    for &vi in poly {
                        if (vi as usize) >= world_pts_f64.len() {
                            return Err("OpenUSD faceVertexIndex out of range".into());
                        }
                    }
                    let poly_pts: Vec<[f64; 3]> =
                        poly.iter().map(|&vi| world_pts_f64[vi as usize]).collect();
                    let local_tri_ids = triangulate_usda_ngon_ear_clip(&poly_pts);
                    for t in local_tri_ids {
                        let mut glob = [
                            base_v + poly[t[0]],
                            base_v + poly[t[1]],
                            base_v + poly[t[2]],
                        ];
                        if flip_winding {
                            glob.swap(1, 2);
                        }
                        local_tris.push(glob);
                    }
                }
                cursor = end;
            }
            if local_tris.is_empty() {
                continue;
            }
            merged_triangles.extend_from_slice(&local_tris);

            let nv_local = world_pts_f64.len();
            if mesh_prim.normals.len() == nv_local {
                saw_any_normals = true;
                for n in &mesh_prim.normals {
                    merged_normals.push(mesh_prim.world_transform.transform_normal(*n));
                }
            } else {
                let local_pos_f32: Vec<[f32; 3]> = world_pts_f64
                    .iter()
                    .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                    .collect();
                let zero_based_tris: Vec<[u32; 3]> = local_tris
                    .iter()
                    .map(|t| [t[0] - base_v, t[1] - base_v, t[2] - base_v])
                    .collect();
                merged_normals.extend(compute_vertex_normals_f32(&local_pos_f32, &zero_based_tris));
            }

            if mesh_prim.uvs.len() == nv_local {
                saw_any_uv = true;
                for uv in &mesh_prim.uvs {
                    merged_uvs.push([uv[0] as f32, uv[1] as f32]);
                }
            } else {
                merged_uvs.extend(std::iter::repeat([0.0f32, 0.0]).take(nv_local));
            }

            let mat_id = mesh_prim
                .material_binding
                .as_ref()
                .and_then(|p| mat_path_to_id.get(p).copied())
                .unwrap_or(default_mat_id);
            submeshes.push(SubmeshRange {
                first_index: first_idx,
                index_count: (local_tris.len() * 3) as u32,
                material_id: mat_id,
                semantic_id: q_hash(&mesh_prim.path),
            });
        }

        if merged_positions.is_empty() || merged_triangles.is_empty() {
            return Err("OpenUSD .usda import produced no triangles".into());
        }

        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &merged_positions {
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        let v_count = merged_positions.len();
        let t_count = merged_triangles.len();
        let mesh_handle = self.admit_artifact(TypedArtifact::AttributedMesh(Arc::new(
            AttributedMesh {
                surface: ImportedMesh {
                    mesh: Mesh {
                        positions: merged_positions,
                        triangles: merged_triangles,
                        min,
                        max,
                    },
                    normals: saw_any_normals.then_some(merged_normals),
                    tangents: None,
                    texture_coordinates_0: saw_any_uv.then_some(merged_uvs),
                    materials: materials.clone(),
                    texture_dependencies: Vec::new(),
                    submeshes,
                },
                uv1: Vec::new(),
                vertex_colors: Vec::new(),
                skin_weights: Vec::new(),
                morph_targets: Arc::from(Vec::new()),
                protected_faces: Vec::new(),
            },
        )))?;

        let digest = format!("{:x}", Sha256::digest(&raw_bytes));
        let subj = format!("urn:qualia:usda-import:sha256:{digest}");
        let mut receipt = ReceiptGraph::new("urn:qualia:openusd-usda:v1");
        receipt.fact(
            &subj,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            "https://qualiadb.org/ontology/interchange#OpenUsdAsciiImport",
        )?;
        let q42 = receipt.seal(self.limits.resource_bytes.min(4 * 1024 * 1024))?;
        let receipt_h = self.encode("q42", q42)?;

        Ok(Value::Record(BTreeMap::from([
            ("mesh".into(), mesh_handle),
            ("receipt".into(), receipt_h),
            ("part_count".into(), Value::U64(parsed.meshes.len() as u64)),
            ("vertex_count".into(), Value::U64(v_count as u64)),
            ("triangle_count".into(), Value::U64(t_count as u64)),
            ("material_count".into(), Value::U64(materials.len() as u64)),
            ("meters_per_unit".into(), Value::F64(parsed.meters_per_unit)),
            ("up_axis".into(), Value::String(parsed.up_axis)),
            ("source_sha256".into(), Value::String(digest)),
        ])))
    }
}

fn sanitize_usd_ident(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if out.is_empty() || out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

fn escape_usda_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

fn extract_usda_part_item(
    host: &AssetHost<'_>,
    idx: usize,
    item: &Value,
) -> Result<UsdaExportPart, String> {
    let rec = record(item)?;
    let (
        mesh_val,
        name,
        mat_name_opt,
        translation_m,
        rotate_xyz_deg,
        scale,
        diffuse_override,
        metallic_override,
        roughness_override,
    ) = if rec.contains_key("handle") && rec.contains_key("type") {
        (
            item,
            format!("part_{idx}"),
            None,
            [0.0; 3],
            [0.0; 3],
            [1.0; 3],
            None,
            None,
            None,
        )
    } else {
        fields(
            rec,
            &[
                "mesh",
                "name",
                "material_name",
                "translation_m",
                "rotation_deg",
                "rotation_euler_deg",
                "scale",
                "color",
                "diffuse_color",
                "metallic",
                "roughness",
            ],
        )?;
        let mv = required(rec, "mesh")?;
        let nm = rec
            .get("name")
            .map(text)
            .transpose()?
            .map(sanitize_usd_ident)
            .unwrap_or_else(|| format!("part_{idx}"));
        let mn = rec
            .get("material_name")
            .map(text)
            .transpose()?
            .map(sanitize_usd_ident);
        let tr = rec
            .get("translation_m")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or([0.0; 3]);
        let rot = match rec.get("rotation_deg").or_else(|| rec.get("rotation_euler_deg")) {
            Some(v) => vector::<3>(v)?,
            None => [0.0; 3],
        };
        let sc = rec
            .get("scale")
            .map(vector::<3>)
            .transpose()?
            .unwrap_or([1.0; 3]);
        let col = match rec.get("diffuse_color").or_else(|| rec.get("color")) {
            Some(v) => {
                let c = vector::<3>(v)?;
                Some([
                    c[0].clamp(0.0, 1.0) as f32,
                    c[1].clamp(0.0, 1.0) as f32,
                    c[2].clamp(0.0, 1.0) as f32,
                ])
            }
            None => None,
        };
        let met = rec
            .get("metallic")
            .map(|v| Ok::<f32, String>(num(v)?.clamp(0.0, 1.0) as f32))
            .transpose()?;
        let rgh = rec
            .get("roughness")
            .map(|v| Ok::<f32, String>(num(v)?.clamp(0.0, 1.0) as f32))
            .transpose()?;
        (mv, nm, mn, tr, rot, sc, col, met, rgh)
    };

    let (positions, triangles, authored_normals, uvs, mat_opt) =
        if let Ok(TypedArtifact::AttributedMesh(am)) = host.workspace.typed(mesh_val) {
            let s = &am.surface;
            (
                s.mesh.positions.clone(),
                s.mesh.triangles.clone(),
                s.normals.clone(),
                s.texture_coordinates_0.clone(),
                s.materials.first().copied(),
            )
        } else if let Ok(Artifact::Mesh(m)) = host.workspace.get(mesh_val) {
            let h = integer(required(record(mesh_val)?, "handle")?, "handle")?;
            if let Some(Some(imp)) = host.workspace.imported.get(h) {
                (
                    imp.mesh.positions.clone(),
                    imp.mesh.triangles.clone(),
                    imp.normals.clone(),
                    imp.texture_coordinates_0.clone(),
                    imp.materials.first().copied(),
                )
            } else {
                (m.positions.clone(), m.triangles.clone(), None, None, None)
            }
        } else {
            return Err("USDA export requires a valid mesh or attributed_mesh handle".into());
        };

    if positions.is_empty() || triangles.is_empty() {
        return Err("USDA export mesh cannot be empty".into());
    }
    let normals = match authored_normals {
        Some(ns) if ns.len() == positions.len() => ns,
        _ => compute_vertex_normals_f32(&positions, &triangles),
    };
    let diffuse_color = diffuse_override.unwrap_or_else(|| {
        mat_opt
            .map(|m| [m.base_color[0], m.base_color[1], m.base_color[2]])
            .unwrap_or([0.78, 0.80, 0.84])
    });
    let metallic = metallic_override.unwrap_or_else(|| mat_opt.map(|m| m.metallic).unwrap_or(0.0));
    let roughness =
        roughness_override.unwrap_or_else(|| mat_opt.map(|m| m.roughness).unwrap_or(0.5));
    let opacity = mat_opt.map(|m| m.base_color[3]).unwrap_or(1.0);
    let material_name = mat_name_opt.unwrap_or_else(|| format!("Mat_{name}"));

    Ok(UsdaExportPart {
        name,
        material_name,
        positions,
        triangles,
        normals,
        uvs,
        translation_m,
        rotate_xyz_deg,
        scale,
        diffuse_color,
        metallic,
        roughness,
        opacity,
    })
}

fn compute_vertex_normals_f32(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let mut acc = vec![[0.0f64; 3]; positions.len()];
    for t in triangles {
        let [i0, i1, i2] = [t[0] as usize, t[1] as usize, t[2] as usize];
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let p0 = positions[i0].map(f64::from);
        let p1 = positions[i1].map(f64::from);
        let p2 = positions[i2].map(f64::from);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let c = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for &idx in &[i0, i1, i2] {
            for k in 0..3 {
                acc[idx][k] += c[k];
            }
        }
    }
    acc.into_iter()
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

/// Groups adjacent coplanar triangles without internal holes into clean N-gons for `.usda`.
fn group_coplanar_usda_faces(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> (Vec<u32>, Vec<u32>) {
    let nf = triangles.len();
    let mut normals = Vec::with_capacity(nf);
    let mut adj: BTreeMap<(u32, u32), Vec<(usize, u32, u32)>> = BTreeMap::new();
    for (fi, &t) in triangles.iter().enumerate() {
        let p = t.map(|i| positions[i as usize].map(f64::from));
        let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let c = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let l = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt().max(1e-18);
        let n = [c[0] / l, c[1] / l, c[2] / l];
        normals.push(n);
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            let key = (a.min(b), a.max(b));
            adj.entry(key).or_default().push((fi, a, b));
        }
    }

    let mut neighbors = vec![Vec::new(); nf];
    for inc in adj.values() {
        if inc.len() == 2 {
            let (f0, a0, b0) = inc[0];
            let (f1, a1, b1) = inc[1];
            if a0 == b1 && b0 == a1 {
                let d = normals[f0][0] * normals[f1][0]
                    + normals[f0][1] * normals[f1][1]
                    + normals[f0][2] * normals[f1][2];
                if d > 0.99998 {
                    let p0 = positions[triangles[f0][0] as usize].map(f64::from);
                    let p1 = positions[triangles[f1][0] as usize].map(f64::from);
                    let dist = ((p1[0] - p0[0]) * normals[f0][0]
                        + (p1[1] - p0[1]) * normals[f0][1]
                        + (p1[2] - p0[2]) * normals[f0][2])
                        .abs();
                    if dist < 1e-5 {
                        neighbors[f0].push(f1);
                        neighbors[f1].push(f0);
                    }
                }
            }
        }
    }

    let mut visited = vec![false; nf];
    let mut counts = Vec::new();
    let mut indices = Vec::new();
    for start in 0..nf {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        let mut comp = vec![start];
        let mut head = 0;
        while head < comp.len() {
            let cur = comp[head];
            head += 1;
            for &nb in &neighbors[cur] {
                if !visited[nb] {
                    visited[nb] = true;
                    comp.push(nb);
                }
            }
        }
        if comp.len() == 1 {
            let t = triangles[start];
            counts.push(3);
            indices.extend_from_slice(&t);
            continue;
        }
        // Extract boundary half-edges not canceled inside component.
        let mut dir_count: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for &fi in &comp {
            let t = triangles[fi];
            for k in 0..3 {
                let u = t[k];
                let v = t[(k + 1) % 3];
                if let Some(c) = dir_count.get_mut(&(v, u)) {
                    if *c > 0 {
                        *c -= 1;
                        if *c == 0 {
                            dir_count.remove(&(v, u));
                        }
                        continue;
                    }
                }
                *dir_count.entry((u, v)).or_insert(0) += 1;
            }
        }
        let mut out_map: BTreeMap<u32, u32> = BTreeMap::new();
        let mut valid_loop = !dir_count.is_empty();
        for (&(u, v), &cnt) in &dir_count {
            if cnt != 1 || out_map.insert(u, v).is_some() {
                valid_loop = false;
                break;
            }
        }
        if valid_loop && out_map.len() >= 3 {
            let first = *out_map.keys().next().unwrap();
            let mut ring = Vec::with_capacity(out_map.len());
            let mut cur = first;
            for _ in 0..out_map.len() {
                ring.push(cur);
                if let Some(&nx) = out_map.get(&cur) {
                    cur = nx;
                } else {
                    valid_loop = false;
                    break;
                }
            }
            if valid_loop && cur == first && ring.len() == out_map.len() {
                counts.push(ring.len() as u32);
                indices.extend_from_slice(&ring);
                continue;
            }
        }
        for fi in comp {
            counts.push(3);
            indices.extend_from_slice(&triangles[fi]);
        }
    }
    (counts, indices)
}

struct UsdaMaterialSpec {
    path: String,
    diffuse_color: [f32; 3],
    metallic: f32,
    roughness: f32,
    opacity: f32,
}

struct UsdaMeshPrim {
    path: String,
    points: Vec<[f64; 3]>,
    face_counts: Vec<u32>,
    face_indices: Vec<u32>,
    normals: Vec<[f64; 3]>,
    uvs: Vec<[f64; 2]>,
    material_binding: Option<String>,
    world_transform: Mat4x4,
}

struct ParsedUsdaDocument {
    up_axis: String,
    meters_per_unit: f64,
    materials: Vec<UsdaMaterialSpec>,
    meshes: Vec<UsdaMeshPrim>,
}

fn parse_usda_document(src: &str) -> Result<ParsedUsdaDocument, String> {
    let trimmed = src.trim_start_matches('\u{feff}').trim_start();
    if !trimmed.starts_with("#usda 1.0") {
        return Err("Expected '#usda 1.0' OpenUSD ASCII header".into());
    }
    let clean = strip_usda_comments(src);
    let mut up_axis = "Y".to_string();
    let mut meters_per_unit = 1.0f64;

    // Layer header metadata: #usda 1.0 ( ... )
    let mut pos = clean
        .find("#usda 1.0")
        .map(|i| i + 9)
        .unwrap_or(0);
    pos = skip_ws(&clean, pos);
    if clean.as_bytes().get(pos) == Some(&b'(') {
        let end = find_matching_delim(&clean, pos, b'(', b')')?;
        let meta = &clean[pos + 1..end];
        if let Some(u) = extract_usda_quoted_prop(meta, "upAxis") {
            up_axis = u;
        }
        if let Some(m) = extract_usda_scalar_prop(meta, "metersPerUnit") {
            if m.is_finite() && m > 0.0 {
                meters_per_unit = m;
            }
        }
        pos = end + 1;
    }

    let mut materials = Vec::new();
    let mut meshes = Vec::new();
    parse_usda_prim_children(
        &clean,
        &mut pos,
        "",
        Mat4x4::identity(),
        &mut materials,
        &mut meshes,
    )?;

    Ok(ParsedUsdaDocument {
        up_axis,
        meters_per_unit,
        materials,
        meshes,
    })
}

fn strip_usda_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut in_quotes = false;
    let mut escape = false;
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut kept_header = false;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_quotes {
            out.push(ch as char);
            if escape {
                escape = false;
            } else if ch == b'\\' {
                escape = true;
            } else if ch == b'"' {
                in_quotes = false;
            }
            i += 1;
        } else if ch == b'"' {
            in_quotes = true;
            out.push('"');
            i += 1;
        } else if ch == b'#' {
            if !kept_header && src[i..].starts_with("#usda 1.0") {
                out.push_str("#usda 1.0");
                kept_header = true;
                i += 9;
                continue;
            }
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else {
            out.push(ch as char);
            i += 1;
        }
    }
    out
}

fn skip_ws(s: &str, mut pos: usize) -> usize {
    let b = s.as_bytes();
    while pos < b.len() && (b[pos].is_ascii_whitespace() || b[pos] == b';') {
        pos += 1;
    }
    pos
}

fn find_matching_delim(s: &str, open_pos: usize, open_b: u8, close_b: u8) -> Result<usize, String> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut i = open_pos;
    let mut in_quotes = false;
    let mut escape = false;
    while i < b.len() {
        let c = b[i];
        if in_quotes {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == b'"' {
                in_quotes = false;
            }
        } else if c == b'"' {
            in_quotes = true;
        } else if c == open_b {
            depth += 1;
        } else if c == close_b {
            depth -= 1;
            if depth == 0 {
                return Ok(i);
            }
        }
        i += 1;
    }
    Err(format!(
        "Unclosed '{}' in OpenUSD ASCII file",
        close_b as char
    ))
}

fn parse_usda_prim_children(
    s: &str,
    pos: &mut usize,
    parent_path: &str,
    parent_xform: Mat4x4,
    materials: &mut Vec<UsdaMaterialSpec>,
    meshes: &mut Vec<UsdaMeshPrim>,
) -> Result<(), String> {
    while *pos < s.len() {
        *pos = skip_ws(s, *pos);
        if *pos >= s.len() || s.as_bytes()[*pos] == b'}' {
            break;
        }
        if let Some(rest) = s[*pos..].strip_prefix("def ") {
            let _ = rest;
            *pos += 4;
            *pos = skip_ws(s, *pos);
            let type_start = *pos;
            while *pos < s.len()
                && !s.as_bytes()[*pos].is_ascii_whitespace()
                && s.as_bytes()[*pos] != b'"'
            {
                *pos += 1;
            }
            let prim_type = &s[type_start..*pos];
            *pos = skip_ws(s, *pos);
            let prim_name = if s.as_bytes().get(*pos) == Some(&b'"') {
                parse_quoted_literal(s, pos)?
            } else {
                "Unnamed".to_string()
            };
            let prim_path = format!("{parent_path}/{prim_name}");
            *pos = skip_ws(s, *pos);
            // Optional metadata (...) before { ... }
            if s.as_bytes().get(*pos) == Some(&b'(') {
                let end = find_matching_delim(s, *pos, b'(', b')')?;
                *pos = end + 1;
                *pos = skip_ws(s, *pos);
            }
            if s.as_bytes().get(*pos) != Some(&b'{') {
                return Err(format!("Expected '{{' opening body for prim {prim_path}"));
            }
            let body_end = find_matching_delim(s, *pos, b'{', b'}')?;
            let body = &s[*pos + 1..body_end];
            *pos = body_end + 1;

            if prim_type == "Material" {
                let mat = parse_usda_material(&prim_path, body);
                materials.push(mat);
            } else {
                let local_xf = parse_usda_xform_ops(body)?;
                let world_xf = parent_xform.mul(&local_xf);
                if prim_type == "Mesh" {
                    if let Some(m) = parse_usda_mesh_body(&prim_path, body, world_xf)? {
                        meshes.push(m);
                    }
                }
                let mut child_pos = 0usize;
                parse_usda_prim_children(
                    body,
                    &mut child_pos,
                    &prim_path,
                    world_xf,
                    materials,
                    meshes,
                )?;
            }
        } else {
            // Skip attribute / relationship / statement inside current block until newline or closing bracket/brace.
            advance_past_statement(s, pos)?;
        }
    }
    Ok(())
}

fn advance_past_statement(s: &str, pos: &mut usize) -> Result<(), String> {
    let b = s.as_bytes();
    let mut in_quotes = false;
    let mut escape = false;
    let mut brace_or_bracket = 0i32;
    let mut paren = 0i32;
    while *pos < b.len() {
        let c = b[*pos];
        if in_quotes {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == b'"' {
                in_quotes = false;
            }
        } else {
            match c {
                b'"' => in_quotes = true,
                b'[' => brace_or_bracket += 1,
                b']' => brace_or_bracket -= 1,
                b'(' => paren += 1,
                b')' => paren -= 1,
                b'{' => {
                    let end = find_matching_delim(s, *pos, b'{', b'}')?;
                    *pos = end + 1;
                    return Ok(());
                }
                b'}' if brace_or_bracket <= 0 && paren <= 0 => {
                    return Ok(());
                }
                b'\n' | b';' if brace_or_bracket <= 0 && paren <= 0 => {
                    *pos += 1;
                    return Ok(());
                }
                _ => {}
            }
        }
        *pos += 1;
    }
    Ok(())
}

fn parse_quoted_literal(s: &str, pos: &mut usize) -> Result<String, String> {
    let b = s.as_bytes();
    if b.get(*pos) != Some(&b'"') {
        return Err("Expected '\"' in OpenUSD identifier".into());
    }
    *pos += 1;
    let mut out = String::new();
    let mut escape = false;
    while *pos < b.len() {
        let c = b[*pos];
        *pos += 1;
        if escape {
            out.push(c as char);
            escape = false;
        } else if c == b'\\' {
            escape = true;
        } else if c == b'"' {
            return Ok(out);
        } else {
            out.push(c as char);
        }
    }
    Err("Unterminated quoted string in OpenUSD ASCII".into())
}

fn extract_usda_quoted_prop(block: &str, key: &str) -> Option<String> {
    let idx = block.find(key)?;
    let rest = &block[idx + key.len()..];
    let eq = rest.find('=')?;
    let mut after = rest[eq + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    after = &after[1..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

fn extract_usda_scalar_prop(block: &str, key: &str) -> Option<f64> {
    let idx = block.find(key)?;
    let rest = &block[idx + key.len()..];
    let eq = rest.find('=')?;
    let after = rest[eq + 1..].trim_start();
    let token_end = after
        .find(|c: char| c.is_ascii_whitespace() || c == ',' || c == ')' || c == '}')
        .unwrap_or(after.len());
    after[..token_end].parse::<f64>().ok()
}

fn extract_usda_rel_prop(block: &str, key: &str) -> Option<String> {
    let idx = block.find(key)?;
    let rest = &block[idx + key.len()..];
    let eq = rest.find('=')?;
    let after = rest[eq + 1..].trim_start();
    let open = after.find('<')?;
    let close = after[open + 1..].find('>')?;
    Some(after[open + 1..open + 1 + close].trim().to_string())
}

fn find_attr_value<'a>(body: &'a str, attr_name: &str) -> Option<&'a str> {
    let mut search_from = 0usize;
    while let Some(rel) = body[search_from..].find(attr_name) {
        let idx = search_from + rel;
        let before_ok = idx == 0
            || body.as_bytes()[idx - 1].is_ascii_whitespace()
            || body.as_bytes()[idx - 1] == b':';
        let after = &body[idx + attr_name.len()..];
        let trimmed = after.trim_start();
        if before_ok && trimmed.starts_with('=') {
            return Some(trimmed[1..].trim_start());
        }
        search_from = idx + attr_name.len();
    }
    None
}

fn parse_usda_tuple_nums(after_eq: &str) -> Result<Vec<f64>, String> {
    let trimmed = after_eq.trim_start();
    let open = trimmed
        .find('(')
        .ok_or("Expected '(' for OpenUSD tuple value")?;
    let close = find_matching_delim(trimmed, open, b'(', b')')?;
    let inner = &trimmed[open + 1..close];
    let mut out = Vec::new();
    for tok in inner.split(|c: char| c == ',' || c.is_ascii_whitespace() || c == '(' || c == ')') {
        if !tok.is_empty() {
            let v = tok
                .parse::<f64>()
                .map_err(|_| format!("Invalid OpenUSD numeric component '{tok}'"))?;
            if !v.is_finite() {
                return Err("Non-finite OpenUSD transform/vector value".into());
            }
            out.push(v);
        }
    }
    Ok(out)
}

fn parse_usda_array_slice<'a>(body: &'a str, attr_name: &str) -> Result<Option<&'a str>, String> {
    let Some(after_eq) = find_attr_value(body, attr_name) else {
        return Ok(None);
    };
    let trimmed = after_eq.trim_start();
    let Some(open) = trimmed.find('[') else {
        return Ok(None);
    };
    // Ensure '[' appears before any newline unrelated to the value.
    if !trimmed[..open].trim().is_empty() {
        return Ok(None);
    }
    let close = find_matching_delim(trimmed, open, b'[', b']')?;
    Ok(Some(&trimmed[open + 1..close]))
}

fn parse_usda_u32_array(slice: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for tok in slice.split(|c: char| c == ',' || c.is_ascii_whitespace()) {
        if !tok.is_empty() {
            let v = tok
                .parse::<u32>()
                .map_err(|_| format!("Invalid OpenUSD integer '{tok}'"))?;
            out.push(v);
        }
    }
    Ok(out)
}

fn parse_usda_tuple3_array(slice: &str) -> Result<Vec<[f64; 3]>, String> {
    let nums = parse_flat_float_tuples(slice)?;
    if nums.len() % 3 != 0 {
        return Err("OpenUSD point3f[]/normal3f[] array component count is not a multiple of 3".into());
    }
    Ok(nums.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
}

fn parse_usda_tuple2_array(slice: &str) -> Result<Vec<[f64; 2]>, String> {
    let nums = parse_flat_float_tuples(slice)?;
    if nums.len() % 2 != 0 {
        return Err("OpenUSD texCoord2f[] array component count is not a multiple of 2".into());
    }
    Ok(nums.chunks_exact(2).map(|c| [c[0], c[1]]).collect())
}

fn parse_flat_float_tuples(slice: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for tok in slice.split(|c: char| c == ',' || c == '(' || c == ')' || c.is_ascii_whitespace()) {
        if !tok.is_empty() {
            let v = tok
                .parse::<f64>()
                .map_err(|_| format!("Invalid OpenUSD float '{tok}'"))?;
            if !v.is_finite() {
                return Err("Non-finite OpenUSD array float".into());
            }
            out.push(v);
        }
    }
    Ok(out)
}

fn parse_usda_xform_ops(body: &str) -> Result<Mat4x4, String> {
    // Strip nested prim children blocks before reading attributes on this prim itself.
    let self_attrs = top_level_attr_text(body);

    let order: Vec<String> = if let Some(arr) = parse_usda_array_slice(&self_attrs, "xformOpOrder")? {
        let mut list = Vec::new();
        let mut cur = arr;
        while let Some(q1) = cur.find('"') {
            let rest = &cur[q1 + 1..];
            let Some(q2) = rest.find('"') else { break };
            list.push(rest[..q2].to_string());
            cur = &rest[q2 + 1..];
        }
        list
    } else {
        let mut defaults = Vec::new();
        for op in [
            "xformOp:transform",
            "xformOp:translate",
            "xformOp:rotateXYZ",
            "xformOp:orient",
            "xformOp:scale",
        ] {
            if find_attr_value(&self_attrs, op).is_some() {
                defaults.push(op.to_string());
            }
        }
        defaults
    };

    let mut xf = Mat4x4::identity();
    for op_name in order {
        let Some(after) = find_attr_value(&self_attrs, &op_name) else {
            continue;
        };
        let op_mat = match op_name.as_str() {
            "xformOp:translate" => {
                let n = parse_usda_tuple_nums(after)?;
                if n.len() != 3 {
                    return Err("xformOp:translate requires 3 values".into());
                }
                Mat4x4::from_translation([n[0], n[1], n[2]])
            }
            "xformOp:scale" => {
                let n = parse_usda_tuple_nums(after)?;
                if n.len() != 3 {
                    return Err("xformOp:scale requires 3 values".into());
                }
                Mat4x4::from_scale([n[0], n[1], n[2]])
            }
            "xformOp:rotateXYZ" => {
                let n = parse_usda_tuple_nums(after)?;
                if n.len() != 3 {
                    return Err("xformOp:rotateXYZ requires 3 values".into());
                }
                Mat4x4::from_euler_xyz_deg([n[0], n[1], n[2]])
            }
            "xformOp:orient" => {
                let n = parse_usda_tuple_nums(after)?;
                if n.len() != 4 {
                    return Err("xformOp:orient requires 4 quaternion values (w,x,y,z)".into());
                }
                Mat4x4::from_quat_wxyz(n[0], n[1], n[2], n[3])
            }
            "xformOp:transform" => {
                let n = parse_usda_tuple_nums(after)?;
                if n.len() != 16 {
                    return Err("xformOp:transform requires 16 matrix values".into());
                }
                // USD stores row-vector matrices: v' = v * M, so translation is in row 3 (n[12..15]).
                Mat4x4([
                    [n[0], n[4], n[8], n[12]],
                    [n[1], n[5], n[9], n[13]],
                    [n[2], n[6], n[10], n[14]],
                    [n[3], n[7], n[11], n[15]],
                ])
            }
            _ => Mat4x4::identity(),
        };
        xf = xf.mul(&op_mat);
    }
    Ok(xf)
}

fn top_level_attr_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let b = body.as_bytes();
    let mut i = 0;
    let mut in_quotes = false;
    let mut escape = false;
    let mut depth = 0i32;
    while i < b.len() {
        let c = b[i];
        if in_quotes {
            if depth == 0 {
                out.push(c as char);
            }
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == b'"' {
                in_quotes = false;
            }
        } else if c == b'"' {
            in_quotes = true;
            if depth == 0 {
                out.push('"');
            }
        } else if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth = (depth - 1).max(0);
        } else if depth == 0 {
            out.push(c as char);
        }
        i += 1;
    }
    out
}

fn parse_usda_material(path: &str, body: &str) -> UsdaMaterialSpec {
    let mut diffuse = [0.78f32, 0.80, 0.84];
    let mut metallic = 0.0f32;
    let mut roughness = 0.5f32;
    let mut opacity = 1.0f32;
    if let Some(after) = find_attr_value(body, "inputs:diffuseColor") {
        if let Ok(n) = parse_usda_tuple_nums(after) {
            if n.len() == 3 {
                diffuse = [
                    n[0].clamp(0.0, 1.0) as f32,
                    n[1].clamp(0.0, 1.0) as f32,
                    n[2].clamp(0.0, 1.0) as f32,
                ];
            }
        }
    }
    if let Some(v) = extract_usda_scalar_prop(body, "inputs:metallic") {
        metallic = v.clamp(0.0, 1.0) as f32;
    }
    if let Some(v) = extract_usda_scalar_prop(body, "inputs:roughness") {
        roughness = v.clamp(0.0, 1.0) as f32;
    }
    if let Some(v) = extract_usda_scalar_prop(body, "inputs:opacity") {
        opacity = v.clamp(0.0, 1.0) as f32;
    }
    UsdaMaterialSpec {
        path: path.to_string(),
        diffuse_color: diffuse,
        metallic,
        roughness,
        opacity,
    }
}

fn parse_usda_mesh_body(
    path: &str,
    body: &str,
    world_transform: Mat4x4,
) -> Result<Option<UsdaMeshPrim>, String> {
    let attrs = top_level_attr_text(body);
    let Some(pts_slice) = parse_usda_array_slice(&attrs, "points")? else {
        return Ok(None);
    };
    let Some(counts_slice) = parse_usda_array_slice(&attrs, "faceVertexCounts")? else {
        return Ok(None);
    };
    let Some(indices_slice) = parse_usda_array_slice(&attrs, "faceVertexIndices")? else {
        return Ok(None);
    };
    let points = parse_usda_tuple3_array(pts_slice)?;
    let face_counts = parse_usda_u32_array(counts_slice)?;
    let face_indices = parse_usda_u32_array(indices_slice)?;
    let normals = match parse_usda_array_slice(&attrs, "normals")? {
        Some(ns) => parse_usda_tuple3_array(ns)?,
        None => Vec::new(),
    };
    let uvs = match parse_usda_array_slice(&attrs, "primvars:st")? {
        Some(us) => parse_usda_tuple2_array(us)?,
        None => Vec::new(),
    };
    let material_binding = extract_usda_rel_prop(&attrs, "material:binding");
    Ok(Some(UsdaMeshPrim {
        path: path.to_string(),
        points,
        face_counts,
        face_indices,
        normals,
        uvs,
        material_binding,
        world_transform,
    }))
}

/// Newell-plane ear-clipping triangulation handling arbitrary simple concave N-gons.
fn triangulate_usda_ngon_ear_clip(poly: &[[f64; 3]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }
    // Newell polygon normal for robust concave plane estimation.
    let mut newell = [0.0f64; 3];
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        newell[0] += (a[1] - b[1]) * (a[2] + b[2]);
        newell[1] += (a[2] - b[2]) * (a[0] + b[0]);
        newell[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let nl = (newell[0] * newell[0] + newell[1] * newell[1] + newell[2] * newell[2]).sqrt();
    if nl < 1e-18 || !nl.is_finite() {
        return (1..n - 1).map(|i| [0, i, i + 1]).collect();
    }
    let normal = [newell[0] / nl, newell[1] / nl, newell[2] / nl];
    let ref_ax = if normal[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let raw_u = [
        ref_ax[1] * normal[2] - ref_ax[2] * normal[1],
        ref_ax[2] * normal[0] - ref_ax[0] * normal[2],
        ref_ax[0] * normal[1] - ref_ax[1] * normal[0],
    ];
    let ul = (raw_u[0] * raw_u[0] + raw_u[1] * raw_u[1] + raw_u[2] * raw_u[2])
        .sqrt()
        .max(1e-18);
    let u = [raw_u[0] / ul, raw_u[1] / ul, raw_u[2] / ul];
    let v = [
        normal[1] * u[2] - normal[2] * u[1],
        normal[2] * u[0] - normal[0] * u[2],
        normal[0] * u[1] - normal[1] * u[0],
    ];
    let o = poly[0];
    let pts_2d: Vec<[f64; 2]> = poly
        .iter()
        .map(|p| {
            let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
            [
                d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
                d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
            ]
        })
        .collect();

    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> f64 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let pt_in_tri = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> bool {
        let c1 = orient(a, b, p);
        let c2 = orient(b, c, p);
        let c3 = orient(c, a, p);
        c1 >= -1e-12 && c2 >= -1e-12 && c3 >= -1e-12
    };

    let mut tris = Vec::with_capacity(n - 2);
    let mut ring: Vec<usize> = (0..n).collect();
    let mut guard = 0usize;
    let max_iter = n * n + n;
    while ring.len() > 3 && guard < max_iter {
        guard += 1;
        let m = ring.len();
        let mut clipped = false;
        for i in 0..m {
            let prev = ring[(i + m - 1) % m];
            let curr = ring[i];
            let next = ring[(i + 1) % m];
            if orient(pts_2d[prev], pts_2d[curr], pts_2d[next]) <= 1e-14 {
                continue;
            }
            let mut inside = false;
            for &other in &ring {
                if other == prev || other == curr || other == next {
                    continue;
                }
                if pt_in_tri(pts_2d[other], pts_2d[prev], pts_2d[curr], pts_2d[next]) {
                    inside = true;
                    break;
                }
            }
            if !inside {
                tris.push([prev, curr, next]);
                ring.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if ring.len() >= 3 {
        for i in 1..ring.len() - 1 {
            tris.push([ring[0], ring[i], ring[i + 1]]);
        }
    }
    tris
}

#[cfg(test)]
mod usda_roundtrip_tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn transcode_openusd_usda_exports_ngons_materials_and_imports_concave_ngons() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        // Unit cube extruded prism -> coplanar quad faces + material.
        let pos = vec![
            [0.0f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ];
        let tris = vec![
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
        let mut def_mat = MaterialRecord::legacy_default();
        def_mat.id = 1;
        def_mat.base_color = [0.2, 0.6, 0.9, 1.0];
        def_mat.metallic = 0.85;
        def_mat.roughness = 0.25;
        let mesh_h = host
            .admit_artifact(TypedArtifact::AttributedMesh(Arc::new(
                AttributedMesh {
                    surface: ImportedMesh {
                        mesh: Mesh {
                            positions: pos,
                            triangles: tris,
                            min: [0.0; 3],
                            max: [1.0; 3],
                        },
                        normals: None,
                        tangents: None,
                        texture_coordinates_0: None,
                        materials: vec![def_mat],
                        texture_dependencies: Vec::new(),
                        submeshes: Vec::new(),
                    },
                    uv1: Vec::new(),
                    vertex_colors: Vec::new(),
                    skin_weights: Vec::new(),
                    morph_targets: Arc::from(Vec::new()),
                    protected_faces: Vec::new(),
                },
            )))
            .unwrap();

        let mut exp_args = Args::new();
        exp_args.insert("mode".into(), Value::String("export_usda".into()));
        exp_args.insert("mesh".into(), mesh_h);
        exp_args.insert("root_name".into(), Value::String("CubeAssembly".into()));
        exp_args.insert(
            "provenance_iri".into(),
            Value::String("urn:qualia:part:test-cube".into()),
        );
        let exp_res = host.transcode_openusd_openvdb_alembic(&exp_args).unwrap();
        let er = record(&exp_res).unwrap();
        // 6 coplanar quad faces instead of 12 raw triangles!
        assert_eq!(er.get("face_count"), Some(&Value::U64(6)));
        let usda_handle = er.get("asset").unwrap().clone();
        let usda_text = std::str::from_utf8(&host.workspace.encoded(&usda_handle).unwrap().bytes)
            .unwrap()
            .to_string();
        assert!(usda_text.contains("#usda 1.0"));
        assert!(usda_text.contains("UsdPreviewSurface"));
        assert!(usda_text.contains("faceVertexCounts = [4, 4, 4, 4, 4, 4]"));

        // Re-import exported `.usda`.
        let mut imp_args = Args::new();
        imp_args.insert("mode".into(), Value::String("import_usda".into()));
        imp_args.insert("source".into(), usda_handle);
        let imp_res = host.transcode_openusd_openvdb_alembic(&imp_args).unwrap();
        let ir = record(&imp_res).unwrap();
        assert_eq!(ir.get("triangle_count"), Some(&Value::U64(12)));
        let TypedArtifact::AttributedMesh(reimported) =
            host.workspace.typed(ir.get("mesh").unwrap()).unwrap()
        else {
            panic!("expected AttributedMesh");
        };
        assert!((reimported.surface.materials[0].metallic - 0.85).abs() < 1e-4);

        // Concave L-shaped N-gon `.usda` with centimetric metersPerUnit + Xform translation.
        let concave_usda = r#"#usda 1.0
(
    defaultPrim = "Scene"
    metersPerUnit = 0.01
    upAxis = "Y"
)
def Xform "Scene" {
    def Xform "Moved" {
        double3 xformOp:translate = (100, 0, 0)
        def Mesh "LPlate" {
            int[] faceVertexCounts = [6]
            int[] faceVertexIndices = [0, 1, 2, 3, 4, 5]
            point3f[] points = [(0, 0, 0), (200, 0, 0), (200, 100, 0), (100, 100, 0), (100, 200, 0), (0, 200, 0)]
        }
    }
}
"#;
        let mut l_args = Args::new();
        l_args.insert("mode".into(), Value::String("import_usda".into()));
        l_args.insert("usda".into(), Value::String(concave_usda.into()));
        let l_res = host.transcode_openusd_openvdb_alembic(&l_args).unwrap();
        let lr = record(&l_res).unwrap();
        assert_eq!(lr.get("triangle_count"), Some(&Value::U64(4)));
        let TypedArtifact::AttributedMesh(l_mesh) =
            host.workspace.typed(lr.get("mesh").unwrap()).unwrap()
        else {
            panic!("expected AttributedMesh");
        };
        // Translated by 100 cm = 1.0 m in X, total signed area in XY = 2*1 + 1*1 = 3.0 m^2!
        assert!((l_mesh.surface.mesh.min[0] - 1.0).abs() < 1e-5);
        let area: f64 = l_mesh
            .surface
            .mesh
            .triangles
            .iter()
            .map(|t| {
                let a = l_mesh.surface.mesh.positions[t[0] as usize];
                let b = l_mesh.surface.mesh.positions[t[1] as usize];
                let c = l_mesh.surface.mesh.positions[t[2] as usize];
                0.5 * f64::from((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
            })
            .sum();
        assert!((area - 3.0).abs() < 1e-5, "expected concave L area 3.0, got {area}");
    }
}
