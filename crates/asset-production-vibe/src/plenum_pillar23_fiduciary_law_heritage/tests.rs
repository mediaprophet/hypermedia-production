//! Unit tests for Wave 5E (Volume IV Pillar 23, `#613–#620`).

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
fn pillar23_statutes_fiduciary_recoupment_sbom_heritage_and_treaty_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #613 Executable statute graph inside 42 MiB Sentinel
    let r613 = host
        .invoke("qualia.governance.compile_rdfs_shacl_shex_and_n3logic_statute_graph", &empty_args())
        .expect("#613");
    let Value::Record(m613) = r613 else { panic!("record") };
    assert_eq!(m613["within_sentinel"], Value::Bool(true));

    // #614 Fiduciary adversary block-list returns indistinguishable null
    let mut adv = BTreeMap::new();
    adv.insert("is_on_adversary_blocklist".into(), Value::Bool(true));
    let r614 = host
        .invoke(
            "qualia.governance.enforce_contextual_discoverability_adversary_block_and_guardianship",
            &Value::Record(adv),
        )
        .expect("#614");
    let Value::Record(m614) = r614 else { panic!("record") };
    assert_eq!(m614["admitted"], Value::Bool(false));
    assert_eq!(m614["response_code"], Value::String("INDISTINGUISHABLE_NULL".into()));

    // #615 PQ enumerated identifier & title VC
    let r615 = host
        .invoke("qualia.rights.issue_and_verify_pq_enumerated_identifier_and_title_proofs", &empty_args())
        .expect("#615");
    let Value::Record(m615) = r615 else { panic!("record") };
    assert_eq!(m615["signature_verified"], Value::Bool(true));
    assert_eq!(m615["persona_isolation_preserved"], Value::Bool(true));

    // #616 Commercial recoupment-to-commons state machine transitions at exact discharge
    let r616 = host
        .invoke("qualia.rights.step_commercial_recoupment_to_permissive_commons_state_machine", &empty_args())
        .expect("#616");
    let Value::Record(m616) = r616 else { panic!("record") };
    assert_eq!(m616["discharged_to_commons"], Value::Bool(true));
    assert_eq!(m616["license_state"], Value::String("PERMISSIVE_COMMONS_DISCHARGED".into()));

    // #617 Transitive SBOM + HBOM custody tree
    let r617 = host
        .invoke("qualia.provenance.compile_transitive_sbom_hbom_and_supply_custody_tree", &empty_args())
        .expect("#617");
    let Value::Record(m617) = r617 else { panic!("record") };
    assert_eq!(m617["total_custody_nodes"], Value::I64(76));

    // #618 Non-Anglocentric polycentric cross-mother-tongue concept graph
    let r618 = host
        .invoke("qualia.linguistics.align_non_anglocentric_cross_mother_tongue_concept_graph", &empty_args())
        .expect("#618");
    let Value::Record(m618) = r618 else { panic!("record") };
    assert_eq!(m618["english_pivot_used"], Value::Bool(false));
    assert_eq!(m618["lexical_lacuna_preserved"], Value::Bool(true));

    // #619 Oral history TK/BC archive blocks playback under sorrow protocol
    let mut sorrow = BTreeMap::new();
    sorrow.insert("sorrow_protocol_active".into(), Value::Bool(true));
    let r619 = host
        .invoke("qualia.linguistics.curate_oral_history_prosodic_archive_with_tk_bc_boundaries", &Value::Record(sorrow))
        .expect("#619");
    let Value::Record(m619) = r619 else { panic!("record") };
    assert_eq!(m619["playback_permitted"], Value::Bool(false));

    // #620 Treaty commons quota & graduated escrow
    let mut exceed = BTreeMap::new();
    exceed.insert("observed_draw_units".into(), Value::F64(1_050.0));
    let r620 = host
        .invoke("qualia.governance.simulate_treaty_commons_resource_quota_and_dispute_escrow", &Value::Record(exceed))
        .expect("#620");
    let Value::Record(m620) = r620 else { panic!("record") };
    assert_eq!(m620["compliant"], Value::Bool(false));
    assert_eq!(m620["escrow_withheld_units"], Value::F64(500.0));
}
