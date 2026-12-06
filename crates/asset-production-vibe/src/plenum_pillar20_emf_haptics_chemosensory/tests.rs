//! Unit tests for Wave 5B (Volume IV Pillar 20, `#589–#596`).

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
fn pillar20_emf_holography_bsdf_haptics_and_chemosensory_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #589 8-component EM tensor & antenna link budget
    let r589 = host
        .invoke("hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern", &empty_args())
        .expect("#589");
    let Value::Record(m589) = r589 else { panic!("record") };
    assert_eq!(m589["stokes_physical"], Value::Bool(true));

    // #590 4D/5D plenoptic lightfield & Gerchberg-Saxton SLM CGH
    let r590 = host
        .invoke("hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram", &empty_args())
        .expect("#590");
    let Value::Record(m590) = r590 else { panic!("record") };
    assert_eq!(m590["rmse_improved"], Value::Bool(true));

    // #591 Measured BSDF/BSSRDF & 1 nm SPD
    let r591 = host
        .invoke("hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd", &empty_args())
        .expect("#591");
    let Value::Record(m591) = r591 else { panic!("record") };
    assert_eq!(m591["energy_conserved"], Value::Bool(true));
    assert_eq!(m591["spd_bin_count"], Value::I64(401));
    let Value::F64(rec_err) = m591["reciprocity_error"] else { panic!("rec_err") };
    assert!(rec_err < 1e-12, "Helmholtz reciprocity error {rec_err}");

    // #592 40 kHz Ultrasonic phased array mid-air haptics
    let r592 = host
        .invoke("hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac", &empty_args())
        .expect("#592");
    let Value::Record(m592) = r592 else { panic!("record") };
    let Value::F64(spl) = m592["focal_spl_db"] else { panic!("spl") };
    assert!(spl > 130.0, "Focused 16x16 array SPL {spl} dB");

    // #593 Vibrotactile tribology & seismic infrasound
    let r593 = host
        .invoke("hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac", &empty_args())
        .expect("#593");
    let Value::Record(m593) = r593 else { panic!("record") };
    let Value::F64(f_ss) = m593["stick_slip_freq_hz"] else { panic!("f_ss") };
    assert!(f_ss > 50.0 && f_ss < 500.0, "Stick-slip freq {f_ss} Hz");

    // #594 GC-MS Kovats retention index & fragmentation matching
    let r594 = host
        .invoke("qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra", &empty_args())
        .expect("#594");
    let Value::Record(m594) = r594 else { panic!("record") };
    assert_eq!(m594["matched_compound"], Value::String("D-Limonene".into()));

    // #595 Turbulent VOC odor plume & hazard dispersion
    let r595 = host
        .invoke("qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion", &empty_args())
        .expect("#595");
    let Value::Record(m595) = r595 else { panic!("record") };
    let Value::F64(whiff) = m595["whiff_peak_mg_m3"] else { panic!("whiff") };
    let Value::F64(mean) = m595["mean_concentration_mg_m3"] else { panic!("mean") };
    assert!(whiff > mean && mean > 0.0, "Intermittent whiff {whiff} must exceed mean {mean}");

    // #596 Olfactory & gustatory GPCR receptor affinity matrix
    let r596 = host
        .invoke("qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix", &empty_args())
        .expect("#596");
    let Value::Record(m596) = r596 else { panic!("record") };
    assert_eq!(m596["dominant_receptor"], Value::String("OR2J3_green_citrus".into()));

    // Fail-closed unknown argument & invalid alkane bracket
    let mut bad_bracket = BTreeMap::new();
    bad_bracket.insert("t_alkane_n_min".into(), Value::F64(15.0));
    bad_bracket.insert("t_alkane_n1_min".into(), Value::F64(10.0));
    assert!(host
        .invoke("qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra", &Value::Record(bad_bracket))
        .is_err());
}
