// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Functional & round-trip unit tests for Volume III Pillars 13.1–13.3 (`#629–#656`, 28 morphisms).

use crate::{Artifact, AssetHost, AssetWorkspace, ToolLimits};
use locus_geospatial_codecs::{decode_mvt_tile, parse_pmtiles_header, read_pmtiles_tile, TileType};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn empty_args() -> Value {
    Value::Record(BTreeMap::new())
}

fn make_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
    AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits,
        cancel,
        work: 0,
    }
}

fn get_f64(rec: &BTreeMap<String, Value>, key: &str) -> f64 {
    match rec.get(key) {
        Some(Value::F64(v)) => *v,
        other => panic!("expected F64 for '{key}', got {other:?}"),
    }
}

fn get_bool(rec: &BTreeMap<String, Value>, key: &str) -> bool {
    match rec.get(key) {
        Some(Value::Bool(v)) => *v,
        other => panic!("expected Bool for '{key}', got {other:?}"),
    }
}

#[test]
fn vol3_pillar13a_all_28_openworld_geodesy_geospatial_morphisms_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    let ids = [
        "qualia.openworld.rebase_floating_origin_ecef_enu",
        "qualia.openworld.build_spherical_clipmap_lod_rings",
        "qualia.openworld.stream_predictive_world_cells_hmc",
        "qualia.openworld.partition_aoi_interest_and_priority_sync",
        "qualia.openworld.handoff_seamless_zone_authority_lease",
        "qualia.openworld.reconcile_client_prediction_pga_dead_reckoning",
        "qualia.openworld.merge_persistent_world_crdt_deltas",
        "qualia.openworld.witness_deterministic_physics_anticheat",
        "qualia.openworld.route_diegetic_spatial_voice_hoa_opus",
        "qualia.openworld.enforce_parcel_sanctuary_commons_boundary",
        "qualia.openworld.hydrate_dehydrate_offscreen_aliveness",
        "qualia.openworld.carve_spline_roads_rivers_bridges_tunnels",
        "qualia.openworld.compose_enterable_interior_exterior_portals",
        "qualia.openworld.accumulate_dynamic_weather_surface_states",
        "qualia.openworld.orchestrate_emergent_world_event_director",
        "qualia.openworld.project_diegetic_wayfinding_and_cartography",
        "hypermedia.geodesy.transform_crs_datum_and_geoid_undulation",
        "hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry",
        "hypermedia.geodesy.compute_multiscale_geomorphometry_landforms",
        "hypermedia.geodesy.solve_gravity_anomaly_and_magnetic_igrf",
        "hypermedia.geodesy.evolve_alluvial_meander_and_coastal_cliff",
        "hypermedia.geodesy.synthesize_procedural_tectonic_continent",
        "qualia.geospatial.ingest_stac_cog_netcdf_zarr_datacube",
        "qualia.geospatial.build_pmtiles_mvt_vector_pyramid",
        "qualia.geospatial.compute_viewshed_solar_horizon_and_fresnel",
        "qualia.geospatial.delineate_watershed_strahler_and_flood_inundation",
        "qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor",
        "qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism",
    ];
    for id in ids {
        let res = host.invoke(id, &empty_args()).unwrap_or_else(|e| panic!("{id}: {e}"));
        let Value::Record(rec) = res else { panic!("{id} must return record") };
        assert!(rec.contains_key("receipt_sha256"), "{id} missing receipt_sha256");
        assert!(get_bool(&rec, "holo_v2_sealed"), "{id} must pass real HOLO 0x0306 inspection");
        let mesh_h = rec.get("mesh_handle").expect("mesh_handle missing");
        let Artifact::Mesh(mesh) = host.workspace.get(mesh_h).expect("mesh artifact present") else {
            panic!("{id} mesh_handle must resolve to Artifact::Mesh");
        };
        assert!(!mesh.triangles.is_empty(), "{id} emitted empty mesh");
    }

    // Fail-closed checks: unauthorized CRDT parcel write & inverted PMTiles zoom
    let mut unauth = BTreeMap::new();
    unauth.insert("parcel_write_authorized".into(), Value::Bool(false));
    assert!(host
        .invoke("qualia.openworld.merge_persistent_world_crdt_deltas", &Value::Record(unauth))
        .is_err());

    let mut bad_zoom = BTreeMap::new();
    bad_zoom.insert("min_zoom".into(), Value::I64(12));
    bad_zoom.insert("max_zoom".into(), Value::I64(4));
    assert!(host
        .invoke("qualia.geospatial.build_pmtiles_mvt_vector_pyramid", &Value::Record(bad_zoom))
        .is_err());
}

