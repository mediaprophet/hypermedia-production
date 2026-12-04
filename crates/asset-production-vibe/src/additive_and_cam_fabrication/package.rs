//! Native binary STL and multi-part `<build><item transform="..."/><m:colorgroup>` 3MF export.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    fields, mesh_handle, required, text, Args, AssetHost, Value, MAX_MESH_FACES, MAX_MESH_VERTICES,
};
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{list, num, record, vector, Resource};
use chronicle_office_codecs::zip::ZipPackage;
use qualia_core_db::{
    container_10d::decode_symbolic_rdf_cbor_ld,
    q42_volume::{
        OpfsSliceRangeSource, Q42RangeVolume, WasmSliceQ42Reader, FLAG_SANCTUARY, FLAG_VOLUME_ROOT,
    },
    specialized_libs::computer_vision::spatial::{
        export_stl::mesh_ir_to_stl_binary, geometry_ir::MeshIR,
    },
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;

const CONTEXT: &str = "urn:qualia:contexts:print-package-v1";
const PROVENANCE_LIMIT: usize = 4 * 1024 * 1024;

struct PlacedPrintPart {
    name: String,
    positions_mm: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    /// 3x4 affine row-vector transform `[m00,m01,m02, m10,m11,m12, m20,m21,m22, tx_mm,ty_mm,tz_mm]`.
    transform_3mf: [f64; 12],
    base_color: [u8; 4],
    vertex_colors: Vec<[u8; 4]>,
    source_iri: String,
}

impl AssetHost<'_> {
    pub(crate) fn export_print_package(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "parts",
                "format",
                "license_q42",
                "license_sha256",
                "cbld_provenance",
            ],
        )?;
        let format = text(required(args, "format")?)?;
        if !matches!(format, "3mf_core" | "stl_binary") {
            return Err("Print package format must be 3mf_core or stl_binary".into());
        }
        let parts = list(required(args, "parts")?)?;
        if !(1..=128).contains(&parts.len()) {
            return Err("Print package requires 1 through 128 placed mesh parts".into());
        }
        let license_iri = if let Some(license) = args.get("license_q42") {
            let resource = evidence(self, license, "q42")?;
            let digest = format!("{:x}", Sha256::digest(&resource.bytes));
            if text(required(args, "license_sha256")?)? != digest {
                return Err("License Q42 digest does not match retained bytes".into());
            }
            let reader = WasmSliceQ42Reader::open(&resource.bytes).map_err(|e| e.to_string())?;
            let volume = Q42RangeVolume::open(OpfsSliceRangeSource::new(&resource.bytes))
                .map_err(|e| e.to_string())?;
            if !reader.is_unified_volume()
                || volume.header().flags & (FLAG_VOLUME_ROOT | FLAG_SANCTUARY) != 0
            {
                return Err(
                    "Print package evidence needs a self-contained, non-Sanctuary Q42 volume"
                        .into(),
                );
            }
            Some(format!("urn:sha256:{digest}"))
        } else {
            if args.contains_key("license_sha256") {
                return Err("license_sha256 requires license_q42".into());
            }
            None
        };
        let provenance_iri = if let Some(provenance) = args.get("cbld_provenance") {
            let bytes = &evidence(self, provenance, "cbld")?.bytes;
            decode_symbolic_rdf_cbor_ld(bytes).map_err(|e| e.to_string())?;
            Some(format!("urn:sha256:{:x}", Sha256::digest(bytes)))
        } else {
            None
        };

        let mut placed_parts = Vec::with_capacity(parts.len());
        let mut total_vertices = 0usize;
        let mut total_triangles = 0usize;

        for (index, item) in parts.iter().enumerate() {
            let parsed = parse_print_part(self, index, item)?;
            total_vertices += parsed.positions_mm.len();
            total_triangles += parsed.triangles.len();
            placed_parts.push(parsed);
        }

        if total_vertices > MAX_MESH_VERTICES || total_triangles > MAX_MESH_FACES {
            return Err(
                "Combined print package geometry exceeds the admitted geometry budget".into(),
            );
        }
        let bounded_bytes = if format == "3mf_core" {
            16_384 + total_vertices * 192 + total_triangles * 96
        } else {
            84 + 50 * total_triangles
        };
        let limit = self.limits.resource_bytes.min(128 * 1024 * 1024);
        let bytes = bounded_bytes.min(limit);
        self.charge(
            total_vertices * 12 + total_triangles * 48 + bytes,
            3 * bounded_bytes + 12 * total_vertices + 12 * total_triangles,
        )?;

        let output = if format == "3mf_core" {
            build_multipart_3mf_bytes(&placed_parts)?
        } else {
            let mut mesh_ir = MeshIR::empty();
            mesh_ir.positions.reserve_exact(total_vertices);
            mesh_ir.indices.reserve_exact(total_triangles * 3);
            for part in &placed_parts {
                let offset = mesh_ir.positions.len() as u32;
                let t = &part.transform_3mf;
                for &p in &part.positions_mm {
                    let x = f64::from(p[0]);
                    let y = f64::from(p[1]);
                    let z = f64::from(p[2]);
                    mesh_ir.positions.push([
                        (x * t[0] + y * t[3] + z * t[6] + t[9]) as f32,
                        (x * t[1] + y * t[4] + z * t[7] + t[10]) as f32,
                        (x * t[2] + y * t[5] + z * t[8] + t[11]) as f32,
                    ]);
                }
                for tri in &part.triangles {
                    for &idx in tri {
                        mesh_ir.indices.push(offset + idx);
                    }
                }
            }
            mesh_ir.recompute_bounds_and_hash();
            let mut stl = vec![0; bytes];
            let used = mesh_ir_to_stl_binary(&mesh_ir, &mut stl)
                .map_err(|error| format!("Native print package writer: {error:?}"))?;
            stl.truncate(used);
            stl
        };

        let output_iri = format!("urn:sha256:{:x}", Sha256::digest(&output));
        let mut receipt = ReceiptGraph::new(CONTEXT);
        let kind = if format == "3mf_core" { "3mf" } else { "stl" };
        receipt.fact(
            &output_iri,
            "urn:qualia:print:encoding",
            &format!("urn:qualia:print:{format}"),
        )?;
        receipt.fact(
            &output_iri,
            "urn:qualia:print:coordinateUnit",
            "http://qudt.org/vocab/unit/MilliM",
        )?;
        for (index, part) in placed_parts.iter().enumerate() {
            let occurrence = format!("{output_iri}:part:{index}");
            receipt.fact(&output_iri, "urn:qualia:print:placedPart", &occurrence)?;
            receipt.fact(
                &occurrence,
                "http://www.w3.org/ns/prov#wasDerivedFrom",
                &part.source_iri,
            )?;
        }
        if let Some(iri) = license_iri {
            receipt.fact(
                &output_iri,
                "urn:qualia:print:providedLicenseEvidence",
                &iri,
            )?;
        }
        if let Some(iri) = provenance_iri {
            receipt.fact(&output_iri, "urn:qualia:print:providedCbldEvidence", &iri)?;
        }
        let q42 = receipt.seal(self.limits.resource_bytes.min(PROVENANCE_LIMIT))?;
        let asset = self.admit_encoded(kind, output)?;
        let receipt = self.admit_encoded("q42", q42)?;
        Ok(Value::Record(
            [
                ("asset".into(), asset),
                ("receipt".into(), receipt),
                ("output_iri".into(), Value::String(output_iri)),
                ("part_count".into(), Value::U64(parts.len() as u64)),
            ]
            .into(),
        ))
    }
}

