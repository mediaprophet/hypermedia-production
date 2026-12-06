//! Unit tests for Wave 5C (Volume IV Pillar 21, `#597–#604`).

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
fn pillar21_bands_endf6_fgm_gdsii_dc48v_battery_pinch_and_ndt_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #597 Electronic bands, phonon dispersion & CI-NEB
    let r597 = host
        .invoke("qualia.quantum.compute_electronic_band_structure_and_phonon_dispersion", &empty_args())
        .expect("#597");
    let Value::Record(m597) = r597 else { panic!("record") };
    let Value::F64(gap) = m597["electronic_band_gap_ev"] else { panic!("gap") };
    assert!((gap - 1.12).abs() < 0.05, "Si-like 2*Delta gap {gap}");

    // #598 ENDF-6 Doppler-broadened nuclear cross sections & constitutive .m64
    let r598 = host
        .invoke("qualia.matter.compile_endf6_nuclear_cross_sections_and_constitutive_m64", &empty_args())
        .expect("#598");
    let Value::Record(m598) = r598 else { panic!("record") };
    let Value::F64(ratio) = m598["peak_broadened_ratio"] else { panic!("ratio") };
    assert!(ratio > 0.0 && ratio < 1.0, "Doppler broadening lowers peak: {ratio}");

    // #599 FGM voxel alloy & ISRU regolith slicer
    let r599 = host
        .invoke("hypermedia.fabrication.slice_functionally_graded_voxel_alloy_and_isru_regolith", &empty_args())
        .expect("#599");
    let Value::Record(m599) = r599 else { panic!("record") };
    assert_eq!(m599["isru_sinter_window_ok"], Value::Bool(true));

    // #600 GDSII/OASIS lithography DRC/LVS/OPC
    let r600 = host
        .invoke("hypermedia.fabrication.author_and_verify_gdsii_oasis_lithography_drc_lvs_opc", &empty_args())
        .expect("#600");
    let Value::Record(m600) = r600 else { panic!("record") };
    assert_eq!(m600["drc_clean"], Value::Bool(true));
    assert_eq!(m600["lvs_clean"], Value::Bool(true));
    let Value::F64(opc) = m600["opc_serif_bias_nm"] else { panic!("opc") };
    assert!(opc > 0.0, "Sub-wavelength 45nm @ 193nm needs OPC serif bias: {opc}");

    // #601 -48V solar MPPT microgrid & droop bus
    let r601 = host
        .invoke("hypermedia.infrastructure.solve_dc48v_solar_mppt_microgrid_and_droop_bus", &empty_args())
        .expect("#601");
    let Value::Record(m601) = r601 else { panic!("record") };
    assert_eq!(m601["wire_drop_compliant"], Value::Bool(true));
    let Value::F64(p_mppt) = m601["p_mppt_w"] else { panic!("p_mppt") };
    assert!(p_mppt > 1_000.0, "MPPT output {p_mppt} W");

    // #602 Battery EIS, SoH & Kalman RUL
    let r602 = host
        .invoke("qualia.matter.estimate_battery_soh_eis_and_kalman_remaining_useful_life", &empty_args())
        .expect("#602");
    let Value::Record(m602) = r602 else { panic!("record") };
    let Value::F64(rul) = m602["rul_cycles"] else { panic!("rul") };
    assert!(rul > 500.0, "Battery RUL cycles {rul}");

    // #603 Pinch heat-exchanger network & thermal bus
    let r603 = host
        .invoke("qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus", &empty_args())
        .expect("#603");
    let Value::Record(m603) = r603 else { panic!("record") };
    let Value::F64(q_rec) = m603["q_recovered_kw"] else { panic!("q_rec") };
    assert!(q_rec > 200.0, "Pinch recovered heat {q_rec} kW");

    // #604 NDT weld/casting porosity & residual stress certification
    let r604 = host
        .invoke("qualia.materials.certify_nondestructive_weld_casting_porosity_and_residual_stress", &empty_args())
        .expect("#604");
    let Value::Record(m604) = r604 else { panic!("record") };
    assert_eq!(m604["certification_pass"], Value::Bool(true));

    // Fail-closed invalid stream temperatures for Pinch HEX
    let mut bad_temp = BTreeMap::new();
    bad_temp.insert("hot_t_in_k".into(), Value::F64(300.0));
    bad_temp.insert("hot_t_out_k".into(), Value::F64(400.0));
    assert!(host
        .invoke("qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus", &Value::Record(bad_temp))
        .is_err());
}
