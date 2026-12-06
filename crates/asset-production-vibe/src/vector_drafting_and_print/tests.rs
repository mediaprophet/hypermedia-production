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

#[test]
fn wave3e_vector_blends_perspective_gradient_mesh_and_kashida() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    let path_a = Value::List(vec![
        Value::List(vec![Value::F64(0.0), Value::F64(0.0)]),
        Value::List(vec![Value::F64(20.0), Value::F64(10.0)]),
        Value::List(vec![Value::F64(40.0), Value::F64(0.0)]),
    ]);

    // 1. interpolate_vector_blend
    let blend = host
        .invoke(
            "hypermedia.locus.interpolate_vector_blend",
            &Value::Record(BTreeMap::from([
                ("mode".into(), Value::String("blend".into())),
                ("path_a".into(), path_a.clone()),
                ("steps".into(), Value::U64(12)),
            ])),
        )
        .expect("interpolate_vector_blend");
    let Value::Record(brec) = blend else { panic!("expected record") };
    assert_eq!(brec.get("generated_count"), Some(&Value::U64(12)));

    // 2. project_perspective_grid
    let persp = host
        .invoke(
            "hypermedia.locus.project_perspective_grid",
            &Value::Record(BTreeMap::from([
                ("polygon".into(), path_a),
                ("mode".into(), Value::String("2pt".into())),
                ("plane".into(), Value::String("left".into())),
            ])),
        )
        .expect("project_perspective_grid");
    assert!(matches!(persp, Value::Record(_)));

    // 3. synthesize_gradient_mesh + EMF VIS_ONLY fail-closed check
    let colors = Value::List(vec![
        Value::List(vec![Value::F64(0.9), Value::F64(0.2), Value::F64(0.4)]),
        Value::List(vec![Value::F64(0.2), Value::F64(0.7), Value::F64(0.9)]),
        Value::List(vec![Value::F64(0.95), Value::F64(0.8), Value::F64(0.2)]),
        Value::List(vec![Value::F64(0.4), Value::F64(0.2), Value::F64(0.8)]),
    ]);
    let gm = host
        .invoke(
            "hypermedia.radiance.synthesize_gradient_mesh",
            &Value::Record(BTreeMap::from([
                ("width".into(), Value::U64(32)),
                ("height".into(), Value::U64(32)),
                ("colors".into(), colors.clone()),
            ])),
        )
        .expect("synthesize_gradient_mesh");
    assert!(matches!(gm, Value::Record(_)));

    assert!(
        host.invoke(
            "hypermedia.radiance.synthesize_gradient_mesh",
            &Value::Record(BTreeMap::from([
                ("width".into(), Value::U64(16)),
                ("height".into(), Value::U64(16)),
                ("colors".into(), colors),
                ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
                ("emf_standpoint".into(), Value::String("RfRadar".into())),
            ])),
        )
        .is_err(),
        "VIS_ONLY must fail-closed on RfRadar"
    );

    // 4. shape_kashida_and_type_on_path
    let kash = host
        .invoke(
            "hypermedia.glyph.shape_kashida_and_type_on_path",
            &Value::Record(BTreeMap::from([
                ("text".into(), Value::String("مرحبا بالعالم".into())),
                ("mode".into(), Value::String("kashida".into())),
                ("target_width_pt".into(), Value::F64(220.0)),
            ])),
        )
        .expect("shape_kashida");
    let Value::Record(krec) = kash else { panic!("expected record") };
    assert_eq!(krec.get("rtl"), Some(&Value::Bool(true)));
}

