//! Wave 4H (`WP-47`, `#544–#558`) unit tests:
//! invocation, physical invariants, Sanctuary consent & fail-closed checks, and determinism.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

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
fn wave_4h_quantum_plasma_md_and_radiation_pass_invariants() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #544 Boltzmann S_N + CRAM Bateman
    let r544 = host
        .invoke("qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman", &empty_args())
        .expect("#544 Boltzmann");
    let Value::Record(m544) = r544 else { panic!("expected record") };
    let Some(Value::F64(merr)) = m544.get("bateman_mass_balance_err") else { panic!("missing merr") };
    assert!(*merr < 1.0e-12, "Bateman mass balance err={merr}");

    // #545 3D3V relativistic Boris PIC + MHD + Grad-Shafranov
    let r545 = host
        .invoke("hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd", &empty_args())
        .expect("#545 PIC/MHD");
    let Value::Record(m545) = r545 else { panic!("expected record") };
    let Some(Value::F64(gam)) = m545.get("mean_lorentz_gamma") else { panic!("missing gamma") };
    assert!(*gam > 1.0, "relativistic gamma must exceed 1.0");

    // #546 3D GTO STO-3G DFT + TD-DFT
    let r546 = host
        .invoke("qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft", &empty_args())
        .expect("#546 3D DFT");
    let Value::Record(m546) = r546 else { panic!("expected record") };
    let Some(Value::F64(e_tot)) = m546.get("total_energy_ha") else { panic!("missing energy") };
    assert!(*e_tot < 0.0, "bound H2 total energy must be negative, got {e_tot}");

    // Determinism check on #546
    let r546_b = host
        .invoke("qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft", &empty_args())
        .expect("#546 repeat");
    let Value::Record(m546_b) = r546_b else { panic!("expected record") };
    assert_eq!(m546.get("sha256"), m546_b.get("sha256"));

    // #547 All-atom MD + SHAKE + SPME + ReaxFF
    let r547 = host
        .invoke("qualia.chemistry.step_all_atom_reactive_md_and_pme", &empty_args())
        .expect("#547 MD/SPME");
    let Value::Record(m547) = r547 else { panic!("expected record") };
    let Some(Value::F64(serr)) = m547.get("shake_bond_error_nm") else { panic!("missing shake err") };
    assert!(*serr < 1.0e-5, "SHAKE bond length error too high: {serr}");
}

#[test]
fn wave_4h_clinical_neuro_pbpk_morpho_wound_and_resection() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #548 Clinical imaging under Sanctuary Sphere::Selfhood consent
    let r548 = host
        .invoke("qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound", &empty_args())
        .expect("#548 clinical");
    let Value::Record(m548) = r548 else { panic!("expected record") };
    assert_eq!(m548.get("custody_sphere"), Some(&Value::String("Sphere::Selfhood".into())));
    // Fail-closed without Sanctuary consent
    let no_consent = Value::Record(BTreeMap::from([(
        "sanctuary_selfhood_consent".into(),
        Value::Bool(false),
    )]));
    assert!(host.invoke("qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound", &no_consent).is_err());

    // #549 Hines branched cable & ephaptics
    let r549 = host
        .invoke("qualia.neuro.solve_branched_hines_connectome_and_ephaptics", &empty_args())
        .expect("#549 Hines");
    let Value::Record(m549) = r549 else { panic!("expected record") };
    let Some(Value::F64(soma_mv)) = m549.get("peak_soma_mv") else { panic!("missing soma") };
    assert!(*soma_mv > -65.0, "excitatory synapse + ephaptic drive should depolarize soma");

    // #550 14-organ WBPBPK/PD
    let r550 = host
        .invoke("qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion", &empty_args())
        .expect("#550 PBPK");
    let Value::Record(m550) = r550 else { panic!("expected record") };
    assert_eq!(m550.get("organ_count"), Some(&Value::I64(14)));

    // #551 Biopolymer & morphoelastic tissue
    let r551 = host
        .invoke("qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue", &empty_args())
        .expect("#551 morpho");
    let Value::Record(m551) = r551 else { panic!("expected record") };
    let Some(Value::F64(det_fg)) = m551.get("det_growth_tensor_fg") else { panic!("missing fg") };
    assert!(*det_fg > 1.0);

    // #552 Chemotactic wound repair & SEIR
    let r552 = host
        .invoke("qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir", &empty_args())
        .expect("#552 wound/SEIR");
    let Value::Record(m552) = r552 else { panic!("expected record") };
    let Some(Value::F64(closure)) = m552.get("wound_closure_fraction") else { panic!("missing closure") };
    assert!(*closure > 0.5);

    // #553 Anatomical resection & Cosserat suture
    let r553 = host
        .invoke("qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture", &empty_args())
        .expect("#553 resection");
    let Value::Record(m553) = r553 else { panic!("expected record") };
    assert_eq!(m553.get("suture_closure_stable"), Some(&Value::Bool(true)));
}

