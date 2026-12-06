use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn test_host<'a>(cancel: &'a AtomicBool, limits: &'a ToolLimits) -> AssetHost<'a> {
    AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits,
        cancel,
        work: 0,
    }
}

fn unit_quad_mesh(host: &mut AssetHost<'_>) -> Value {
    let profile = host
        .invoke(
            "hypermedia.locus.construct",
            &Value::Record(BTreeMap::from([
                ("shape".into(), Value::String("rectangle".into())),
                ("width".into(), Value::F64(1.0)),
                ("height".into(), Value::F64(1.0)),
            ])),
        )
        .expect("construct profile");
    host.invoke(
        "hypermedia.manifold.extrude",
        &Value::Record(BTreeMap::from([
            ("profile".into(), profile),
            (
                "path".into(),
                Value::List(vec![
                    Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)]),
                    Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.5)]),
                ]),
            ),
            ("caps".into(), Value::Bool(true)),
        ])),
    )
    .expect("extrude box mesh")
}

#[test]
fn wave3c_material_dag_fx_pattern_and_sbs_roundtrip() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    let graph = Value::Record(BTreeMap::from([(
        "nodes".into(),
        Value::List(vec![
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("bricks".into())),
                ("op".into(), Value::String("brick".into())),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("noise".into())),
                ("op".into(), Value::String("noise_perlin".into())),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("mixed".into())),
                ("op".into(), Value::String("blend".into())),
                (
                    "inputs".into(),
                    Value::List(vec![
                        Value::String("bricks".into()),
                        Value::String("noise".into()),
                    ]),
                ),
                (
                    "params".into(),
                    Value::Record(BTreeMap::from([
                        ("mode".into(), Value::String("multiply".into())),
                        ("opacity".into(), Value::F64(0.5)),
                    ])),
                ),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("norm".into())),
                ("op".into(), Value::String("normal".into())),
                ("inputs".into(), Value::List(vec![Value::String("mixed".into())])),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("out_base".into())),
                ("op".into(), Value::String("output".into())),
                ("inputs".into(), Value::List(vec![Value::String("mixed".into())])),
                (
                    "params".into(),
                    Value::Record(BTreeMap::from([("usage".into(), Value::String("base_color".into()))])),
                ),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("out_norm".into())),
                ("op".into(), Value::String("output".into())),
                ("inputs".into(), Value::List(vec![Value::String("norm".into())])),
                (
                    "params".into(),
                    Value::Record(BTreeMap::from([("usage".into(), Value::String("normal".into()))])),
                ),
            ])),
        ]),
    )]));

    // 1. cook_material_graph
    let cooked = host
        .invoke(
            "hypermedia.surface.cook_material_graph",
            &Value::Record(BTreeMap::from([
                ("graph".into(), graph.clone()),
                ("resolution".into(), Value::U64(32)),
            ])),
        )
        .expect("cook_material_graph");
    let Value::Record(cooked_rec) = cooked else {
        panic!("expected record");
    };
    assert_eq!(cooked_rec.get("nodes_evaluated"), Some(&Value::U64(6)));

    // Cycle rejection
    let cyclic = Value::Record(BTreeMap::from([(
        "nodes".into(),
        Value::List(vec![
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("a".into())),
                ("op".into(), Value::String("dot".into())),
                ("inputs".into(), Value::List(vec![Value::String("b".into())])),
            ])),
            Value::Record(BTreeMap::from([
                ("id".into(), Value::String("b".into())),
                ("op".into(), Value::String("dot".into())),
                ("inputs".into(), Value::List(vec![Value::String("a".into())])),
            ])),
        ]),
    )]));
    assert!(
        host.invoke(
            "hypermedia.surface.cook_material_graph",
            &Value::Record(BTreeMap::from([("graph".into(), cyclic)])),
        )
        .is_err()
    );

    // 2. eval_fx_pattern (fx_map + value_processor)
    let fx = host
        .invoke(
            "hypermedia.surface.eval_fx_pattern",
            &Value::Record(BTreeMap::from([
                ("mode".into(), Value::String("fx_map".into())),
                ("resolution".into(), Value::U64(32)),
                (
                    "graph".into(),
                    Value::Record(BTreeMap::from([
                        ("iterations".into(), Value::U64(12)),
                        ("shape".into(), Value::String("paraboloid".into())),
                    ])),
                ),
            ])),
        )
        .expect("eval_fx_pattern");
    assert!(matches!(fx, Value::Record(_)));

    let vp = host
        .invoke(
            "hypermedia.surface.eval_fx_pattern",
            &Value::Record(BTreeMap::from([
                ("mode".into(), Value::String("value_processor".into())),
                (
                    "graph".into(),
                    Value::Record(BTreeMap::from([
                        ("op".into(), Value::String("mul".into())),
                        ("a".into(), Value::F64(3.0)),
                        ("b".into(), Value::F64(4.0)),
                    ])),
                ),
            ])),
        )
        .expect("value_processor");
    if let Value::Record(r) = vp {
        assert_eq!(r.get("value"), Some(&Value::F64(12.0)));
    }

    // 3. transcode_sbs_mcmat (export -> cook roundtrip)
    let exported = host
        .invoke(
            "hypermedia.surface.transcode_sbs_mcmat",
            &Value::Record(BTreeMap::from([
                ("direction".into(), Value::String("export".into())),
                ("graph".into(), graph),
                ("graph_name".into(), Value::String("RedBrick".into())),
            ])),
        )
        .expect("sbs export");
    let Value::Record(exp_rec) = exported else {
        panic!("expected export record");
    };
    let archive = exp_rec.get("archive").expect("archive handle").clone();
    let recooked = host
        .invoke(
            "hypermedia.surface.transcode_sbs_mcmat",
            &Value::Record(BTreeMap::from([
                ("direction".into(), Value::String("cook".into())),
                ("source".into(), archive),
                ("resolution".into(), Value::U64(16)),
            ])),
        )
        .expect("sbs cook");
    assert!(matches!(recooked, Value::Record(_)));
}

