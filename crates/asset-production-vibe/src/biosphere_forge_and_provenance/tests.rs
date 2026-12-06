//! Unit tests for Wave 4A morphisms (#461–#475): biosphere-authoring-forge & My Agents provenance.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{AssetHost, AssetWorkspace, ToolLimits};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use vibe::Value;

fn invoke(id: &str, args: BTreeMap<String, Value>) -> Result<Value, String> {
    let cancel = AtomicBool::new(false);
    let limits = ToolLimits::default();
    let mut host = AssetHost {
        workspace: AssetWorkspace::default(),
        inputs: &[],
        limits: &limits,
        cancel: &cancel,
        work: 0,
    };
    host.invoke(id, &Value::Record(args))
}

fn as_rec(v: Value) -> BTreeMap<String, Value> {
    match v {
        Value::Record(r) => r,
        other => panic!("expected Record, got {other:?}"),
    }
}

#[test]
fn wave_4a_arthropod_gait_and_cuticle_emf_happy_and_fail_closed() {
    let r = as_rec(
        invoke(
            "qualia.biosphere.step_arthropod_gait_and_cuticle_emf",
            BTreeMap::from([
                ("body_plan".into(), Value::String("arachnid".into())),
                ("gait_cycle".into(), Value::F64(0.15)),
            ]),
        )
        .expect("arachnid gait"),
    );
    assert_eq!(r.get("leg_count"), Some(&Value::U64(8)));
    assert!(r.contains_key("primary_cuticle_emf"));

    let err = invoke(
        "qualia.biosphere.step_arthropod_gait_and_cuticle_emf",
        BTreeMap::from([("unknown_arg".into(), Value::Bool(true))]),
    )
    .unwrap_err();
    assert!(err.contains("Unknown argument"));

    let err_joint = invoke(
        "qualia.biosphere.step_arthropod_gait_and_cuticle_emf",
        BTreeMap::from([("joint_angle_rad".into(), Value::F64(9.0))]),
    )
    .unwrap_err();
    assert!(err_joint.contains("joint limit"));
}

#[test]
fn wave_4a_skl2_enthesis_admission_and_lineage_remap() {
    let r = as_rec(
        invoke(
            "qualia.anatomy.admit_skl2_enthesis_and_lineage_weights",
            BTreeMap::from([
                ("joint_count".into(), Value::U64(3)),
                ("enthesis_radial_depth_d".into(), Value::F64(0.05)),
                (
                    "derived_to_source_vertex".into(),
                    Value::List(vec![
                        Value::U64(0),
                        Value::U64(1),
                        Value::U64(1),
                        Value::U64(2),
                        Value::U64(3),
                    ]),
                ),
            ]),
        )
        .expect("skl2 admission"),
    );
    assert_eq!(r.get("admitted"), Some(&Value::Bool(true)));
    assert_eq!(r.get("remapped_vertex_count"), Some(&Value::U64(5)));

    let err_depth = invoke(
        "qualia.anatomy.admit_skl2_enthesis_and_lineage_weights",
        BTreeMap::from([("enthesis_radial_depth_d".into(), Value::F64(0.45))]),
    )
    .unwrap_err();
    assert!(err_depth.contains("SKL2 rig admission failed"));
}

#[test]
fn wave_4a_multibranch_sdf_collar_weld_and_growth() {
    let welded = as_rec(
        invoke(
            "hypermedia.manifold.weld_multibranch_sdf_collar_junction",
            BTreeMap::from([
                ("mode".into(), Value::String("weld".into())),
                ("child_count".into(), Value::U64(3)),
            ]),
        )
        .expect("weld collar"),
    );
    assert!(matches!(welded.get("triangle_count"), Some(&Value::U64(t)) if t > 0));
    assert!(welded.contains_key("mesh"));

    let grown = as_rec(
        invoke(
            "hypermedia.manifold.weld_multibranch_sdf_collar_junction",
            BTreeMap::from([("mode".into(), Value::String("growth".into()))]),
        )
        .expect("growth mode"),
    );
    assert!(matches!(grown.get("triangle_count"), Some(&Value::U64(t)) if t > 0));
}

#[test]
fn wave_4a_mycelium_and_slime_mold_lichen() {
    let myc = as_rec(
        invoke(
            "qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence",
            BTreeMap::from([("guild".into(), Value::String("white_rot".into()))]),
        )
        .expect("mycelium"),
    );
    assert!(matches!(myc.get("node_count"), Some(&Value::U64(n)) if n >= 2));
    assert!(myc.contains_key("bioluminescent_emf_cell"));

    let slime = as_rec(
        invoke(
            "qualia.biosphere.step_slime_mold_splash_cup_and_lichen",
            BTreeMap::from([("steps".into(), Value::U64(6))]),
        )
        .expect("slime mold"),
    );
    assert!(matches!(slime.get("physarum_alive_veins"), Some(&Value::U64(v)) if v >= 1));
    assert!(matches!(slime.get("peridiole_flight_state"), Some(&Value::U64(s)) if s >= 1));
}

