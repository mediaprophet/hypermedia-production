//! Unit tests for Wave 5D (Volume IV Pillar 22, `#605–#612`).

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
fn pillar22_epigenomics_hd_emg_msk_watershed_biometrics_and_spaceflight_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #605 Epigenomics & ATAC-seq (Sphere::Selfhood consent-gated)
    let r605 = host
        .invoke("qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age", &empty_args())
        .expect("#605");
    let Value::Record(m605) = r605 else { panic!("record") };
    let Value::F64(beta) = m605["cpg_beta_5mc"] else { panic!("beta") };
    assert!(beta > 0.5 && beta < 0.8, "CpG beta {beta}");

    let mut no_consent = BTreeMap::new();
    no_consent.insert("sanctuary_selfhood_consent".into(), Value::Bool(false));
    assert!(host
        .invoke("qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age", &Value::Record(no_consent))
        .is_err());

    // #606 HD-sEMG motor units
    let r606 = host
        .invoke("qualia.medical.decompose_multilead_hd_emg_eeg_ecg_motor_units", &empty_args())
        .expect("#606");
    let Value::Record(m606) = r606 else { panic!("record") };
    let Value::F64(pnr) = m606["pnr_db"] else { panic!("pnr") };
    assert!(pnr > 20.0, "HD-sEMG PNR {pnr} dB");

    // #607 Personalized MSK calibration
    let r607 = host
        .invoke("qualia.anatomy.calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics", &empty_args())
        .expect("#607");
    let Value::Record(m607) = r607 else { panic!("record") };
    let Value::F64(fmax) = m607["calibrated_peak_force_n"] else { panic!("fmax") };
    assert!(fmax > 2_000.0, "Peak knee extensor force {fmax} N");

    // #608 Watershed ecohydrology, L-system phenology & eDNA
    let r608 = host
        .invoke("qualia.biosphere.couple_watershed_ecohydrology_l_system_phenology_and_edna", &empty_args())
        .expect("#608");
    let Value::Record(m608) = r608 else { panic!("record") };
    let Value::F64(shannon) = m608["edna_shannon_h"] else { panic!("shannon") };
    assert!(shannon > 2.5, "eDNA Shannon H' {shannon}");

    // #609 Revocable ZK biometric fuzzy-extractor anchor (epoch rotation changes commitment)
    let r609a = host
        .invoke("qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor", &empty_args())
        .expect("#609a");
    let mut epoch2 = BTreeMap::new();
    epoch2.insert("revocation_epoch".into(), Value::I64(2));
    let r609b = host
        .invoke("qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor", &Value::Record(epoch2))
        .expect("#609b");
    let (Value::Record(m609a), Value::Record(m609b)) = (r609a, r609b) else { panic!("records") };
    assert_eq!(m609a["raw_template_zeroized"], Value::Bool(true));
    assert_ne!(m609a["zk_match_commitment"], m609b["zk_match_commitment"]);

    // #610 Anti-surveillance SHACL gate (blocks 1-to-N crowd scan fail-closed)
    let r610 = host
        .invoke("qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants", &empty_args())
        .expect("#610");
    let Value::Record(m610) = r610 else { panic!("record") };
    assert_eq!(m610["compliant"], Value::Bool(true));

    let mut surv = BTreeMap::new();
    surv.insert("crowd_1_to_n_scan".into(), Value::Bool(true));
    surv.insert("fail_closed_on_violation".into(), Value::Bool(true));
    assert!(host
        .invoke("qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants", &Value::Record(surv))
        .is_err());

    // #611 Indigenous Biocultural (BC) genomic custody
    let r611 = host
        .invoke("qualia.genomics.curate_indigenous_biocultural_genomic_data_custody", &empty_args())
        .expect("#611");
    let Value::Record(m611) = r611 else { panic!("record") };
    assert_eq!(m611["custodian_consent_verified"], Value::Bool(true));

    // #612 Spaceflight microgravity physiology
    let r612 = host
        .invoke("qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology", &empty_args())
        .expect("#612");
    let Value::Record(m612) = r612 else { panic!("record") };
    let Value::F64(bmd) = m612["trabecular_bmd_delta_pct"] else { panic!("bmd") };
    assert!(bmd < 0.0, "Microgravity BMD loss {bmd}%");
}
