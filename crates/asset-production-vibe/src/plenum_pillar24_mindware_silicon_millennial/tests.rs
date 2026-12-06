//! Unit tests for Wave 5F (Volume IV Pillar 24, `#621–#628`).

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
fn pillar24_vibe_snn_neurosymbolic_anvil_dna_quartz_and_millennial_invoke_and_verify() {
    let limits = ToolLimits::default();
    let cancel = AtomicBool::new(false);
    let mut host = make_host(&limits, &cancel);

    // #621 Deterministic .vibe pulse/aura automaton with NQuin48 parity
    let r621 = host
        .invoke("qualia.vibe.step_deterministic_pulse_comm_and_aura_state_automaton", &empty_args())
        .expect("#621");
    let Value::Record(m621) = r621 else { panic!("record") };
    assert_eq!(m621["next_aura_state"], Value::String("aura:sanctuary:verified_active".into()));
    assert_eq!(m621["nquin48_parity_verified"], Value::Bool(true));

    // #622 Neuromorphic Izhikevich SNN stepper
    let r622 = host
        .invoke("qualia.ai.step_neuromorphic_snn_lif_izhikevich_p64_topology", &empty_args())
        .expect("#622");
    let Value::Record(m622) = r622 else { panic!("record") };
    let Value::I64(spikes) = m622["spike_count"] else { panic!("spikes") };
    assert!(spikes > 0, "Izhikevich RS neuron must fire at 12 nA: {spikes}");

    // #623 Neuro-symbolic latent-to-Q42 grounding (rejects low-confidence residual)
    let r623_ok = host
        .invoke("qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding", &empty_args())
        .expect("#623 ok");
    let Value::Record(m623_ok) = r623_ok else { panic!("record") };
    assert_eq!(m623_ok["admitted"], Value::Bool(true));

    let mut low_conf = BTreeMap::new();
    low_conf.insert("latent_confidence".into(), Value::F64(0.60));
    let r623_rej = host
        .invoke(
            "qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding",
            &Value::Record(low_conf),
        )
        .expect("#623 rej");
    let Value::Record(m623_rej) = r623_rej else { panic!("record") };
    assert_eq!(m623_rej["admitted"], Value::Bool(false));

    // #624 Anvil FPGA RTL bitstream & WCET static timing
    let r624 = host
        .invoke("qualia.anvil.synthesize_and_verify_fpga_rtl_bitstream_and_wcet", &empty_args())
        .expect("#624");
    let Value::Record(m624) = r624 else { panic!("record") };
    assert_eq!(m624["timing_met"], Value::Bool(true));

    // #625 OpenQASM 3.0 & heterogeneous silicon routing
    let r625 = host
        .invoke("qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu", &empty_args())
        .expect("#625");
    let Value::Record(m625) = r625 else { panic!("record") };
    assert_eq!(m625["openqasm3_valid"], Value::Bool(true));
    assert_eq!(m625["qpu_gate_ops"], Value::I64(2));

    // #626 Synthetic DNA quaternary Fountain codec (50% GC, homopolymer <= 3, exact round-trip)
    let r626 = host
        .invoke("qualia.storage.encode_decode_synthetic_dna_quaternary_fountain_archive", &empty_args())
        .expect("#626");
    let Value::Record(m626) = r626 else { panic!("record") };
    assert_eq!(m626["bio_constraints_pass"], Value::Bool(true));
    assert_eq!(m626["lossless_roundtrip"], Value::Bool(true));
    let Value::F64(gc) = m626["gc_content_pct"] else { panic!("gc") };
    assert!((gc - 50.0).abs() < 1e-6, "Exact 50% GC balance: {gc}%");

    // #627 5D femtosecond quartz optical storage & Rosetta microetch plate
    let r627 = host
        .invoke("qualia.storage.layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch", &empty_args())
        .expect("#627");
    let Value::Record(m627) = r627 else { panic!("record") };
    assert_eq!(m627["thermal_stability_c"], Value::F64(1_000.0));

    // #628 Zero-dependency millennial bootstrap decoder chain (<32 KiB, 9 native formats)
    let r628 = host
        .invoke("qualia.storage.verify_zero_dependency_millennial_bootstrap_decoder_chain", &empty_args())
        .expect("#628");
    let Value::Record(m628) = r628 else { panic!("record") };
    assert_eq!(m628["covered_format_count"], Value::I64(9));
    assert_eq!(m628["self_contained_pass"], Value::Bool(true));

    // Fail-closed invalid OpenQASM header
    let mut bad_qasm = BTreeMap::new();
    bad_qasm.insert("openqasm3_source".into(), Value::String("INVALID_HEADER;".into()));
    assert!(host
        .invoke(
            "qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu",
            &Value::Record(bad_qasm),
        )
        .is_err());
}
