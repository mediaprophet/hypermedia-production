//! Wave 4G (`WP-46`, `#524–#531`, `#533–#536`) unit tests:
//! invocation, adjoint convergence, bounds & fail-closed checks, and determinism.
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
fn wave_4g_radiance_em_acoustics_and_tract_adjoints_converge_and_fail_closed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #524 PRB SVBRDF + SDFB inverse
    let r524 = host
        .invoke("hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse", &empty_args())
        .expect("#524 PRB SVBRDF");
    let Value::Record(m524) = r524 else { panic!("expected record") };
    assert_eq!(m524.get("loss_decreased"), Some(&Value::Bool(true)));
    assert_eq!(m524.get("prb_memory_order"), Some(&Value::String("O(1)".into())));

    // Determinism check on #524
    let r524_b = host
        .invoke("hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse", &empty_args())
        .expect("#524 repeat");
    let Value::Record(m524_b) = r524_b else { panic!("expected record") };
    assert_eq!(m524.get("sha256"), m524_b.get("sha256"));

    // #525 3D AVM-FDTD topology inverse
    let r525 = host
        .invoke("hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse", &empty_args())
        .expect("#525 AVM-FDTD");
    let Value::Record(m525) = r525 else { panic!("expected record") };
    assert_eq!(m525.get("fom_improved"), Some(&Value::Bool(true)));

    // #526 Convolutive ILRMA + 3D RIR wall absorption inverse
    let r526 = host
        .invoke("hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse", &empty_args())
        .expect("#526 ILRMA");
    let Value::Record(m526) = r526 else { panic!("expected record") };
    let Some(Value::F64(alpha_err)) = m526.get("absorption_abs_error") else { panic!("missing err") };
    assert!(*alpha_err < 0.05, "wall absorption should invert accurately, err={alpha_err}");

    // #530 Synthesizer patch & Kelly-Lochbaum vocal-tract inversion
    let r530 = host
        .invoke("hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract", &empty_args())
        .expect("#530 tract");
    let Value::Record(m530) = r530 else { panic!("expected record") };
    assert_eq!(m530.get("converged"), Some(&Value::Bool(true)));

    // Fail-closed unknown arg check
    let bad = Value::Record(BTreeMap::from([("bogus_param".into(), Value::I64(1))]));
    assert!(host.invoke("hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse", &bad).is_err());
    // Out-of-QUDT-bounds check
    let oob = Value::Record(BTreeMap::from([("eps_min".into(), Value::F64(15.0)), ("eps_max".into(), Value::F64(10.0))]));
    assert!(host.invoke("hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse", &oob).is_err());
}

#[test]
fn wave_4g_kinetics_geodesy_simp_and_rnea_adjoints_converge() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #527 3D NS/D3Q19 Revolve + NCP friction contact adjoint
    let r527 = host
        .invoke("hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint", &empty_args())
        .expect("#527 NS+NCP");
    let Value::Record(m527) = r527 else { panic!("expected record") };
    assert_eq!(m527.get("flow_converged"), Some(&Value::Bool(true)));

    // #528 3D Viscoelastic FWI tomography -> .m64 STRATA
    let r528 = host
        .invoke("hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography", &empty_args())
        .expect("#528 FWI");
    let Value::Record(m528) = r528 else { panic!("expected record") };
    assert_eq!(m528.get("fwi_converged"), Some(&Value::Bool(true)));

    // #529 3D SIMP structural topology + eigenmode adjoint
    let r529 = host
        .invoke("hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint", &empty_args())
        .expect("#529 SIMP");
    let Value::Record(m529) = r529 else { panic!("expected record") };
    assert_eq!(m529.get("compliance_reduced"), Some(&Value::Bool(true)));

    // #535 RNEA + QP GRF + Crowninshield muscle recruitment
    let r535 = host
        .invoke("hypermedia.kinetics.invert_motion_capture_to_pga_dynamics", &empty_args())
        .expect("#535 RNEA");
    let Value::Record(m535) = r535 else { panic!("expected record") };
    let Some(Value::F64(sf)) = m535.get("fracture_safety_factor") else { panic!("missing sf") };
    assert!(*sf > 0.1);
}

#[test]
fn wave_4g_grammar_cnc_forcefield_and_material_graph_inverses() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #531 Grammar & Murray/Da Vinci allometry
    let r531 = host
        .invoke("hypermedia.manifold.invert_procedural_grammar_and_allometry", &empty_args())
        .expect("#531 grammar");
    let Value::Record(m531) = r531 else { panic!("expected record") };
    let Some(Value::F64(gamma)) = m531.get("murray_allometric_exponent") else { panic!("missing gamma") };
    assert!(*gamma > 1.5 && *gamma < 4.0, "unexpected Murray exponent {gamma}");

    // #533 5-axis CNC dexel swept volume
    let r533 = host
        .invoke("hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume", &empty_args())
        .expect("#533 CNC");
    let Value::Record(m533) = r533 else { panic!("expected record") };
    let Some(Value::F64(vol)) = m533.get("removed_volume_mm3") else { panic!("missing vol") };
    assert!(*vol > 0.0, "expected material removal > 0 mm^3");

    // #534 Ab-initio forcefield & reaction kinetics
    let r534 = host
        .invoke("qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics", &empty_args())
        .expect("#534 forcefield");
    let Value::Record(m534) = r534 else { panic!("expected record") };
    let Some(Value::F64(r0)) = m534.get("fitted_r0_nm") else { panic!("missing r0") };
    assert!((*r0 - 0.152).abs() < 1.0e-5, "harmonic bond r0 should recover exactly");
    let Some(Value::F64(net_q)) = m534.get("resp_net_charge") else { panic!("missing q") };
    assert!(net_q.abs() < 1.0e-12, "RESP net charge must be neutral");

    // #536 CMA-ES inverse material graph parameters
    let r536 = host
        .invoke("hypermedia.surface.inverse_cook_material_graph_params", &empty_args())
        .expect("#536 material graph");
    let Value::Record(m536) = r536 else { panic!("expected record") };
    assert_eq!(m536.get("loss_decreased"), Some(&Value::Bool(true)));

    // Fail-closed invalid cutter type check
    let bad_cutter = Value::Record(BTreeMap::from([("cutter_type".into(), Value::String("laser".into()))]));
    assert!(host.invoke("hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume", &bad_cutter).is_err());
}