fn parse_print_part(
    host: &AssetHost<'_>,
    index: usize,
    value: &Value,
) -> Result<PlacedPrintPart, String> {
    let rec = record(value)?;
    let is_mesh_handle = matches!(
        rec.get("type").and_then(|v| text(v).ok()),
        Some("mesh" | "attributed_mesh")
    ) && rec.contains_key("handle");

    let (mesh_val, name, transform_3mf, explicit_color) = if is_mesh_handle {
        (
            value,
            format!("part_{index}"),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
            None,
        )
    } else {
        fields(
            rec,
            &[
                "mesh",
                "name",
                "transform",
                "rotation_row_major",
                "translation_m",
                "translation_mm",
                "color",
            ],
        )?;
        let mesh_val = required(rec, "mesh")?;
        let name = rec
            .get("name")
            .map(text)
            .transpose()?
            .unwrap_or("")
            .to_string();
        let name = if name.is_empty() {
            format!("part_{index}")
        } else {
            xml_escape(&name)
        };
        let transform_3mf = parse_part_transform(rec)?;
        let color = rec.get("color").map(parse_rgba8).transpose()?;
        (mesh_val, name, transform_3mf, color)
    };

    let mesh_attr = mesh_handle(host, mesh_val)?;
    let mesh = &mesh_attr.surface.mesh;
    let mut hash = Sha256::new();
    hash.update(b"qualia:print-source-metre-mesh:v1\0");
    hash.update((mesh.positions.len() as u64).to_le_bytes());
    hash.update((mesh.triangles.len() as u64).to_le_bytes());
    let mut positions_mm = Vec::with_capacity(mesh.positions.len());
    for position in &mesh.positions {
        for axis in position {
            hash.update(axis.to_le_bytes());
        }
        positions_mm.push(position.map(|axis| axis * 1000.0));
    }
    for tri in &mesh.triangles {
        for idx in tri {
            hash.update(idx.to_le_bytes());
        }
    }

    let default_palette: [[u8; 4]; 6] = [
        [217, 222, 232, 255],
        [66, 133, 244, 255],
        [52, 168, 83, 255],
        [251, 188, 5, 255],
        [234, 67, 53, 255],
        [156, 39, 176, 255],
    ];
    let base_color = explicit_color.unwrap_or_else(|| {
        if let Some(mat) = mesh_attr.surface.materials.first() {
            mat.base_color
                .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
        } else {
            default_palette[index % default_palette.len()]
        }
    });
    let vertex_colors = if mesh_attr.vertex_colors.len() == mesh.positions.len() {
        mesh_attr
            .vertex_colors
            .iter()
            .map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
            .collect()
    } else {
        Vec::new()
    };

    Ok(PlacedPrintPart {
        name,
        positions_mm,
        triangles: mesh.triangles.clone(),
        transform_3mf,
        base_color,
        vertex_colors,
        source_iri: format!("urn:sha256:{:x}", hash.finalize()),
    })
}