#[test]
fn wave3c_cage_bake_pad_masks_projection_normal_validate_and_export() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);
    let mesh = unit_quad_mesh(&mut host);

    // 4. bake_mesh_maps_cage
    let baked = host
        .invoke(
            "hypermedia.surface.bake_mesh_maps_cage",
            &Value::Record(BTreeMap::from([
                ("mesh".into(), mesh.clone()),
                ("resolution".into(), Value::U64(32)),
                ("samples".into(), Value::U64(4)),
                (
                    "maps".into(),
                    Value::List(vec![
                        Value::String("ao".into()),
                        Value::String("curvature".into()),
                        Value::String("bent_normal".into()),
                        Value::String("height".into()),
                        Value::String("position".into()),
                    ]),
                ),
            ])),
        )
        .expect("bake_mesh_maps_cage");
    let Value::Record(baked_rec) = baked else {
        panic!("expected baked record");
    };
    let maps_val = baked_rec.get("maps").expect("maps").clone();
    let Value::Record(ref maps_map) = maps_val else {
        panic!("expected maps record");
    };
    let height_h = maps_map.get("height").expect("height map").clone();
    let ao_h = maps_map.get("ao").expect("ao map").clone();

    // 5. pad_uv_seams
    let padded = host
        .invoke(
            "hypermedia.surface.pad_uv_seams",
            &Value::Record(BTreeMap::from([
                ("image".into(), ao_h.clone()),
                ("mode".into(), Value::String("diffusion".into())),
                ("radius_px".into(), Value::U64(4)),
            ])),
        )
        .expect("pad_uv_seams");
    assert!(matches!(padded, Value::Record(_)));

    // 6. generate_mesh_mask
    let mask = host
        .invoke(
            "hypermedia.surface.generate_mesh_mask",
            &Value::Record(BTreeMap::from([
                ("generator".into(), Value::String("edge_wear".into())),
                ("mesh_maps".into(), maps_val.clone()),
                ("balance".into(), Value::F64(0.55)),
                ("contrast".into(), Value::F64(0.4)),
            ])),
        )
        .expect("generate_mesh_mask");
    assert!(matches!(mask, Value::Record(_)));

    // 7. project_3d_pattern
    let proj = host
        .invoke(
            "hypermedia.surface.project_3d_pattern",
            &Value::Record(BTreeMap::from([
                ("mesh".into(), mesh),
                ("source_kind".into(), Value::String("procedural".into())),
                ("procedural".into(), Value::String("wood".into())),
                ("projection".into(), Value::String("triplanar".into())),
                ("resolution".into(), Value::U64(32)),
            ])),
        )
        .expect("project_3d_pattern");
    let Value::Record(proj_rec) = proj else {
        panic!("expected projected record");
    };
    let proj_img = proj_rec.get("image").expect("projected image").clone();

    // 8. height_to_normal
    let h2n = host
        .invoke(
            "hypermedia.surface.height_to_normal",
            &Value::Record(BTreeMap::from([
                ("height".into(), height_h),
                ("world_units".into(), Value::Bool(true)),
                ("surface_size_cm".into(), Value::F64(300.0)),
                ("height_depth_cm".into(), Value::F64(16.0)),
                ("convention".into(), Value::String("opengl".into())),
            ])),
        )
        .expect("height_to_normal");
    let Value::Record(h2n_rec) = h2n else {
        panic!("expected normal record");
    };
    let normal_h = h2n_rec.get("normal").expect("normal handle").clone();

    // 9. validate_pbr_albedo (should flag pure black dielectric as violation)
    let dark = host.store_rgba(8, 8, vec![[10, 10, 10, 255]; 64]).expect("store dark");
    let bad = host
        .invoke(
            "hypermedia.surface.validate_pbr_albedo",
            &Value::Record(BTreeMap::from([("base_color".into(), dark)])),
        )
        .expect("validate dark");
    if let Value::Record(r) = bad {
        assert_eq!(r.get("passed"), Some(&Value::Bool(false)));
        assert_eq!(r.get("violation_texels"), Some(&Value::U64(64)));
    }

    let valid_albedo = host
        .store_rgba(32, 32, vec![[140, 130, 120, 255]; 1024])
        .expect("store valid");
    let good = host
        .invoke(
            "hypermedia.surface.validate_pbr_albedo",
            &Value::Record(BTreeMap::from([("base_color".into(), valid_albedo.clone())])),
        )
        .expect("validate good");
    if let Value::Record(r) = good {
        assert_eq!(r.get("passed"), Some(&Value::Bool(true)));
    }

    // 10. export_packed_texture_set (glTF ORM + Unity HDRP MaskMap)
    let exp_gltf = host
        .invoke(
            "hypermedia.surface.export_packed_texture_set",
            &Value::Record(BTreeMap::from([
                ("preset".into(), Value::String("gltf".into())),
                ("texture_set_name".into(), Value::String("OakPlank".into())),
                (
                    "channels".into(),
                    Value::Record(BTreeMap::from([
                        ("base_color".into(), valid_albedo.clone()),
                        ("normal".into(), normal_h.clone()),
                        ("ao".into(), ao_h.clone()),
                        ("roughness".into(), proj_img.clone()),
                    ])),
                ),
            ])),
        )
        .expect("export gltf");
    assert!(matches!(exp_gltf, Value::Record(_)));

    let exp_unity = host
        .invoke(
            "hypermedia.surface.export_packed_texture_set",
            &Value::Record(BTreeMap::from([
                ("preset".into(), Value::String("unity_hdrp".into())),
                ("bit_depth".into(), Value::U64(16)),
                ("normal_convention".into(), Value::String("directx".into())),
                (
                    "channels".into(),
                    Value::Record(BTreeMap::from([
                        ("base_color".into(), valid_albedo),
                        ("normal".into(), normal_h),
                        ("ao".into(), ao_h),
                        ("roughness".into(), proj_img),
                    ])),
                ),
            ])),
        )
        .expect("export unity_hdrp");
    assert!(matches!(exp_unity, Value::Record(_)));
}