#[test]
fn vol3_pillar13a_pmtiles_v3_127b_and_mvt_pbf_roundtrip_on_varied_inputs() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    let mut args = BTreeMap::new();
    args.insert("min_zoom".into(), Value::I64(2));
    args.insert("max_zoom".into(), Value::I64(5));
    args.insert("feature_count".into(), Value::I64(16));
    args.insert("simplify_tolerance_px".into(), Value::F64(2.5));

    let Value::Record(rec) = host
        .invoke("qualia.geospatial.build_pmtiles_mvt_vector_pyramid", &Value::Record(args))
        .expect("pmtiles pyramid build")
    else {
        panic!("expected record");
    };
    assert!(get_bool(&rec, "hilbert_ordered"));
    assert!(get_bool(&rec, "mvt_roundtrip_verified"));
    let pmt_handle = rec.get("pmtiles_archive").expect("pmtiles_archive missing");
    let Artifact::Encoded(res) = host.workspace.get(pmt_handle).expect("encoded artifact") else {
        panic!("expected encoded pmtiles");
    };
    assert!(res.bytes.len() >= 127, "PMTiles archive must be >= 127 B");
    let hdr = parse_pmtiles_header(&res.bytes).expect("valid 127 B PMTiles v3 header");
    assert_eq!(hdr.min_zoom, 2);
    assert_eq!(hdr.max_zoom, 5);
    assert_eq!(hdr.tile_type, TileType::Mvt);
    let tile_bytes = read_pmtiles_tile(&res.bytes, 2, 0, 0)
        .expect("read tile ok")
        .expect("tile present");
    let mvt = decode_mvt_tile(&tile_bytes).expect("decode MVT .pbf");
    assert_eq!(mvt.layers.len(), 1);
    assert_eq!(mvt.layers[0].features.len(), 16);
}

#[test]
fn vol3_pillar13a_geodesy_and_openworld_outputs_vary_with_inputs() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // 1. Geodesic CRS datum transform varies with latitude & CRS pair
    let mut a1 = BTreeMap::new();
    a1.insert("lat_deg".into(), Value::F64(-35.33));
    a1.insert("lon_deg".into(), Value::F64(148.95));
    a1.insert("source_crs".into(), Value::String("ITRF2020".into()));
    a1.insert("target_crs".into(), Value::String("GDA2020".into()));
    a1.insert("epoch_year".into(), Value::F64(2030.0));
    let Value::Record(r1) = host
        .invoke("hypermedia.geodesy.transform_crs_datum_and_geoid_undulation", &Value::Record(a1))
        .unwrap()
    else {
        panic!("expected record");
    };

    let mut a2 = BTreeMap::new();
    a2.insert("lat_deg".into(), Value::F64(-12.46));
    a2.insert("lon_deg".into(), Value::F64(130.84));
    a2.insert("source_crs".into(), Value::String("GDA2020".into()));
    a2.insert("target_crs".into(), Value::String("GDA2020".into()));
    a2.insert("epoch_year".into(), Value::F64(2030.0));
    let Value::Record(r2) = host
        .invoke("hypermedia.geodesy.transform_crs_datum_and_geoid_undulation", &Value::Record(a2))
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_f64(&r1, "plate_shift_m") > 0.5);
    assert_eq!(get_f64(&r2, "plate_shift_m"), 0.0);
    assert!((get_f64(&r1, "geoid_undulation_n_m") - get_f64(&r2, "geoid_undulation_n_m")).abs() > 1.0);

    // 2. Floating-origin ENU rebase triggers only beyond threshold
    let mut far = BTreeMap::new();
    far.insert("target_lat_deg".into(), Value::F64(-36.25));
    far.insert("sector_threshold_m".into(), Value::F64(4_096.0));
    let Value::Record(rfar) = host
        .invoke("qualia.openworld.rebase_floating_origin_ecef_enu", &Value::Record(far))
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_bool(&rfar, "rebase_triggered"));
    assert!(get_f64(&rfar, "geodesic_surface_m") > 20_000.0);

    // 3. DEM fusion verifies priority-flood sink removal & varies with elevation inputs
    let mut dem = BTreeMap::new();
    dem.insert("lidar_elev_m".into(), Value::F64(420.0));
    dem.insert("dem_elev_m".into(), Value::F64(425.0));
    dem.insert("bathy_depth_m".into(), Value::F64(-35.0));
    let Value::Record(rdem) = host
        .invoke("hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry", &Value::Record(dem))
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_bool(&rdem, "sink_breach_enforced"));
    assert!(get_f64(&rdem, "fused_elev_m") > 419.0 && get_f64(&rdem, "fused_elev_m") < 425.0);

    // 4. CRDT merge verifies commutativity & QAR rollback
    let mut crdt = BTreeMap::new();
    crdt.insert("local_ops".into(), Value::I64(14));
    crdt.insert("remote_ops".into(), Value::I64(19));
    crdt.insert("overlapping_voxels".into(), Value::I64(5));
    let Value::Record(rcrdt) = host
        .invoke("qualia.openworld.merge_persistent_world_crdt_deltas", &Value::Record(crdt))
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_bool(&rcrdt, "commutativity_guaranteed"));
    assert!(get_bool(&rcrdt, "qar_rollback_enabled"));
    assert_eq!(rcrdt.get("merged_ops"), Some(&Value::I64(28)));

    // 5. Enterable portal graph BFS reachability check
    let mut bldg = BTreeMap::new();
    bldg.insert("footprint_area_m2".into(), Value::F64(240.0));
    bldg.insert("storeys".into(), Value::I64(4));
    bldg.insert("window_wall_ratio".into(), Value::F64(0.35));
    let Value::Record(rbldg) = host
        .invoke("qualia.openworld.compose_enterable_interior_exterior_portals", &Value::Record(bldg))
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_bool(&rbldg, "walk_in_seamless"));
}
