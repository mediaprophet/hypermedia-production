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
fn wave3d_cell_grid_splines_reconstruct_and_frames() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    // 1. plan_cell_grid
    let outer = Value::List(vec![
        Value::List(vec![Value::F64(0.0), Value::F64(0.0)]),
        Value::List(vec![Value::F64(40.0), Value::F64(0.0)]),
        Value::List(vec![Value::F64(40.0), Value::F64(30.0)]),
        Value::List(vec![Value::F64(0.0), Value::F64(30.0)]),
    ]);
    let grid = host
        .invoke(
            "hypermedia.locus.plan_cell_grid",
            &Value::Record(BTreeMap::from([
                ("outer_loop".into(), outer),
                ("shape".into(), Value::String("hexagon".into())),
                ("cell_size_mm".into(), Value::F64(5.0)),
                ("web_mm".into(), Value::F64(1.5)),
            ])),
        )
        .expect("plan_cell_grid");
    let Value::Record(grec) = grid else { panic!("expected record") };
    assert!(matches!(grec.get("cell_count"), Some(Value::U64(n)) if *n > 0));

    // 2. synthesize_shaft_spline (involute + EMF fail-closed check)
    let spline = host
        .invoke(
            "hypermedia.manifold.synthesize_shaft_spline",
            &Value::Record(BTreeMap::from([
                ("kind".into(), Value::String("involute".into())),
                ("teeth".into(), Value::U64(16)),
                ("module_mm".into(), Value::F64(1.5)),
                ("clearance_mm".into(), Value::F64(0.06)),
                ("master_key".into(), Value::String("missing_shaft_tooth".into())),
            ])),
        )
        .expect("synthesize_shaft_spline");
    let Value::Record(srec) = spline else { panic!("expected record") };
    assert_eq!(srec.get("interference_free"), Some(&Value::Bool(true)));
    let shaft_mesh = srec.get("shaft_mesh").expect("shaft_mesh").clone();

    assert!(
        host.invoke(
            "hypermedia.manifold.synthesize_shaft_spline",
            &Value::Record(BTreeMap::from([
                ("teeth".into(), Value::U64(12)),
                ("module_mm".into(), Value::F64(1.5)),
                ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
                ("emf_standpoint".into(), Value::String("ThermalLwIr".into())),
            ])),
        )
        .is_err(),
        "VIS_ONLY must fail-closed on ThermalLwIr"
    );

    // 3. reconstruct_parametric_brep
    let brep = host
        .invoke(
            "hypermedia.manifold.reconstruct_parametric_brep",
            &Value::Record(BTreeMap::from([
                ("mesh".into(), shaft_mesh),
                ("mode".into(), Value::String("reconstruct".into())),
            ])),
        )
        .expect("reconstruct_parametric_brep");
    assert!(matches!(brep, Value::Record(_)));

    // 4. compile_structural_frame
    let frame = host
        .invoke(
            "hypermedia.manifold.compile_structural_frame",
            &Value::Record(BTreeMap::from([
                (
                    "members".into(),
                    Value::List(vec![
                        Value::Record(BTreeMap::from([
                            ("start".into(), Value::List(vec![Value::F64(0.0), Value::F64(0.0), Value::F64(0.0)])),
                            ("end".into(), Value::List(vec![Value::F64(1.0), Value::F64(0.0), Value::F64(0.0)])),
                        ])),
                        Value::Record(BTreeMap::from([
                            ("start".into(), Value::List(vec![Value::F64(1.0), Value::F64(0.0), Value::F64(0.0)])),
                            ("end".into(), Value::List(vec![Value::F64(1.0), Value::F64(0.5), Value::F64(0.0)])),
                        ])),
                    ]),
                ),
                ("profile".into(), Value::String("box".into())),
                ("width_mm".into(), Value::F64(40.0)),
                ("trim".into(), Value::String("miter".into())),
                ("add_gussets".into(), Value::Bool(true)),
            ])),
        )
        .expect("compile_structural_frame");
    let Value::Record(frec) = frame else { panic!("expected record") };
    assert_eq!(frec.get("member_count"), Some(&Value::U64(2)));
}

