//! Wave 4J (`WP-49`, `#576–#580`) unit tests:
//! invocation, physical & CPTP invariants, FITS 4.0 framing, TK/BC fail-closed gate, and determinism.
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
fn wave_4j_extreme_physics_kerr_lindblad_and_phonology_pass_and_fail_closed() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #576 Combustion reacting NS + soot + Chapman-Jouguet
    let r576 = host
        .invoke("qualia.physics.solve_combustion_reacting_navier_stokes_soot", &empty_args())
        .expect("#576 combustion");
    let Value::Record(m576) = r576 else { panic!("expected record") };
    let Some(Value::F64(tf)) = m576.get("flame_temp_k") else { panic!("missing flame_temp_k") };
    assert!(*tf >= 290.0 && *tf <= 4500.0);

    // #577 Viscoelastic Oldroyd-B + Herschel-Bulkley + Cahn-Hilliard mass conservation
    let r577 = host
        .invoke("qualia.physics.solve_non_newtonian_viscoelastic_foam_and_phase_field", &empty_args())
        .expect("#577 rheology");
    let Value::Record(m577) = r577 else { panic!("expected record") };
    let Some(Value::F64(drift)) = m577.get("cahn_hilliard_mass_drift") else { panic!("missing drift") };
    assert!(*drift < 1.0e-10, "Cahn-Hilliard must conserve mass, drift={drift}");

    // #578 Kerr GRRT + Bardeen-Press-Teukolsky ISCO + IAU FITS 4.0
    let r578 = host
        .invoke("qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics", &empty_args())
        .expect("#578 Kerr GRRT");
    let Value::Record(m578) = r578 else { panic!("expected record") };
    assert_eq!(m578.get("fits_block_aligned"), Some(&Value::Bool(true)));
    let Some(Value::F64(isco)) = m578.get("kerr_isco_rg") else { panic!("missing isco") };
    // High prograde spin a*=0.94 has ISCO near ~2.0 r_g (far below Schwarzschild 6 r_g)
    assert!(*isco > 1.0 && *isco < 3.0, "unexpected Kerr ISCO for a*=0.94: {isco}");

    // Determinism check on #578
    let r578_b = host
        .invoke("qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics", &empty_args())
        .expect("#578 repeat");
    let Value::Record(m578_b) = r578_b else { panic!("expected record") };
    assert_eq!(m578.get("sha256"), m578_b.get("sha256"));

    // #579 Open-quantum GKSL Lindblad CPTP + MPS
    let r579 = host
        .invoke("qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps", &empty_args())
        .expect("#579 Lindblad");
    let Value::Record(m579) = r579 else { panic!("expected record") };
    assert_eq!(m579.get("cptp_valid"), Some(&Value::Bool(true)));

    // Fail-closed unphysical T2 > 2*T1 check
    let bad_t2 = Value::Record(BTreeMap::from([
        ("t1_us".into(), Value::F64(10.0)),
        ("t2_us".into(), Value::F64(30.0)),
    ]));
    assert!(host.invoke("qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps", &bad_t2).is_err());

    // #580 IPA + Fujisaki prosody + TK/BC First Nations consent gate
    let r580 = host
        .invoke("qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon", &empty_args())
        .expect("#580 IPA/TK-BC");
    let Value::Record(m580) = r580 else { panic!("expected record") };
    assert_eq!(m580.get("tk_bc_consent_verified"), Some(&Value::Bool(true)));
    assert_eq!(m580.get("phoneme_count"), Some(&Value::I64(4)));

    // Fail-closed TK/BC refusal when consent is false for aus-FirstNations
    let no_tk = Value::Record(BTreeMap::from([
        ("corpus_scope".into(), Value::String("aus-FirstNations".into())),
        ("tk_bc_community_consent".into(), Value::Bool(false)),
    ]));
    assert!(host.invoke("qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon", &no_tk).is_err());
}