fn parse_part_transform(rec: &BTreeMap<String, Value>) -> Result<[f64; 12], String> {
    if let Some(tf) = rec.get("transform") {
        let vals = list(tf)?;
        if vals.len() == 12 {
            let mut m = [0.0; 12];
            for (i, v) in vals.iter().enumerate() {
                m[i] = num(v)?;
            }
            return Ok(m);
        } else if vals.len() == 16 {
            // Convert column-major or row-major 4x4? Assume standard column-vector row-major [r00,r01,r02,tx, ...]
            let r: Vec<f64> = vals.iter().map(num).collect::<Result<_, _>>()?;
            return Ok([
                r[0], r[4], r[8], r[1], r[5], r[9], r[2], r[6], r[10], r[3] * 1000.0,
                r[7] * 1000.0, r[11] * 1000.0,
            ]);
        } else {
            return Err("3MF part transform must have 12 (3MF affine mm) or 16 floats".into());
        }
    }
    let rot = if let Some(rv) = rec.get("rotation_row_major") {
        vector::<9>(rv)?
    } else {
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
    };
    let t_mm = if let Some(tv) = rec.get("translation_mm") {
        vector::<3>(tv)?
    } else if let Some(tv) = rec.get("translation_m") {
        vector::<3>(tv)?.map(|c| c * 1000.0)
    } else {
        [0.0; 3]
    };
    // Convert standard column-vector matrix `rot` ([r00,r01,r02, r10,r11,r12, r20,r21,r22])
    // to 3MF row-vector affine transform (`R^T` in rows 0..2, `t_mm` in row 3).
    Ok([
        rot[0], rot[3], rot[6], rot[1], rot[4], rot[7], rot[2], rot[5], rot[8], t_mm[0], t_mm[1],
        t_mm[2],
    ])
}