#[test]
fn wave_4a_environment_hydrometeor_wind_hydro_atmo_pyro() {
    let cryo = as_rec(
        invoke(
            "qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow",
            BTreeMap::from([
                ("air_temp_c".into(), Value::F64(-14.0)),
                ("snowfall_swe_mm_hr".into(), Value::F64(5.0)),
            ]),
        )
        .expect("cryosphere"),
    );
    assert_eq!(cryo.get("crystal_habit"), Some(&Value::String("StellarDendrites".into())));

    let wind = as_rec(
        invoke(
            "qualia.environment.evaluate_orographic_wind_and_canopy_fsi",
            BTreeMap::from([(
                "free_stream_wind_10m".into(),
                Value::List(vec![Value::F64(18.0), Value::F64(0.0)]),
            )]),
        )
        .expect("wind fsi"),
    );
    assert!(matches!(wind.get("dynamic_pressure_pa"), Some(&Value::F64(q)) if q > 0.0));

    let hydro = as_rec(
        invoke(
            "qualia.environment.couple_hydro_capillary_intertidal_and_wakes",
            BTreeMap::from([("water_depth_m".into(), Value::F64(0.4))]),
        )
        .expect("hydro capillary"),
    );
    assert!(matches!(hydro.get("froude_number"), Some(&Value::F64(fr)) if fr > 0.0));
    assert_eq!(hydro.get("dinoflagellate_flashing_cells"), Some(&Value::U64(1)));

    let atmo = as_rec(
        invoke(
            "qualia.environment.evaluate_atmo_electricity_aeolian_and_halos",
            BTreeMap::new(),
        )
        .expect("atmo electricity"),
    );
    assert!(matches!(atmo.get("sky_par_umol_m2_s"), Some(&Value::F64(p)) if p > 0.0));
    assert!(matches!(atmo.get("corona_crit_v_m"), Some(&Value::F64(c)) if c > 1.0e5));

    let pyro = as_rec(
        invoke(
            "qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus",
            BTreeMap::from([("fireline_intensity_kw_m".into(), Value::F64(12_000.0))]),
        )
        .expect("pyro botany"),
    );
    assert!(matches!(pyro.get("plume_top_z_m"), Some(&Value::F64(z)) if z > 100.0));
}

#[test]
fn wave_4a_pedology_fauna_ecology_taxa_and_my_agents_provenance() {
    let ped = as_rec(
        invoke(
            "qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation",
            BTreeMap::from([("bioturbation_species".into(), Value::String("wombat".into()))]),
        )
        .expect("pedology"),
    );
    assert_eq!(ped.get("mired_contacts"), Some(&Value::U64(1)));
    assert!(matches!(ped.get("pullout_force_n"), Some(&Value::F64(f)) if f > 0.0));

    let fauna = as_rec(
        invoke(
            "qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception",
            BTreeMap::from([("gait".into(), Value::String("macropod_hop".into()))]),
        )
        .expect("fauna cpg"),
    );
    assert!(matches!(fauna.get("lwir_exitance_w_m2"), Some(&Value::F64(m)) if m > 100.0));
    assert_eq!(fauna.get("quantum_receptors_valid"), Some(&Value::U64(1)));

    let eco = as_rec(
        invoke(
            "qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons",
            BTreeMap::from([("trampling_passes".into(), Value::F64(25.0))]),
        )
        .expect("ecological persistence"),
    );
    assert_eq!(eco.get("active_trails"), Some(&Value::U64(1)));
    assert!(matches!(eco.get("brewster_reflected_dolp"), Some(&Value::F64(d)) if d > 0.8));

    let taxa = as_rec(
        invoke(
            "qualia.biosphere.compile_taxa_catalog_and_holosonic_sector",
            BTreeMap::from([("kingdom".into(), Value::String("flora".into()))]),
        )
        .expect("taxa holosonic"),
    );
    assert_eq!(taxa.get("entry_count"), Some(&Value::U64(1)));
    assert_eq!(taxa.get("verified_review_gates"), Some(&Value::U64(1)));

    let prov_a = as_rec(
        invoke(
            "qualia.provenance.compile_my_agents_10d_cbld_lineage",
            BTreeMap::from([
                ("asset_iri".into(), Value::String("urn:qualia:asset:koala-01".into())),
                ("principal_did".into(), Value::String("did:qi:timothy".into())),
                ("agent_software_id".into(), Value::String("urn:agent:synth-v1".into())),
                ("supply_expense_cents".into(), Value::U64(1500)),
                ("qar_digest".into(), Value::String("sha256:abcdef0123456789".into())),
                ("qar_expense_cents".into(), Value::U64(500)),
            ]),
        )
        .expect("my agents provenance"),
    );
    let prov_b = as_rec(
        invoke(
            "qualia.provenance.compile_my_agents_10d_cbld_lineage",
            BTreeMap::from([
                ("asset_iri".into(), Value::String("urn:qualia:asset:koala-01".into())),
                ("principal_did".into(), Value::String("did:qi:timothy".into())),
                ("agent_software_id".into(), Value::String("urn:agent:synth-v1".into())),
                ("supply_expense_cents".into(), Value::U64(1500)),
                ("qar_digest".into(), Value::String("sha256:abcdef0123456789".into())),
                ("qar_expense_cents".into(), Value::U64(500)),
            ]),
        )
        .expect("my agents provenance deterministic"),
    );
    assert_eq!(prov_a.get("cbld_sha256_hex"), prov_b.get("cbld_sha256_hex"));
    assert_eq!(prov_a.get("total_underlying_creation_cost_cents"), Some(&Value::I64(2000)));
    assert_eq!(prov_a.get("obligation_pool_cap_cents"), Some(&Value::I64(4000)));

    // Fail-closed non-vendor firewall check: agent cannot equal principal DID
    let err_fw = invoke(
        "qualia.provenance.compile_my_agents_10d_cbld_lineage",
        BTreeMap::from([
            ("principal_did".into(), Value::String("did:qi:timothy".into())),
            ("agent_software_id".into(), Value::String("did:qi:timothy".into())),
        ]),
    )
    .unwrap_err();
    assert!(err_fw.contains("Non-vendor firewall"));
}