#[test]
fn wave3e_preflight_overkill_hatch_dxf_eps_and_paper_space() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    // 5. preflight_and_tile_print
    let pre = host
        .invoke(
            "hypermedia.discourse.preflight_and_tile_print",
            &Value::Record(BTreeMap::from([
                ("profile".into(), Value::String("print".into())),
                ("artboard_w_mm".into(), Value::F64(420.0)),
                ("artboard_h_mm".into(), Value::F64(594.0)),
                (
                    "placed_images".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("px_w".into(), Value::F64(600.0)),
                        ("placed_w_mm".into(), Value::F64(200.0)),
                    ]))]),
                ),
            ])),
        )
        .expect("preflight_and_tile_print");
    let Value::Record(prec) = pre else { panic!("expected record") };
    assert_eq!(prec.get("preflight_passed"), Some(&Value::Bool(false)));
    assert!(matches!(prec.get("total_sheets"), Some(Value::U64(n)) if *n >= 4));

    // 6. deduplicate_overkill_and_hatch
    let outer = Value::List(vec![
        Value::List(vec![Value::F64(0.0), Value::F64(0.0)]),
        Value::List(vec![Value::F64(100.0), Value::F64(0.0)]),
        Value::List(vec![Value::F64(100.0), Value::F64(100.0)]),
        Value::List(vec![Value::F64(0.0), Value::F64(100.0)]),
    ]);
    let segs = Value::List(vec![
        Value::Record(BTreeMap::from([
            ("a".into(), Value::List(vec![Value::F64(0.0), Value::F64(0.0)])),
            ("b".into(), Value::List(vec![Value::F64(50.0), Value::F64(0.0)])),
        ])),
        // Duplicate in reversed order
        Value::Record(BTreeMap::from([
            ("a".into(), Value::List(vec![Value::F64(50.0), Value::F64(0.0)])),
            ("b".into(), Value::List(vec![Value::F64(0.0), Value::F64(0.0)])),
        ])),
    ]);
    let ovk = host
        .invoke(
            "hypermedia.locus.deduplicate_overkill_and_hatch",
            &Value::Record(BTreeMap::from([
                ("segments".into(), segs),
                ("outer_loop".into(), outer),
                ("pattern".into(), Value::String("ansi31".into())),
            ])),
        )
        .expect("deduplicate_overkill_and_hatch");
    let Value::Record(orec) = ovk else { panic!("expected record") };
    assert_eq!(orec.get("duplicates_removed"), Some(&Value::U64(1)));
    assert!(matches!(orec.get("hatch_stroke_count"), Some(Value::U64(n)) if *n > 0));

    // 7. transcode_dxf_dwg_eps (export -> import roundtrip for dxf & eps)
    let ents = Value::List(vec![
        Value::Record(BTreeMap::from([
            ("layer".into(), Value::String("WALLS".into())),
            ("x1".into(), Value::F64(0.0)),
            ("y1".into(), Value::F64(0.0)),
            ("x2".into(), Value::F64(100.0)),
            ("y2".into(), Value::F64(0.0)),
        ])),
        Value::Record(BTreeMap::from([
            ("layer".into(), Value::String("DIM".into())),
            ("x1".into(), Value::F64(0.0)),
            ("y1".into(), Value::F64(10.0)),
            ("x2".into(), Value::F64(100.0)),
            ("y2".into(), Value::F64(10.0)),
        ])),
    ]);
    for fmt in ["dxf", "eps"] {
        let exp = host
            .invoke(
                "hypermedia.interchange.transcode_dxf_dwg_eps",
                &Value::Record(BTreeMap::from([
                    ("direction".into(), Value::String("export".into())),
                    ("format".into(), Value::String(fmt.into())),
                    ("entities".into(), ents.clone()),
                ])),
            )
            .expect("export dxf/eps");
        let Value::Record(erec) = exp else { panic!("expected export record") };
        let res = erec.get("resource").expect("resource").clone();
        let imp = host
            .invoke(
                "hypermedia.interchange.transcode_dxf_dwg_eps",
                &Value::Record(BTreeMap::from([
                    ("direction".into(), Value::String("import".into())),
                    ("format".into(), Value::String(fmt.into())),
                    ("source".into(), res),
                ])),
            )
            .expect("import dxf/eps");
        let Value::Record(irec) = imp else { panic!("expected import record") };
        assert_eq!(irec.get("entity_count"), Some(&Value::U64(2)));
    }

    // 8. plot_paper_space_sheet (verify frozen_layers excludes DIM)
    let plot = host
        .invoke(
            "hypermedia.discourse.plot_paper_space_sheet",
            &Value::Record(BTreeMap::from([
                ("title".into(), Value::String("Apartment Plan A1".into())),
                ("paper".into(), Value::String("A1".into())),
                ("plot_style".into(), Value::String("monochrome".into())),
                (
                    "viewports".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("scale".into(), Value::F64(0.5)),
                        ("frozen_layers".into(), Value::List(vec![Value::String("DIM".into())])),
                    ]))]),
                ),
                ("entities".into(), ents),
            ])),
        )
        .expect("plot_paper_space_sheet");
    let Value::Record(plrec) = plot else { panic!("expected record") };
    assert_eq!(plrec.get("plotted_entities"), Some(&Value::U64(1)));
}