fn parse_rgba8(val: &Value) -> Result<[u8; 4], String> {
    match val {
        Value::String(s) => {
            let hex = s.strip_prefix('#').unwrap_or(s);
            if hex.len() != 6 && hex.len() != 8 {
                return Err("3MF hex color must be #RRGGBB or #RRGGBBAA".into());
            }
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "invalid hex R")?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "invalid hex G")?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "invalid hex B")?;
            let a = if hex.len() == 8 {
                u8::from_str_radix(&hex[6..8], 16).map_err(|_| "invalid hex A")?
            } else {
                255
            };
            Ok([r, g, b, a])
        }
        Value::List(items) => {
            if items.len() != 3 && items.len() != 4 {
                return Err("color list requires 3 or 4 components".into());
            }
            let r = (num(&items[0])?.clamp(0.0, 1.0) * 255.0).round() as u8;
            let g = (num(&items[1])?.clamp(0.0, 1.0) * 255.0).round() as u8;
            let b = (num(&items[2])?.clamp(0.0, 1.0) * 255.0).round() as u8;
            let a = if items.len() == 4 {
                (num(&items[3])?.clamp(0.0, 1.0) * 255.0).round() as u8
            } else {
                255
            };
            Ok([r, g, b, a])
        }
        _ => Err("color must be #RRGGBBAA string or [r,g,b(,a)] list".into()),
    }
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_multipart_3mf_bytes(parts: &[PlacedPrintPart]) -> Result<Vec<u8>, String> {
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut color_index: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    let mut intern_color = |rgba: [u8; 4]| -> usize {
        *color_index.entry(rgba).or_insert_with(|| {
            let idx = palette.len();
            palette.push(rgba);
            idx
        })
    };

    let mut part_default_cidx = Vec::with_capacity(parts.len());
    for part in parts {
        part_default_cidx.push(intern_color(part.base_color));
        for &vc in &part.vertex_colors {
            intern_color(vc);
        }
    }

    let mut model = String::with_capacity(4096);
    model.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    model.push_str("<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\" xmlns:m=\"http://schemas.microsoft.com/3dmanufacturing/material/2015/02\">\n");
    model.push_str("  <resources>\n");
    model.push_str("    <m:colorgroup id=\"1\">\n");
    for rgba in &palette {
        let _ = writeln!(
            model,
            "      <m:color color=\"#{:02X}{:02X}{:02X}{:02X}\"/>",
            rgba[0], rgba[1], rgba[2], rgba[3]
        );
    }
    model.push_str("    </m:colorgroup>\n");

    for (pi, part) in parts.iter().enumerate() {
        let obj_id = pi + 2;
        let def_c = part_default_cidx[pi];
        let _ = writeln!(
            model,
            "    <object id=\"{obj_id}\" type=\"model\" name=\"{}\" pid=\"1\" pindex=\"{def_c}\">",
            part.name
        );
        model.push_str("      <mesh>\n        <vertices>\n");
        for p in &part.positions_mm {
            let _ = writeln!(
                model,
                "          <vertex x=\"{:.6}\" y=\"{:.6}\" z=\"{:.6}\"/>",
                p[0], p[1], p[2]
            );
        }
        model.push_str("        </vertices>\n        <triangles>\n");
        let has_vcolors = part.vertex_colors.len() == part.positions_mm.len();
        for tri in &part.triangles {
            if has_vcolors {
                let c0 = color_index[&part.vertex_colors[tri[0] as usize]];
                let c1 = color_index[&part.vertex_colors[tri[1] as usize]];
                let c2 = color_index[&part.vertex_colors[tri[2] as usize]];
                let _ = writeln!(
                    model,
                    "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\" pid=\"1\" p1=\"{c0}\" p2=\"{c1}\" p3=\"{c2}\"/>",
                    tri[0], tri[1], tri[2]
                );
            } else {
                let _ = writeln!(
                    model,
                    "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\" pid=\"1\" p1=\"{def_c}\" p2=\"{def_c}\" p3=\"{def_c}\"/>",
                    tri[0], tri[1], tri[2]
                );
            }
        }
        model.push_str("        </triangles>\n      </mesh>\n    </object>\n");
    }
    model.push_str("  </resources>\n  <build>\n");
    for (pi, part) in parts.iter().enumerate() {
        let obj_id = pi + 2;
        let t = &part.transform_3mf;
        let _ = writeln!(
            model,
            "    <item objectid=\"{obj_id}\" transform=\"{:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\"/>",
            t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11]
        );
    }
    model.push_str("  </build>\n</model>\n");

    let mut pkg = ZipPackage::new();
    pkg.insert(
        "[Content_Types].xml",
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#
        .to_vec(),
    );
    pkg.insert(
        "_rels/.rels",
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#
        .to_vec(),
    );
    pkg.insert("3D/3dmodel.model", model.into_bytes());
    Ok(pkg.write_to_bytes())
}