#[test]
fn wave3c_emf_schema134_fail_closed_and_jakob_uplift() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    let graph = Value::Record(BTreeMap::from([(
        "nodes".into(),
        Value::List(vec![Value::Record(BTreeMap::from([
            ("id".into(), Value::String("base".into())),
            ("op".into(), Value::String("uniform".into())),
        ]))]),
    )]));

    // VIS_ONLY rejects non-visible ThermalLwIr standpoint fail-closed
    let rejected = host.invoke(
        "hypermedia.surface.cook_material_graph",
        &Value::Record(BTreeMap::from([
            ("graph".into(), graph.clone()),
            ("resolution".into(), Value::U64(16)),
            ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
            ("emf_standpoint".into(), Value::String("ThermalLwIr".into())),
        ])),
    );
    assert!(rejected.is_err(), "VIS_ONLY must fail-closed on ThermalLwIr");

    // EMPIRICAL admits ThermalLwIr and emits Schema 134 emf_binding with Jakob coefficients
    let admitted = host
        .invoke(
            "hypermedia.surface.cook_material_graph",
            &Value::Record(BTreeMap::from([
                ("graph".into(), graph),
                ("resolution".into(), Value::U64(16)),
                ("epistemic_class".into(), Value::String("EMPIRICAL".into())),
                ("emf_standpoint".into(), Value::String("ThermalLwIr".into())),
            ])),
        )
        .expect("EMPIRICAL should admit ThermalLwIr");
    let Value::Record(rec) = admitted else {
        panic!("expected record");
    };
    let Some(Value::Record(emf)) = rec.get("emf_binding") else {
        panic!("expected emf_binding");
    };
    assert_eq!(
        emf.get("schema"),
        Some(&Value::String("qualia.emf.schema134/v1".into()))
    );
    assert_eq!(
        emf.get("epistemic_class"),
        Some(&Value::String("EMPIRICAL".into()))
    );
    assert_eq!(emf.get("validity_mask"), Some(&Value::U64(0x3F)));
}
