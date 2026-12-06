//! Unit tests for Wave 6A (Volume III Pillars 13.1–13.3, `#629–#656`, 28 morphisms).

use crate::{AssetHost, AssetWorkspace, ToolLimits};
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