fn evidence<'a>(
    host: &'a AssetHost<'_>,
    value: &Value,
    kind: &str,
) -> Result<&'a Resource, String> {
    let resource = match value {
        Value::String(key) => host
            .inputs
            .iter()
            .find(|v| v.key == *key)
            .ok_or_else(|| format!("Unknown retained evidence key {key}"))?,
        _ => host.workspace.encoded(value)?,
    };
    if resource.kind != kind || resource.bytes.is_empty() || resource.bytes.len() > PROVENANCE_LIMIT
    {
        return Err(format!("Expected nonempty {kind} evidence under 4 MiB"));
    }
    Ok(resource)
}

#[cfg(test)]
mod threemf_multipart_tests {
    use super::super::mesh_output;
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn export_print_package_emits_multipart_3mf_with_colorgroup_and_build_transforms() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };

        let box_pos = vec![
            [0.0f32, 0.0, 0.0],
            [0.01, 0.0, 0.0],
            [0.01, 0.01, 0.0],
            [0.0, 0.01, 0.0],
            [0.0, 0.0, 0.01],
            [0.01, 0.0, 0.01],
            [0.01, 0.01, 0.01],
            [0.0, 0.01, 0.01],
        ];
        let box_tri = vec![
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
        let part_a = mesh_output(&mut host, box_pos.clone(), box_tri.clone()).unwrap();
        let part_b = mesh_output(&mut host, box_pos, box_tri).unwrap();

        let rec_a = Value::Record(BTreeMap::from([
            ("mesh".into(), part_a),
            ("name".into(), Value::String("base_plate".into())),
            ("color".into(), Value::String("#E53935FF".into())),
            (
                "translation_mm".into(),
                Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
            ),
        ]));
        let rec_b = Value::Record(BTreeMap::from([
            ("mesh".into(), part_b),
            ("name".into(), Value::String("top_cap".into())),
            ("color".into(), Value::String("#1E88E5FF".into())),
            (
                "translation_mm".into(),
                Value::List(vec![Value::F64(25.0), Value::F64(10.0), Value::F64(0.0)]),
            ),
        ]));

        let mut args = Args::new();
        args.insert("parts".into(), Value::List(vec![rec_a, rec_b]));
        args.insert("format".into(), Value::String("3mf_core".into()));

        let res = host.export_print_package(&args).unwrap();
        let r = record(&res).unwrap();
        let asset_val = r.get("asset").unwrap();
        let bytes = &host.workspace.encoded(asset_val).unwrap().bytes;

        let pkg = ZipPackage::parse(bytes).expect("valid 3MF zip");
        let xml = pkg.get_str("3D/3dmodel.model").expect("3dmodel.model");

        assert!(xml.contains("<m:colorgroup id=\"1\">"));
        assert!(xml.contains("#E53935FF"));
        assert!(xml.contains("#1E88E5FF"));
        assert!(xml.contains("<object id=\"2\" type=\"model\" name=\"base_plate\""));
        assert!(xml.contains("<object id=\"3\" type=\"model\" name=\"top_cap\""));
        assert!(xml.contains("<item objectid=\"2\" transform=\""));
        assert!(xml.contains("<item objectid=\"3\" transform=\"1.000000 0.000000 0.000000 0.000000 1.000000 0.000000 0.000000 0.000000 1.000000 25.000000 10.000000 0.000000\"/>"));
    }
}
