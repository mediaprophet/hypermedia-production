// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0

//! Functional & varied-input unit tests for Volume III Pillars 13.4–13.10 (`#657–#690`, 34 morphisms).

use crate::{Artifact, AssetHost, AssetWorkspace, ToolLimits};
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
fn vol3_pillar13b_all_34_cosmos_env_infra_earth_urban_morphisms_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    let ids = [
        "hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris",
        "hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere",
        "hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval",
        "hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum",
        "hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations",
        "hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal",
        "qualia.environment.solve_catchment_richards_vadose_and_groundwater",
        "qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke",
        "qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment",
        "qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort",
        "qualia.environment.step_century_soil_carbon_nitrogen_phosphorus",
        "qualia.environment.model_light_skyglow_and_noise_pollution_sheds",
        "qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability",
        "hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network",
        "hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm",
        "qualia.infrastructure.monitor_bridge_dam_structural_health_twin",
        "qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage",
        "qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp",
        "qualia.oceanography.step_baroclinic_ocean_circulation_and_upwelling",
        "qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves",
        "qualia.oceanography.solve_marine_carbonate_aragonite_and_npzd",
        "qualia.oceanography.propagate_acoustic_sofar_and_tsunami_shallow_water",
        "qualia.meteorology.step_mesoscale_compressible_weather_fronts",
        "qualia.meteorology.step_two_moment_cloud_microphysics_and_lightning",
        "qualia.meteorology.render_volumetric_cloudscape_and_weather_radar",
        "qualia.meteorology.generate_stochastic_weather_year_epw",
        "qualia.geology.build_implicit_3d_stratigraphic_fault_fold_model",
        "qualia.geology.grow_karst_cave_conduits_and_speleothems",
        "qualia.geology.simulate_lahar_debris_flow_and_ash_tephra",
        "qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade",
        "qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks",
        "qualia.urbanism.solve_solar_setback_envelope_and_form_code",
        "qualia.urbanism.analyze_space_syntax_isovist_and_walkability",
        "qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting",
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

    // Fail-closed unknown argument check
    let mut bad = BTreeMap::new();
    bad.insert("nonexistent_param".into(), Value::I64(1));
    assert!(host
        .invoke("qualia.urbanism.solve_solar_setback_envelope_and_form_code", &Value::Record(bad))
        .is_err());
}

#[test]
fn vol3_pillar13b_cosmos_ocean_urban_solvers_vary_with_inputs() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // 1. JONSWAP 2D FFT ocean wavefield grows monotonically with wind speed
    let mut calm = BTreeMap::new();
    calm.insert("wind_u10_m_s".into(), Value::F64(6.0));
    calm.insert("fetch_km".into(), Value::F64(120.0));
    let Value::Record(rcalm) = host
        .invoke(
            "qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves",
            &Value::Record(calm),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    let mut gale = BTreeMap::new();
    gale.insert("wind_u10_m_s".into(), Value::F64(24.0));
    gale.insert("fetch_km".into(), Value::F64(450.0));
    let Value::Record(rgale) = host
        .invoke(
            "qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves",
            &Value::Record(gale),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_f64(&rgale, "hs_m") > get_f64(&rcalm, "hs_m"));
    assert!(get_f64(&rgale, "rogue_crest_m") > get_f64(&rcalm, "rogue_crest_m"));

    // 2. Symplectic N-body Hohmann transfer delta-V grows with target semi-major axis
    let mut mars = BTreeMap::new();
    mars.insert("transfer_target_au".into(), Value::F64(1.524));
    let Value::Record(rmars) = host
        .invoke(
            "hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris",
            &Value::Record(mars),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    let mut jup = BTreeMap::new();
    jup.insert("transfer_target_au".into(), Value::F64(5.203));
    let Value::Record(rjup) = host
        .invoke(
            "hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris",
            &Value::Record(jup),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_f64(&rjup, "hohmann_delta_v_m_s") > get_f64(&rmars, "hohmann_delta_v_m_s"));

    // 3. Urban solar setback envelope verifies shadow geometry
    let mut env_args = BTreeMap::new();
    env_args.insert("lot_area_m2".into(), Value::F64(900.0));
    env_args.insert("boundary_setback_m".into(), Value::F64(6.0));
    env_args.insert("winter_solar_alt_deg".into(), Value::F64(34.0));
    let Value::Record(renv) = host
        .invoke(
            "qualia.urbanism.solve_solar_setback_envelope_and_form_code",
            &Value::Record(env_args),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!(get_bool(&renv, "neighbor_winter_sun_preserved"));
    assert!(get_f64(&renv, "max_solar_height_m") > 10.0);

    // 4. Bridge structural health twin reflects frequency drop as stiffness loss
    let mut shm = BTreeMap::new();
    shm.insert("baseline_freq_hz".into(), Value::F64(3.0));
    shm.insert("measured_freq_hz".into(), Value::F64(2.7));
    let Value::Record(rshm) = host
        .invoke(
            "qualia.infrastructure.monitor_bridge_dam_structural_health_twin",
            &Value::Record(shm),
        )
        .unwrap()
    else {
        panic!("expected record");
    };
    assert!((get_f64(&rshm, "stiffness_loss_pct") - 19.0).abs() < 0.1);
}
