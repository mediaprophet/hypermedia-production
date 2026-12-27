// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Round-trip and specification tests for MVT 2.1 `.pbf` protobuf decoding/encoding,
//! shoelace winding-order hole classification, all 7 property value types, and extent scaling.

use super::*;
use crate::{Point2D, Polygon2D};

#[test]
fn mvt_pbf_roundtrip_polygon_hole_line_point_and_all_property_types() {
    // Exterior ring (CCW input gets auto-oriented clockwise/positive signed area in MVT screen coords)
    let exterior = vec![
        Point2D::new(100.0, 100.0),
        Point2D::new(100.0, 900.0),
        Point2D::new(900.0, 900.0),
        Point2D::new(900.0, 100.0),
        Point2D::new(100.0, 100.0),
    ];
    // Interior hole ring (CW input gets auto-oriented CCW/negative signed area)
    let hole = vec![
        Point2D::new(300.0, 300.0),
        Point2D::new(600.0, 300.0),
        Point2D::new(600.0, 600.0),
        Point2D::new(300.0, 600.0),
        Point2D::new(300.0, 300.0),
    ];
    let poly_feat = MvtFeature::new(
        Some(101),
        Geometry::Polygon(Polygon2D::new(exterior, vec![hole])),
        vec![
            ("name".into(), MvtValue::String("Cotter Reserve".into())),
            ("area_km2".into(), MvtValue::Double(12.345)),
            ("elevation_m".into(), MvtValue::Float(531.5)),
            ("delta_mm".into(), MvtValue::Sint(-42)),
            ("rank".into(), MvtValue::Int(-7)),
            ("osm_id".into(), MvtValue::Uint(987_654_321)),
            ("public_access".into(), MvtValue::Bool(true)),
        ],
    );
    let line_feat = MvtFeature::new(
        Some(202),
        Geometry::LineString(vec![
            Point2D::new(20.0, 40.0),
            Point2D::new(180.0, 220.0),
            Point2D::new(400.0, 310.0),
        ]),
        vec![("waterway".into(), MvtValue::String("river".into()))],
    );
    let point_feat = MvtFeature::new(
        Some(303),
        Geometry::Point(Point2D::new(512.0, 256.0)),
        vec![("site".into(), MvtValue::String("gauge".into()))],
    );

    let tile = MvtTile {
        layers: vec![MvtLayer::new(
            "cotter_hydrology",
            4096,
            vec![poly_feat, line_feat, point_feat],
        )],
    };

    let pbf = encode_mvt_tile(&tile).expect("encode MVT .pbf");
    assert!(!pbf.is_empty());

    let decoded = decode_mvt_tile(&pbf).expect("decode MVT .pbf");
    assert_eq!(decoded.layers.len(), 1);
    let layer = &decoded.layers[0];
    assert_eq!(layer.version, 2);
    assert_eq!(layer.name, "cotter_hydrology");
    assert_eq!(layer.extent, 4096);
    assert_eq!(layer.features.len(), 3);

    // Polygon + interior hole preserved via shoelace winding order
    let f0 = &layer.features[0];
    assert_eq!(f0.id, Some(101));
    assert_eq!(f0.geom_type, MvtGeomType::Polygon);
    match f0.geometry.as_ref().expect("polygon geometry") {
        Geometry::Polygon(p) => {
            assert!(shoelace_signed_area(&p.exterior) > 0.0, "exterior must have positive area");
            assert_eq!(p.interiors.len(), 1, "hole ring must be classified as interior");
            assert!(shoelace_signed_area(&p.interiors[0]) < 0.0, "hole must have negative area");
        }
        other => panic!("Expected Polygon, got {other:?}"),
    }
    assert_eq!(f0.properties.len(), 7);
    assert_eq!(f0.properties[0], ("name".into(), MvtValue::String("Cotter Reserve".into())));
    assert_eq!(f0.properties[1], ("area_km2".into(), MvtValue::Double(12.345)));
    assert_eq!(f0.properties[2], ("elevation_m".into(), MvtValue::Float(531.5)));
    assert_eq!(f0.properties[3], ("delta_mm".into(), MvtValue::Sint(-42)));
    assert_eq!(f0.properties[4], ("rank".into(), MvtValue::Int(-7)));
    assert_eq!(f0.properties[5], ("osm_id".into(), MvtValue::Uint(987_654_321)));
    assert_eq!(f0.properties[6], ("public_access".into(), MvtValue::Bool(true)));

    // LineString
    let f1 = &layer.features[1];
    assert_eq!(f1.id, Some(202));
    assert_eq!(
        f1.geometry,
        Some(Geometry::LineString(vec![
            Point2D::new(20.0, 40.0),
            Point2D::new(180.0, 220.0),
            Point2D::new(400.0, 310.0),
        ]))
    );

    // Point
    let f2 = &layer.features[2];
    assert_eq!(f2.id, Some(303));
    assert_eq!(f2.geometry, Some(Geometry::Point(Point2D::new(512.0, 256.0))));
}

#[test]
fn mvt_extent_scaling_and_fail_closed_protobuf_errors() {
    let geom = Geometry::Point(Point2D::new(0.25, 0.75));
    let (gt, cmds) = encode_mvt_geometry_scaled(&geom, 512).expect("encode scaled");
    assert_eq!(gt, MvtGeomType::Point);
    let raw = decode_mvt_geometry(gt, &cmds).expect("raw decode");
    assert_eq!(raw, Geometry::Point(Point2D::new(128.0, 384.0)));
    let norm = decode_mvt_geometry_scaled(gt, &cmds, 512).expect("scaled decode");
    assert_eq!(norm, geom);

    // Truncated length-delimited field fails closed
    assert!(decode_mvt_tile(&[0x1A, 0x20, 0x01, 0x02]).is_err());
    // Unknown wire type 6 fails closed
    assert!(decode_mvt_tile(&[(3 << 3) | 6]).is_err());
}
