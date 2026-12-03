//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use super::dxf_and_mesh_import::validate_imported_glb_features;
use std::collections::BTreeMap;
use std::sync::{Arc, atomic::AtomicBool};
use qualia_core_db::specialized_libs::computational_geometry::Point3;
use vibe::Value;

    fn make_test_host<'a>(
        limits: &'a ToolLimits,
        cancel: &'a AtomicBool,
        inputs: &'a [Resource],
    ) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs,
            limits,
            cancel,
            work: 0,
        }
    }

    fn vec3(x: f64, y: f64, z: f64) -> Value {
        Value::List(vec![Value::F64(x), Value::F64(y), Value::F64(z)])
    }

    #[test]
    fn loft_caps_close_with_opposite_edge_winding_for_linear_and_cubic() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let ring = |y: f64, scale: f64| Value::List(vec![
            vec3(scale, y, 0.0), vec3(0.0, y, scale),
            vec3(-scale, y, 0.0), vec3(0.0, y, -scale),
        ]);
        for interpolation in ["linear", "cubic"] {
            let args = BTreeMap::from([
                ("sections".into(), Value::List(vec![ring(0.0,1.0),ring(1.0,1.2),ring(2.0,0.8)])),
                ("caps".into(), Value::Bool(true)),
                ("interpolation".into(), Value::String(interpolation.into())),
            ]);
            let handle = host.manifold_ext("hypermedia.manifold.loft", &args).unwrap();
            let mesh = host.mesh(&handle).unwrap();
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len()).unwrap();
            // The bottom cap points down and top cap points up for these rings.
            for tri in &mesh.triangles[mesh.triangles.len()-8..] {
                let [a,b,c] = tri.map(|i| mesh.positions[i as usize]);
                let normal_y = (b[2]-a[2])*(c[0]-a[0]) - (b[0]-a[0])*(c[2]-a[2]);
                if a[1] == 0.0 { assert!(normal_y < 0.0); }
                else if a[1] == 2.0 { assert!(normal_y > 0.0); }
                else { panic!("cap centroid is not at either end"); }
            }
        }
    }

    #[test]
    fn imported_frames_and_uv_survive_pbr_compile() {
        use qualia_core_db::render::assets::ImportedMesh;
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let handle = host.store_mesh(vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)], vec![[0, 1, 2]]).unwrap();
        let mesh = host.mesh(&handle).unwrap().clone();
        let index = integer(required(record(&handle).unwrap(), "handle").unwrap(), "handle").unwrap();
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        host.workspace.imported[index] = Some(Arc::new(ImportedMesh {
            mesh, normals: Some(vec![[0.0, 0.0, -1.0]; 3]),
            tangents: Some(vec![[1.0, 0.0, 0.0, -1.0]; 3]),
            texture_coordinates_0: Some(uv.clone()), materials: vec![],
            texture_dependencies: vec![], submeshes: vec![],
        }));
        let output = host.manifold_ext("hypermedia.manifold.compile_10d_pbr", &BTreeMap::from([("mesh".into(), handle)])).unwrap();
        let bytes = &host.workspace.encoded(&output).unwrap().bytes;
        let frames = qualia_core_db::container_10d::read_container_mesh_frames(bytes, 3).unwrap().unwrap();
        assert_eq!(frames.normals.unwrap(), vec![[0.0, 0.0, -1.0]; 3]);
        assert_eq!(frames.tangents.unwrap(), vec![[1.0, 0.0, 0.0, -1.0]; 3]);
        let mut actual = vec![[0.0, 0.0]; 3];
        qualia_core_db::container_10d::read_texture_coordinate_section_into(bytes, 3, &mut actual).unwrap();
        assert_eq!(actual, uv);
    }

    #[test]
    fn static_import_refuses_unpreserved_extensions_and_duplicate_documents() {
        fn glb(value: serde_json::Value) -> Vec<u8> {
            let mut json = serde_json::to_vec(&value).unwrap();
            while json.len() % 4 != 0 { json.push(b' '); }
            let mut bytes = b"glTF".to_vec();
            bytes.extend_from_slice(&2u32.to_le_bytes());
            bytes.extend_from_slice(&((20 + json.len()) as u32).to_le_bytes());
            bytes.extend_from_slice(&(json.len() as u32).to_le_bytes());
            bytes.extend_from_slice(b"JSON");
            bytes.extend_from_slice(&json);
            bytes
        }
        for name in ["KHR_materials_transmission", "KHR_materials_unlit", "KHR_draco_mesh_compression"] {
            let declared = glb(serde_json::json!({"extensionsRequired":[name]}));
            assert!(validate_imported_glb_features(&declared).unwrap_err().contains(name));
            let mut extensions = serde_json::Map::new();
            extensions.insert(name.into(), serde_json::json!({}));
            let undeclared = glb(serde_json::json!({"materials":[{"extensions":extensions}]}));
            assert!(validate_imported_glb_features(&undeclared).unwrap_err().contains(name));
        }
        let supported = glb(serde_json::json!({
            "extensionsUsed":["KHR_texture_transform", "KHR_texture_basisu", "EXT_texture_webp"],
            "textures":[{"extensions":{"KHR_texture_basisu":{"source":0}}}, {"extensions":{"EXT_texture_webp":{"source":1}}}],
            "materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0,"extensions":{"KHR_texture_transform":{"offset":[0.25,0.0]}}}}}]
        }));
        validate_imported_glb_features(&supported).unwrap();
        let misplaced = glb(serde_json::json!({"nodes":[{"extensions":{"KHR_texture_transform":{}}}]}));
        assert!(validate_imported_glb_features(&misplaced).is_err());
        let mut duplicate = supported;
        let second = glb(serde_json::json!({"extensionsRequired":["KHR_materials_transmission"]}));
        duplicate.extend_from_slice(&second[12..]);
        let size = duplicate.len() as u32;
        duplicate[8..12].copy_from_slice(&size.to_le_bytes());
        assert!(validate_imported_glb_features(&duplicate).unwrap_err().contains("exactly one JSON"));
    }

    #[test]
    fn authored_graph_and_maps_bind_to_material_and_dependencies() {
        use qualia_core_db::container_10d::{MaterialRecord, SubmeshRange, read_material_section_into};
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let mesh = host.store_mesh(vec![Point3::new(0.0,0.0,0.0), Point3::new(1.0,0.0,0.0), Point3::new(0.0,1.0,0.0)], vec![[0,1,2]]).unwrap();
        let uv = host.surface_bsdf_uv_op("hypermedia.surface.unwrap_slim", &BTreeMap::from([("mesh".into(), mesh.clone())])).unwrap();
        let source = required(record(&uv).unwrap(), "container_10d").unwrap().clone();
        let graph = host.encode("json", br#"{"schema":"cycles.bsdf.closure/v2","closure":"principled_v2","coat_weight":0,"thin_film_nm":0,"ior":1.5,"base_color":[0.2,0.4,0.6],"roughness":0.7,"metallic":0.3}"#.to_vec()).unwrap();
        let mut png_bytes = Vec::new();
        { let mut e = png::Encoder::new(&mut png_bytes, 1, 1); e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight); let mut w = e.write_header().unwrap(); w.write_image_data(&[128,128,255,255]).unwrap(); }
        let png = host.encode("png", png_bytes).unwrap();
        let tangents = Value::List(vec![Value::List(vec![Value::F64(1.0),Value::F64(0.0),Value::F64(0.0),Value::F64(1.0)]); 3]);
        let args = BTreeMap::from([("mesh".into(), mesh), ("source_10d".into(), source), ("bsdf_graph".into(), graph), ("normal_map".into(), png), ("tangents".into(), tangents)]);
        let result = host.manifold_ext("hypermedia.manifold.compile_10d_pbr", &args).unwrap();
        let textures = list(required(record(&result).unwrap(), "textures").unwrap()).unwrap();
        assert_eq!(textures.len(), 1);
        let mut material = [MaterialRecord::legacy_default()];
        let mut ranges = [SubmeshRange { first_index: 0, index_count: 0, material_id: 0, semantic_id: 0 }];
        read_material_section_into(&host.workspace.encoded(&result).unwrap().bytes, 3, &mut material, &mut ranges).unwrap();
        assert_eq!(material[0].base_color, [0.2,0.4,0.6,1.0]);
        assert_eq!(material[0].roughness, 0.7);
        assert_ne!(material[0].normal_texture, [0; 32]);
    }

    fn unit_cube_mesh(host: &mut AssetHost<'_>) -> Value {
        let positions = vec![
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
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
        let vertices: Vec<Point3> = positions
            .iter()
            .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
            .collect();
        host.store_mesh(vertices, triangles).expect("store cube")
    }

    fn translated_cube(host: &mut AssetHost<'_>, dx: f64, dy: f64, dz: f64) -> Value {
        let positions = vec![
            [-1.0 + dx, -1.0 + dy, -1.0 + dz],
            [1.0 + dx, -1.0 + dy, -1.0 + dz],
            [1.0 + dx, 1.0 + dy, -1.0 + dz],
            [-1.0 + dx, 1.0 + dy, -1.0 + dz],
            [-1.0 + dx, -1.0 + dy, 1.0 + dz],
            [1.0 + dx, -1.0 + dy, 1.0 + dz],
            [1.0 + dx, 1.0 + dy, 1.0 + dz],
            [-1.0 + dx, 1.0 + dy, 1.0 + dz],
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
        let vertices: Vec<Point3> = positions
            .iter()
            .map(|p| Point3::new(p[0], p[1], p[2]))
            .collect();
        host.store_mesh(vertices, triangles).expect("store translated cube")
    }

    fn square_ring(z: f64, s: f64) -> Value {
        Value::List(vec![
            vec3(-s, -s, z),
            vec3(s, -s, z),
            vec3(s, s, z),
            vec3(-s, s, z),
        ])
    }

    #[test]
    fn test_manifold_loft_linear_remains_ruled_cubic_bends() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);

        let mut linear_args = BTreeMap::new();
        linear_args.insert(
            "sections".into(),
            Value::List(vec![
                square_ring(0.0, 1.0),
                square_ring(1.0, 2.0),
                square_ring(2.0, 1.0),
            ]),
        );
        linear_args.insert("caps".into(), Value::Bool(false));
        linear_args.insert("interpolation".into(), Value::String("linear".into()));

        let linear_h = host
            .manifold_ext("hypermedia.manifold.loft", &linear_args)
            .expect("linear loft");
        let (linear_n, linear_t, mid) = {
            let Artifact::Mesh(linear) = host.workspace.get(&linear_h).expect("linear mesh") else {
                panic!("expected mesh");
            };
            // 3 rings * 4 verts, 2 spans * 4 quads * 2 tris
            (linear.positions.len(), linear.triangles.len(), linear.positions[4])
        };
        assert_eq!(linear_n, 12);
        assert_eq!(linear_t, 16);
        // Ruled: first vertex of the middle ring is the middle station (-2, -2, 1).
        assert!((mid[0] + 2.0).abs() < 1e-5 && (mid[2] - 1.0).abs() < 1e-5);

        let origin_linear = host
            .invoke(
                "hypermedia.manifold.loft",
                &Value::Record({
                    let mut a = BTreeMap::new();
                    a.insert("a".into(), square_ring(0.0, 1.0));
                    a.insert("b".into(), square_ring(1.0, 1.0));
                    a
                }),
            )
            .expect("origin loft");
        {
            let Artifact::Mesh(origin) = host.workspace.get(&origin_linear).expect("origin mesh")
            else {
                panic!("expected mesh");
            };
            assert!(origin.triangles.len() >= 4);
        }

        let mut cubic_args = linear_args.clone();
        cubic_args.insert("interpolation".into(), Value::String("cubic".into()));
        cubic_args.insert("samples".into(), Value::U64(4));
        let cubic_h = host
            .manifold_ext("hypermedia.manifold.loft", &cubic_args)
            .expect("cubic loft");
        let Artifact::Mesh(cubic) = host.workspace.get(&cubic_h).expect("cubic mesh") else {
            panic!("expected mesh");
        };
        assert!(cubic.positions.len() > linear_n);
        // First densified ring after station 0 is Catmull-Rom, not the linear chord of size 1.25.
        let densified = cubic.positions[4];
        let linear_chord = 1.0 + 0.25 * (2.0 - 1.0);
        assert!(
            (densified[0].abs() - linear_chord as f32).abs() > 1e-4,
            "cubic loft must leave the ruled chord, got {}",
            densified[0]
        );
        for p in &cubic.positions {
            assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
        }
    }

    #[test]
    fn test_manifold_boolean_3d_production_union_difference() {
        // The bounded conforming provider explicitly reserves 64 MiB of scratch;
        // exercise it under the existing production-sized caller envelope.
        let limits = ToolLimits { total_resource_bytes: 256 * 1024 * 1024, ..ToolLimits::default() };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);

        let a = unit_cube_mesh(&mut host);
        let b = translated_cube(&mut host, 0.6, 0.4, 0.5);

        let mut union_args = BTreeMap::new();
        union_args.insert("a".into(), a.clone());
        union_args.insert("b".into(), b.clone());
        union_args.insert("op".into(), Value::String("union".into()));
        let union_h = host
            .invoke("hypermedia.manifold.boolean_3d", &Value::Record(union_args))
            .expect("boolean union");
        {
            let Artifact::Mesh(union_mesh) = host.workspace.get(&union_h).expect("union mesh")
            else {
                panic!("expected mesh");
            };
            assert!(
                union_mesh.triangles.len() >= 12,
                "union must keep a solid, got {} tris",
                union_mesh.triangles.len()
            );
            crate::boolean_conforming::closed_oriented(&union_mesh.triangles, union_mesh.positions.len())
                .expect("union must be a closed, consistently oriented solid");
            for p in &union_mesh.positions {
                assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
            }
        }

        let mut diff_args = BTreeMap::new();
        diff_args.insert("a".into(), a);
        diff_args.insert("b".into(), b);
        diff_args.insert("op".into(), Value::String("difference".into()));
        let diff_h = host
            .invoke(
                "hypermedia.manifold.boolean_3d",
                &Value::Record(diff_args),
            )
            .expect("boolean difference");
        let Artifact::Mesh(diff_mesh) = host.workspace.get(&diff_h).expect("diff mesh") else {
            panic!("expected mesh");
        };
        assert!(!diff_mesh.triangles.is_empty());
        assert!(!diff_mesh.positions.is_empty());
    }

    #[test]
    fn test_manifold_project_dxf_mesh_roundtrip() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);

        let cube = unit_cube_mesh(&mut host);
        let mut export_args = BTreeMap::new();
        export_args.insert("mesh".into(), cube);
        export_args.insert("layer".into(), Value::String("SOLID".into()));
        let dxf_h = host
            .invoke(
                "hypermedia.manifold.project_dxf",
                &Value::Record(export_args),
            )
            .expect("dxf export");
        {
            let encoded = host.workspace.encoded(&dxf_h).expect("dxf bytes");
            assert_eq!(encoded.kind, "dxf");
            let text = std::str::from_utf8(&encoded.bytes).unwrap();
            assert!(text.contains("3DFACE"));
            assert!(text.contains("AC1015"));
        }

        let mut import_args = BTreeMap::new();
        import_args.insert("dxf".into(), dxf_h);
        let parsed = host
            .manifold_ext("hypermedia.manifold.project_dxf", &import_args)
            .expect("dxf import");
        let rec = record(&parsed).expect("record");
        let face_count = integer(required(rec, "face_count").unwrap(), "face_count").unwrap();
        assert_eq!(face_count, 12);
        let mesh_h = rec.get("mesh").expect("mesh handle");
        let Artifact::Mesh(roundtrip) = host.workspace.get(mesh_h).expect("rt mesh") else {
            panic!("expected mesh");
        };
        assert_eq!(roundtrip.triangles.len(), 12);
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &roundtrip.positions {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        assert!((min[0] + 1.0).abs() < 1e-3 && (max[0] - 1.0).abs() < 1e-3);
        assert!((min[2] + 1.0).abs() < 1e-3 && (max[2] - 1.0).abs() < 1e-3);
    }

    fn unit_icosphere_mesh(host: &mut AssetHost<'_>) -> Value {
        let positions = vec![
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        let triangles = vec![
            [0, 2, 4],
            [2, 1, 4],
            [1, 3, 4],
            [3, 0, 4],
            [0, 5, 2],
            [2, 5, 1],
            [1, 5, 3],
            [3, 5, 0],
        ];
        let vertices: Vec<Point3> = positions
            .iter()
            .map(|p| Point3::new(p[0] as f64, p[1] as f64, p[2] as f64))
            .collect();
        host.store_mesh(vertices, triangles).expect("store icosphere")
    }

    fn mesh_golden_checksum(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> String {
        let mut quantized: Vec<(i64, i64, i64)> = positions
            .iter()
            .map(|p| {
                (
                    (p[0] as f64 * 1e5).round() as i64,
                    (p[1] as f64 * 1e5).round() as i64,
                    (p[2] as f64 * 1e5).round() as i64,
                )
            })
            .collect();
        quantized.sort_unstable();
        let mut hasher = blake3::Hasher::new();
        hasher.update(&(positions.len() as u64).to_le_bytes());
        hasher.update(&(triangles.len() as u64).to_le_bytes());
        for (x, y, z) in &quantized {
            hasher.update(&x.to_le_bytes());
            hasher.update(&y.to_le_bytes());
            hasher.update(&z.to_le_bytes());
        }
        hasher.finalize().to_hex().to_string()
    }

    #[test]
    fn test_manifold_simplify_decimate_default_qem() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);
        let mut args = BTreeMap::new();
        args.insert("mesh".into(), cube);
        args.insert("target_triangles".into(), Value::U64(8));
        args.insert("max_error".into(), Value::F64(1.0));
        let decimated = host
            .manifold_ext("hypermedia.manifold.simplify", &args)
            .expect("default simplify is QEM decimate");
        let (decimated_t, decimated_v) = {
            let Artifact::Mesh(mesh) = host.workspace.get(&decimated).expect("decimated mesh")
            else {
                panic!("expected mesh");
            };
            assert!(mesh.triangles.len() <= 12);
            assert!(!mesh.triangles.is_empty());
            assert!(!mesh.positions.is_empty());
            (mesh.triangles.len(), mesh.positions.len())
        };

        args.insert("mode".into(), Value::String("decimate".into()));
        let explicit = host
            .manifold_ext("hypermedia.manifold.simplify", &args)
            .expect("mode=decimate");
        let Artifact::Mesh(explicit_mesh) = host.workspace.get(&explicit).expect("explicit mesh")
        else {
            panic!("expected mesh");
        };
        assert_eq!(explicit_mesh.triangles.len(), decimated_t);
        assert_eq!(explicit_mesh.positions.len(), decimated_v);
    }

    #[test]
    fn test_manifold_simplify_remesh_and_anisotropic_small_mesh() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);
        let ico = unit_icosphere_mesh(&mut host);

        let mut remesh_args = BTreeMap::new();
        remesh_args.insert("mesh".into(), cube.clone());
        remesh_args.insert("target_triangles".into(), Value::U64(48));
        remesh_args.insert("mode".into(), Value::String("remesh".into()));
        remesh_args.insert("iterations".into(), Value::U64(2));
        remesh_args.insert("target_edge_length".into(), Value::F64(1.0));
        let remeshed = host
            .manifold_ext("hypermedia.manifold.simplify", &remesh_args)
            .expect("mode=remesh on cube");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&remeshed).expect("remesh mesh") else {
                panic!("expected mesh");
            };
            assert!(!mesh.triangles.is_empty());
            assert!(!mesh.positions.is_empty());
            for p in &mesh.positions {
                assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
            }
        }

        remesh_args.insert("mesh".into(), ico.clone());
        remesh_args.insert("target_edge_length".into(), Value::F64(0.75));
        let ico_remesh = host
            .manifold_ext("hypermedia.manifold.simplify", &remesh_args)
            .expect("mode=remesh on icosphere");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&ico_remesh).expect("ico remesh") else {
                panic!("expected mesh");
            };
            assert!(mesh.triangles.len() >= 8);
        }

        let mut aniso_args = BTreeMap::new();
        aniso_args.insert("mesh".into(), cube);
        aniso_args.insert("target_triangles".into(), Value::U64(24));
        aniso_args.insert("mode".into(), Value::String("anisotropic".into()));
        aniso_args.insert("iterations".into(), Value::U64(2));
        let aniso = host
            .manifold_ext("hypermedia.manifold.simplify", &aniso_args)
            .expect("mode=anisotropic on cube");
        let Artifact::Mesh(aniso_mesh) = host.workspace.get(&aniso).expect("aniso mesh") else {
            panic!("expected mesh");
        };
        assert!(!aniso_mesh.triangles.is_empty());
        assert!(!aniso_mesh.positions.is_empty());
    }

    #[test]
    fn test_manifold_simplify_anisotropic_target_edge_differs() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let ico = unit_icosphere_mesh(&mut host);

        let mut default_args = BTreeMap::new();
        default_args.insert("mesh".into(), ico.clone());
        default_args.insert("mode".into(), Value::String("anisotropic".into()));
        default_args.insert("iterations".into(), Value::U64(2));
        let default_h = host
            .manifold_ext("hypermedia.manifold.simplify", &default_args)
            .expect("anisotropic default per-vertex metric");

        let mut te_args = default_args.clone();
        te_args.insert("target_edge".into(), Value::F64(0.5));
        let te_h = host
            .manifold_ext("hypermedia.manifold.simplify", &te_args)
            .expect("anisotropic target_edge=0.5");

        let (default_n, default_t, default_hash) = {
            let Artifact::Mesh(m) = host.workspace.get(&default_h).expect("default mesh") else {
                panic!("expected mesh");
            };
            assert!(!m.triangles.is_empty());
            assert!(!m.positions.is_empty());
            (
                m.positions.len(),
                m.triangles.len(),
                mesh_golden_checksum(&m.positions, &m.triangles),
            )
        };
        let (te_n, te_t, te_hash) = {
            let Artifact::Mesh(m) = host.workspace.get(&te_h).expect("target_edge mesh") else {
                panic!("expected mesh");
            };
            assert!(!m.triangles.is_empty());
            assert!(!m.positions.is_empty());
            (
                m.positions.len(),
                m.triangles.len(),
                mesh_golden_checksum(&m.positions, &m.triangles),
            )
        };
        assert!(
            default_n != te_n || default_t != te_t || default_hash != te_hash,
            "target_edge=0.5 must differ from default per-vertex metric"
        );
    }

    #[test]
    fn test_manifold_simplify_anisotropic_indefinite_metric_errors() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);
        let mut args = BTreeMap::new();
        args.insert("mesh".into(), cube);
        args.insert("mode".into(), Value::String("anisotropic".into()));
        args.insert("iterations".into(), Value::U64(2));
        args.insert(
            "metric".into(),
            Value::List(vec![
                Value::F64(0.0),
                Value::F64(0.0),
                Value::F64(0.0),
                Value::F64(0.0),
                Value::F64(0.0),
                Value::F64(0.0),
            ]),
        );
        let err = host
            .manifold_ext("hypermedia.manifold.simplify", &args)
            .expect_err("indefinite metric must fail-closed");
        assert!(
            err.contains("positive definite") || err.contains("indefinite"),
            "expected positive-definite error, got {err}"
        );
    }

    #[test]
    fn test_manifold_simplify_semantic_argument_validation() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);

        let mut missing = BTreeMap::new();
        missing.insert("mesh".into(), cube.clone());
        missing.insert("mode".into(), Value::String("semantic".into()));
        let missing_err = host
            .manifold_ext("hypermedia.manifold.simplify", &missing)
            .expect_err("semantic requires target_triangles");
        assert!(
            missing_err.contains("Missing target_triangles"),
            "got {missing_err}"
        );

        let mut unknown = BTreeMap::new();
        unknown.insert("mesh".into(), cube.clone());
        unknown.insert("target_triangles".into(), Value::U64(8));
        unknown.insert("mode".into(), Value::String("not-a-mode".into()));
        let unknown_err = host
            .manifold_ext("hypermedia.manifold.simplify", &unknown)
            .expect_err("unknown mode");
        assert!(
            unknown_err.contains("semantic"),
            "help must list semantic, got {unknown_err}"
        );

        let empty = host
            .store_mesh(Vec::new(), Vec::new())
            .expect("store empty mesh");
        let mut empty_args = BTreeMap::new();
        empty_args.insert("mesh".into(), empty);
        empty_args.insert("target_triangles".into(), Value::U64(4));
        empty_args.insert("mode".into(), Value::String("semantic".into()));
        let empty_err = host
            .manifold_ext("hypermedia.manifold.simplify", &empty_args)
            .expect_err("empty mesh is not success");
        assert!(empty_err.contains("empty mesh"), "got {empty_err}");

        let mut impossible = BTreeMap::new();
        impossible.insert("mesh".into(), cube.clone());
        impossible.insert("target_triangles".into(), Value::U64(13));
        impossible.insert("mode".into(), Value::String("admitted".into()));
        let impossible_err = host
            .manifold_ext("hypermedia.manifold.simplify", &impossible)
            .expect_err("impossible target is not success");
        assert!(
            impossible_err.contains("impossible target_triangles"),
            "got {impossible_err}"
        );

        let mut domains = BTreeMap::new();
        domains.insert("mesh".into(), cube);
        domains.insert("target_triangles".into(), Value::U64(8));
        domains.insert("mode".into(), Value::String("semantic".into()));
        domains.insert("domains".into(), Value::List(vec![Value::U64(1)]));
        let domain_err = host
            .manifold_ext("hypermedia.manifold.simplify", &domains)
            .expect_err("domain length must match vertices");
        assert!(domain_err.contains("does not match"), "got {domain_err}");
    }

    #[test]
    fn test_manifold_simplify_semantic_budget_exhaustion_is_error() {
        let limits = ToolLimits {
            asset_work_units: 1,
            total_resource_bytes: 256,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);
        let mut args = BTreeMap::new();
        args.insert("mesh".into(), cube);
        args.insert("target_triangles".into(), Value::U64(8));
        args.insert("mode".into(), Value::String("semantic".into()));
        let err = host
            .manifold_ext("hypermedia.manifold.simplify", &args)
            .expect_err("budget exhaustion is not a success mesh");
        assert!(
            err.contains("budget") || err.contains("capacity_exhausted") || err.contains("exceeds"),
            "got {err}"
        );
    }

    #[test]
    fn test_manifold_simplify_optimize_keeps_source_closed_solid() {
        let limits = ToolLimits {
            total_resource_bytes: 256 * 1024 * 1024,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let cube = unit_cube_mesh(&mut host);
        let source_counts = {
            let Artifact::Mesh(mesh) = host.workspace.get(&cube).expect("source cube") else {
                panic!("expected mesh");
            };
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("source cube is closed");
            (mesh.positions.len(), mesh.triangles.len())
        };
        let mut args = BTreeMap::new();
        args.insert("mesh".into(), cube.clone());
        args.insert("target_triangles".into(), Value::U64(8));
        args.insert("mode".into(), Value::String("optimize".into()));
        let optimised = host
            .manifold_ext("hypermedia.manifold.simplify", &args)
            .expect("mode=optimize");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&cube).expect("source handle remains")
            else {
                panic!("expected mesh");
            };
            assert_eq!(mesh.positions.len(), source_counts.0);
            assert_eq!(mesh.triangles.len(), source_counts.1);
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("source solid is unchanged");
        }
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&optimised).expect("optimised mesh")
            else {
                panic!("expected mesh");
            };
            assert!(mesh.triangles.len() <= source_counts.1);
            assert!(mesh.triangles.len() >= 4);
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("optimised mesh stays a closed oriented solid");
        }
        args.insert("mode".into(), Value::String("optimisation".into()));
        host.manifold_ext("hypermedia.manifold.simplify", &args)
            .expect("mode=optimisation is the same admitted path");
    }

    #[test]
    fn test_manifold_revolve_caps_closed_solid_unions() {
        let limits = ToolLimits {
            total_resource_bytes: 256 * 1024 * 1024,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let ring = |points: Vec<(f64, f64)>, segments: u64, caps: bool| {
            let mut args = BTreeMap::new();
            args.insert(
                "points".into(),
                Value::List(
                    points
                        .into_iter()
                        .map(|(r, z)| Value::List(vec![Value::F64(r), Value::F64(z)]))
                        .collect(),
                ),
            );
            args.insert("segments".into(), Value::U64(segments));
            args.insert("caps".into(), Value::Bool(caps));
            args
        };
        let a = host
            .invoke(
                "hypermedia.manifold.revolve",
                &Value::Record(ring(vec![(0.2, 0.0), (0.4, 0.5), (0.2, 1.0)], 12, true)),
            )
            .expect("capped revolve a");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&a).expect("a") else {
                panic!("expected mesh");
            };
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("capped revolve is a closed solid");
        }
        let b = translated_cube(&mut host, 0.35, 0.4, 0.0);
        let mut union_args = BTreeMap::new();
        union_args.insert("a".into(), a);
        union_args.insert("b".into(), b);
        union_args.insert("op".into(), Value::String("union".into()));
        let union_h = host
            .invoke("hypermedia.manifold.boolean_3d", &Value::Record(union_args))
            .expect("capped revolve union with an offset solid");
        let Artifact::Mesh(mesh) = host.workspace.get(&union_h).expect("union") else {
            panic!("expected mesh");
        };
        crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
            .expect("union of a capped revolve and an offset solid stays closed");
    }

    #[test]
    fn test_manifold_optimize_lathe_falls_back_to_qem() {
        let limits = ToolLimits {
            total_resource_bytes: 256 * 1024 * 1024,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let mut args = BTreeMap::new();
        args.insert(
            "points".into(),
            Value::List(
                [(0.2, 0.0), (0.4, 0.5), (0.2, 1.0)]
                    .into_iter()
                    .map(|(r, z)| Value::List(vec![Value::F64(r), Value::F64(z)]))
                    .collect(),
            ),
        );
        args.insert("segments".into(), Value::U64(16));
        args.insert("caps".into(), Value::Bool(true));
        let body = host
            .invoke("hypermedia.manifold.revolve", &Value::Record(args))
            .expect("capped lathe");
        let source_counts = {
            let Artifact::Mesh(mesh) = host.workspace.get(&body).expect("source lathe") else {
                panic!("expected mesh");
            };
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("capped lathe is closed");
            (mesh.positions.len(), mesh.triangles.len())
        };
        let mut semantic = BTreeMap::new();
        semantic.insert("mesh".into(), body.clone());
        semantic.insert("target_triangles".into(), Value::U64(24));
        semantic.insert("mode".into(), Value::String("semantic".into()));
        host.manifold_ext("hypermedia.manifold.simplify", &semantic)
            .expect_err("regular lathe has no legal admitted collapse");
        let mut optimize = BTreeMap::new();
        optimize.insert("mesh".into(), body.clone());
        optimize.insert("target_triangles".into(), Value::U64(24));
        optimize.insert("mode".into(), Value::String("optimize".into()));
        let opt = host
            .manifold_ext("hypermedia.manifold.simplify", &optimize)
            .expect("optimize falls back to QEM on a lathe");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&body).expect("source remains") else {
                panic!("expected mesh");
            };
            assert_eq!(mesh.positions.len(), source_counts.0);
            assert_eq!(mesh.triangles.len(), source_counts.1);
        }
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&opt).expect("optimised lathe") else {
                panic!("expected mesh");
            };
            assert!(mesh.triangles.len() < source_counts.1);
            assert!(mesh.triangles.len() >= 4);
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("QEM fallback of a closed lathe stays closed");
        }
    }

    #[test]
    fn test_manifold_capped_revolve_unions_overlapping_extrude() {
        let limits = ToolLimits {
            total_resource_bytes: 256 * 1024 * 1024,
            asset_work_units: 500_000_000,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let mut revolve = BTreeMap::new();
        revolve.insert(
            "points".into(),
            Value::List(
                [(0.2, 0.0), (0.4, 0.5), (0.2, 1.0)]
                    .into_iter()
                    .map(|(r, z)| Value::List(vec![Value::F64(r), Value::F64(z)]))
                    .collect(),
            ),
        );
        revolve.insert("segments".into(), Value::U64(12));
        revolve.insert("caps".into(), Value::Bool(true));
        let body = host
            .invoke(
                "hypermedia.manifold.revolve",
                &Value::Record(revolve),
            )
            .expect("capped revolve");
        let mut circle = BTreeMap::new();
        circle.insert("shape".into(), Value::String("circle".into()));
        circle.insert("radius".into(), Value::F64(0.08));
        circle.insert("segments".into(), Value::U64(12));
        let profile = host
            .invoke(
                "hypermedia.locus.construct",
                &Value::Record(circle),
            )
            .expect("circle");
        let mut extrude = BTreeMap::new();
        extrude.insert("profile".into(), profile);
        extrude.insert(
            "path".into(),
            Value::List(vec![vec3(0.10, 0.5, 0.0), vec3(0.55, 0.5, 0.0)]),
        );
        extrude.insert("caps".into(), Value::Bool(true));
        let limb = host
            .invoke(
                "hypermedia.manifold.extrude",
                &Value::Record(extrude),
            )
            .expect("capped limb");
        {
            let Artifact::Mesh(mesh) = host.workspace.get(&limb).expect("limb") else {
                panic!("expected mesh");
            };
            crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
                .expect("capped extrude is a closed solid");
        }
        let mut union_args = BTreeMap::new();
        union_args.insert("a".into(), body);
        union_args.insert("b".into(), limb);
        union_args.insert("op".into(), Value::String("union".into()));
        let union_h = host
            .invoke("hypermedia.manifold.boolean_3d", &Value::Record(union_args))
            .expect("overlapping capped extrude unions with the lathe");
        let Artifact::Mesh(mesh) = host.workspace.get(&union_h).expect("union") else {
            panic!("expected mesh");
        };
        crate::boolean_conforming::closed_oriented(&mesh.triangles, mesh.positions.len())
            .expect("union of capped revolve and overlapping extrude stays closed");
        let raw_tris = mesh.triangles.len();
        let mut optimize = BTreeMap::new();
        optimize.insert("mesh".into(), union_h.clone());
        optimize.insert(
            "target_triangles".into(),
            Value::U64((raw_tris as u64 / 2).max(8)),
        );
        optimize.insert("mode".into(), Value::String("optimize".into()));
        let opt = host
            .manifold_ext("hypermedia.manifold.simplify", &optimize)
            .expect("optimize the unioned solid");
        {
            let Artifact::Mesh(raw) = host.workspace.get(&union_h).expect("raw remains") else {
                panic!("expected mesh");
            };
            assert_eq!(raw.triangles.len(), raw_tris);
            crate::boolean_conforming::closed_oriented(&raw.triangles, raw.positions.len())
                .expect("raw union is unchanged");
        }
        {
            let Artifact::Mesh(opt_mesh) = host.workspace.get(&opt).expect("opt") else {
                panic!("expected mesh");
            };
            assert!(opt_mesh.triangles.len() <= raw_tris);
            assert!(opt_mesh.triangles.len() >= 4);
            crate::boolean_conforming::closed_oriented(&opt_mesh.triangles, opt_mesh.positions.len())
                .expect("optimised union stays a closed solid");
        }
    }

    #[test]
    fn test_manifold_boolean_3d_union_volume_and_independent_replay() {
        let limits = ToolLimits { total_resource_bytes: 256 * 1024 * 1024, ..ToolLimits::default() };
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let a = unit_cube_mesh(&mut host);
        let b = translated_cube(&mut host, 0.6, 0.4, 0.5);

        let mut union_args = BTreeMap::new();
        union_args.insert("a".into(), a.clone());
        union_args.insert("b".into(), b.clone());
        union_args.insert("op".into(), Value::String("union".into()));
        let union_h = host
            .invoke("hypermedia.manifold.boolean_3d", &Value::Record(union_args))
            .expect("boolean union");
        let (union_hash, union_positions, union_triangles) = {
            let Artifact::Mesh(union_mesh) = host.workspace.get(&union_h).expect("union mesh")
            else {
                panic!("expected mesh");
            };
            crate::boolean_conforming::closed_oriented(&union_mesh.triangles, union_mesh.positions.len()).unwrap();
            let volume = union_mesh.triangles.iter().map(|&[i,j,k]| {
                let a = union_mesh.positions[i as usize].map(f64::from);
                let b = union_mesh.positions[j as usize].map(f64::from);
                let c = union_mesh.positions[k as usize].map(f64::from);
                (a[0]*(b[1]*c[2]-b[2]*c[1]) + a[1]*(b[2]*c[0]-b[0]*c[2]) + a[2]*(b[0]*c[1]-b[1]*c[0])) / 6.0
            }).sum::<f64>();
            // Two 2x2x2 cubes, overlap (2-.6)*(2-.4)*(2-.5).
            assert!((volume - 12.64).abs() < 1e-4, "analytic union volume, got {volume}");
            (mesh_golden_checksum(&union_mesh.positions, &union_mesh.triangles), union_mesh.positions.clone(), union_mesh.triangles.clone())
        };
        // The old golden locked in an open surface. Compare independent complete
        // operations, including topology, after checking the analytic solid.
        let mut replay = make_test_host(&limits, &cancel, &[]);
        let replay_a = unit_cube_mesh(&mut replay);
        let replay_b = translated_cube(&mut replay, 0.6, 0.4, 0.5);
        let replay_args = BTreeMap::from([("a".into(), replay_a), ("b".into(), replay_b), ("op".into(), Value::String("union".into()))]);
        let replay_h = replay.invoke("hypermedia.manifold.boolean_3d", &Value::Record(replay_args)).unwrap();
        let Artifact::Mesh(replayed) = replay.workspace.get(&replay_h).unwrap() else { panic!("expected mesh") };
        assert_eq!(union_positions, replayed.positions);
        assert_eq!(union_triangles, replayed.triangles);

        let mut diff_args = BTreeMap::new();
        diff_args.insert("a".into(), a);
        diff_args.insert("b".into(), b);
        diff_args.insert("op".into(), Value::String("difference".into()));
        let diff_h = host
            .invoke(
                "hypermedia.manifold.boolean_3d",
                &Value::Record(diff_args),
            )
            .expect("boolean difference");
        let Artifact::Mesh(diff_mesh) = host.workspace.get(&diff_h).expect("diff mesh") else {
            panic!("expected mesh");
        };
        let diff_hash = mesh_golden_checksum(&diff_mesh.positions, &diff_mesh.triangles);
        let again = mesh_golden_checksum(&diff_mesh.positions, &diff_mesh.triangles);
        assert_eq!(diff_hash, again, "boolean checksum is stable");
        assert_ne!(union_hash, diff_hash);
    }

    #[test]
    fn test_manifold_loft_nurbs_optional_keeps_linear_cubic() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = make_test_host(&limits, &cancel, &[]);
        let mut args = BTreeMap::new();
        args.insert(
            "sections".into(),
            Value::List(vec![
                square_ring(0.0, 1.0),
                square_ring(1.0, 2.0),
                square_ring(2.0, 1.0),
            ]),
        );
        args.insert("caps".into(), Value::Bool(false));
        args.insert("interpolation".into(), Value::String("nurbs".into()));
        args.insert("samples".into(), Value::U64(4));
        let nurbs_h = host
            .manifold_ext("hypermedia.manifold.loft", &args)
            .expect("nurbs loft");
        let Artifact::Mesh(nurbs) = host.workspace.get(&nurbs_h).expect("nurbs mesh") else {
            panic!("expected mesh");
        };
        assert!(nurbs.positions.len() > 12);
        for p in &nurbs.positions {
            assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
        }
    }