#[test]
fn wave_4h_fabrication_geodesy_infra_and_accessibility_pass() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #554 Cross-WLF/Tait moldflow + CFRP drape
    let r554 = host
        .invoke("hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape", &empty_args())
        .expect("#554 moldflow");
    let Value::Record(m554) = r554 else { panic!("expected record") };
    assert_eq!(m554.get("cfrp_wrinkling_risk"), Some(&Value::Bool(false)));

    // #555 5-axis trochoidal/swarf CAM
    let r555 = host
        .invoke("hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam", &empty_args())
        .expect("#555 CAM");
    let Value::Record(m555) = r555 else { panic!("expected record") };
    assert_eq!(m555.get("bvh_collision_free"), Some(&Value::Bool(true)));

    // #556 Glaciology & Okada rupture
    let r556 = host
        .invoke("hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture", &empty_args())
        .expect("#556 glaciology");
    let Value::Record(m556) = r556 else { panic!("expected record") };
    let Some(Value::F64(uplift)) = m556.get("okada_max_uplift_m") else { panic!("missing uplift") };
    assert!(*uplift > 0.0);

    // #557 Traffic IDM + EPANET GGA + MOC surge
    let r557 = host
        .invoke("hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge", &empty_args())
        .expect("#557 infra");
    let Value::Record(m557) = r557 else { panic!("expected record") };
    let Some(Value::F64(res)) = m557.get("epanet_gga_loop_residual") else { panic!("missing res") };
    assert!(*res < 1.0e-5, "EPANET GGA loop headloss residual={res}");

    // #558 UEB/Nemeth Braille + ITU-R BT.1702-3 HDR
    let r558 = host
        .invoke("qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr", &empty_args())
        .expect("#558 Braille/BT.1702");
    let Value::Record(m558) = r558 else { panic!("expected record") };
    assert_eq!(m558.get("bt1702_3_compliant"), Some(&Value::Bool(true)));
    let Some(Value::String(br)) = m558.get("braille_unicode") else { panic!("missing braille") };
    assert!(br.contains('⠼'), "expected UEB numeric indicator in '{br}'");

    // Verify BT.1702-3 detects hazardous high-rate HDR flash
    let hazard = Value::Record(BTreeMap::from([
        ("transfer_mode".into(), Value::String("pq".into())),
        ("flash_rate_hz".into(), Value::F64(8.0)),
        ("delta_luminance_nits".into(), Value::F64(250.0)),
    ]));
    let r558_haz = host
        .invoke("qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr", &hazard)
        .expect("#558 hazard");
    let Value::Record(m558_haz) = r558_haz else { panic!("expected record") };
    assert_eq!(m558_haz.get("bt1702_3_compliant"), Some(&Value::Bool(false)));

    // Fail-closed unknown arg check
    let bad = Value::Record(BTreeMap::from([("unknown_flag".into(), Value::Bool(true))]));
    assert!(host.invoke("hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge", &bad).is_err());
}
