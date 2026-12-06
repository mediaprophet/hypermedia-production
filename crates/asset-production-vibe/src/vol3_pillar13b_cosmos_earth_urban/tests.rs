//! Unit tests for Wave 6B (Volume III Pillars 13.4–13.10, `#657–#690`, 34 morphisms).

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
    }

    // Fail-closed unknown argument check
    let mut bad = BTreeMap::new();
    bad.insert("nonexistent_param".into(), Value::I64(1));
    assert!(host
        .invoke("qualia.urbanism.solve_solar_setback_envelope_and_form_code", &Value::Record(bad))
        .is_err());
}