#[test]
fn wave3d_fabrication_multibody_interchange_and_drawings() {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = test_host(&cancel, &limits);

    // 5. plan_joinery_and_dogbones
    let joinery = host
        .invoke(
            "hypermedia.fabrication.plan_joinery_and_dogbones",
            &Value::Record(BTreeMap::from([
                ("mode".into(), Value::String("dogbone".into())),
                ("plate_thickness_mm".into(), Value::F64(6.0)),
                ("edge_length_mm".into(), Value::F64(120.0)),
                ("tool_radius_mm".into(), Value::F64(3.0)),
            ])),
        )
        .expect("plan_joinery_and_dogbones");
    assert!(matches!(joinery, Value::Record(_)));

    // 6. drill_hole_stack_and_thread
    let holes = host
        .invoke(
            "hypermedia.fabrication.drill_hole_stack_and_thread",
            &Value::Record(BTreeMap::from([
                (
                    "holes".into(),
                    Value::List(vec![
                        Value::Record(BTreeMap::from([
                            ("xy".into(), Value::List(vec![Value::F64(20.0), Value::F64(20.0)])),
                            ("diameter_mm".into(), Value::F64(4.0)),
                            ("depth_mm".into(), Value::F64(8.0)),
                            ("kind".into(), Value::String("tapped".into())),
                            ("thread_pitch_mm".into(), Value::F64(0.7)),
                        ])),
                        Value::Record(BTreeMap::from([
                            ("xy".into(), Value::List(vec![Value::F64(60.0), Value::F64(20.0)])),
                            ("diameter_mm".into(), Value::F64(4.0)),
                            ("depth_mm".into(), Value::F64(8.0)),
                        ])),
                    ]),
                ),
            ])),
        )
        .expect("drill_hole_stack_and_thread");
    let Value::Record(hrec) = holes else { panic!("expected record") };
    assert_eq!(hrec.get("spacing_passed"), Some(&Value::Bool(true)));

    // 7. synthesize_enclosure_features
    let encl = host
        .invoke(
            "hypermedia.fabrication.synthesize_enclosure_features",
            &Value::Record(BTreeMap::from([
                ("length_mm".into(), Value::F64(92.0)),
                ("width_mm".into(), Value::F64(62.0)),
                ("height_mm".into(), Value::F64(28.0)),
                ("polymer".into(), Value::String("PETG".into())),
                (
                    "bosses".into(),
                    Value::List(vec![
                        Value::List(vec![Value::F64(10.0), Value::F64(10.0)]),
                        Value::List(vec![Value::F64(68.0), Value::F64(59.0)]),
                    ]),
                ),
            ])),
        )
        .expect("synthesize_enclosure_features");
    let Value::Record(erec) = encl else { panic!("expected record") };
    assert_eq!(erec.get("dfm_passed"), Some(&Value::Bool(true)));
    let encl_mesh = erec.get("mesh").expect("enclosure mesh").clone();

    // 8. solve_multibody_joints
    let sim = host
        .invoke(
            "hypermedia.kinetics.solve_multibody_joints",
            &Value::Record(BTreeMap::from([
                (
                    "bodies".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("mass_kg".into(), Value::F64(1.2)),
                        ("inertia_kg_m2".into(), Value::F64(0.08)),
                        ("q0".into(), Value::F64(0.5)),
                    ]))]),
                ),
                (
                    "joints".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("kind".into(), Value::String("revolute".into())),
                        ("child".into(), Value::U64(0)),
                    ]))]),
                ),
                ("steps".into(), Value::U64(25)),
            ])),
        )
        .expect("solve_multibody_joints");
    assert!(matches!(sim, Value::Record(_)));

    // 9. export_urdf_and_iges (urdf + iges + 3mf)
    for fmt in ["urdf", "iges", "3mf"] {
        let ex = host
            .invoke(
                "hypermedia.interchange.export_urdf_and_iges",
                &Value::Record(BTreeMap::from([
                    ("format".into(), Value::String(fmt.into())),
                    ("name".into(), Value::String("ArmAssembly".into())),
                    ("mesh".into(), encl_mesh.clone()),
                ])),
            )
            .expect("export_urdf_and_iges");
        assert!(matches!(ex, Value::Record(_)));
    }

    // 10. compile_weld_and_gdt_drawing
    let drw = host
        .invoke(
            "hypermedia.discourse.compile_weld_and_gdt_drawing",
            &Value::Record(BTreeMap::from([
                ("title".into(), Value::String("Frame Weldment Rev A".into())),
                ("sheet".into(), Value::String("A3".into())),
                (
                    "welds".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("kind".into(), Value::String("fillet".into())),
                        ("leg_mm".into(), Value::F64(6.0)),
                        ("length_mm".into(), Value::F64(120.0)),
                    ]))]),
                ),
                (
                    "gdt_callouts".into(),
                    Value::List(vec![Value::Record(BTreeMap::from([
                        ("characteristic".into(), Value::String("perpendicularity".into())),
                        ("tolerance_mm".into(), Value::F64(0.1)),
                        ("datum".into(), Value::String("A".into())),
                    ]))]),
                ),
            ])),
        )
        .expect("compile_weld_and_gdt_drawing");
    let Value::Record(drec) = drw else { panic!("expected record") };
    assert_eq!(drec.get("weld_count"), Some(&Value::U64(1)));
    assert_eq!(drec.get("gdt_callout_count"), Some(&Value::U64(1)));
}
