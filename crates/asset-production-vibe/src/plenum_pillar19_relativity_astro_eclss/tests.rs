//! Unit tests for Wave 5A (Volume IV Pillar 19, `#581–#588`).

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
fn pillar19_relativity_astro_dtn_geodesy_and_eclss_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #581 Relativistic 1PN frame & proper-time transform
    let r581 = host
        .invoke("hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames", &empty_args())
        .expect("#581");
    let Value::Record(m581) = r581 else { panic!("record") };
    let Value::F64(dtau_dt) = m581["dtau_dt"] else { panic!("dtau_dt") };
    assert!(dtau_dt < 1.0 && dtau_dt > 0.999999, "1PN LEO proper-time dilation {dtau_dt}");
    let Value::F64(shapiro) = m581["shapiro_delay_s"] else { panic!("shapiro") };
    assert!(shapiro > 1.0e-5 && shapiro < 1.0e-3, "Solar conjunction Shapiro delay {shapiro}");

    // #582 CR3BP Lagrange Halo/NRHO & SPICE kernel
    let r582 = host
        .invoke("hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds", &empty_args())
        .expect("#582");
    let Value::Record(m582) = r582 else { panic!("record") };
    let Value::F64(lx) = m582["lagrange_x_nd"] else { panic!("lx") };
    assert!(lx > 1.1 && lx < 1.2, "Earth-Moon L2 x={lx}");
    let Value::F64(drift) = m582["max_jacobi_drift"] else { panic!("drift") };
    assert!(drift < 1.0e-4, "Jacobi energy drift too large: {drift}");

    // #583 Minkowski light-cone NQuin causality
    let r583 = host
        .invoke("qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks", &empty_args())
        .expect("#583");
    let Value::Record(m583) = r583 else { panic!("record") };
    assert_eq!(m583["primary_causal_class"], Value::String("timelike_causal_past".into()));
    assert_eq!(m583["peer_causal_class"], Value::String("spacelike_concurrent".into()));
    assert_eq!(m583["merged_causal_count"], Value::I64(1));
    assert_eq!(m583["concurrent_branch_count"], Value::I64(1));

    // #584 Relativistic worldline aberration, Terrell-Penrose & Doppler beaming
    let r584 = host
        .invoke("qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf", &empty_args())
        .expect("#584");
    let Value::Record(m584) = r584 else { panic!("record") };
    let Value::F64(ab_deg) = m584["aberrated_angle_deg"] else { panic!("ab_deg") };
    assert!(ab_deg < 60.0, "Forward relativistic aberration shrinks angle: {ab_deg}");
    let Value::F64(doppler) = m584["doppler_factor"] else { panic!("doppler") };
    assert!(doppler > 1.0, "Approaching blueshift D={doppler}");

    // #585 CCSDS BP7 + CA-Polar deep-space link
    let r585 = host
        .invoke("qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link", &empty_args())
        .expect("#585");
    let Value::Record(m585) = r585 else { panic!("record") };
    assert_eq!(m585["roundtrip_verified"], Value::Bool(true));

    // #586 IAU planetary geodesy & Werner-Scheeres polyhedral gravity
    let r586 = host
        .invoke("hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity", &empty_args())
        .expect("#586");
    let Value::Record(m586) = r586 else { panic!("record") };
    let Value::F64(g_moon) = m586["gravity_m_s2"] else { panic!("g_moon") };
    assert!((g_moon - 1.60).abs() < 0.1, "Lunar gravity at 10km alt: {g_moon}");
    assert_eq!(m586["polyhedral_laplacian_verified"], Value::Bool(true));

    // #587 Subsurface GPR & polar volatiles
    let r587 = host
        .invoke("hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles", &empty_args())
        .expect("#587");
    let Value::Record(m587) = r587 else { panic!("record") };
    let Value::F64(depth) = m587["reflector_depth_m"] else { panic!("depth") };
    assert!(depth > 10.0 && depth < 25.0, "GPR reflector depth {depth}");
    assert_eq!(m587["h2o_cold_trap_stable"], Value::Bool(true));

    // #588 Closed-loop ECLSS mass, thermal & shielding twin
    let r588 = host
        .invoke("qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin", &empty_args())
        .expect("#588");
    let Value::Record(m588) = r588 else { panic!("record") };
    let Value::F64(closure) = m588["overall_water_closure"] else { panic!("closure") };
    assert!(closure > 0.90 && closure < 1.0, "Water closure {closure}");
    assert_eq!(m588["shelter_compliant"], Value::Bool(true));

    // Fail-closed unknown argument & bounds tests
    let mut bad_arg = BTreeMap::new();
    bad_arg.insert("unknown_field".into(), Value::I64(1));
    assert!(host
        .invoke("qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks", &Value::Record(bad_arg))
        .is_err());

    let mut non_pow2 = BTreeMap::new();
    non_pow2.insert("polar_block_len".into(), Value::I64(300));
    assert!(host
        .invoke("qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link", &Value::Record(non_pow2))
        .is_err());
}
