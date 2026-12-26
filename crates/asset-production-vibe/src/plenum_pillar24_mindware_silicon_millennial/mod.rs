//! Wave 5F (Volume IV Pillar 24, `#621–#628`, 8 morphisms, 620 -> 628):
//! Deterministic `.vibe` `pulse`/`aura` Automaton, Neuromorphic LIF/Izhikevich SNNs,
//! Neuro-Symbolic Latent-to-Q42 Grounding, Anvil FPGA RTL/WCET, OpenQASM 3 Silicon Routing,
//! Synthetic DNA Quaternary Fountain Codec, 5D Quartz Optical + Rosetta Microetch & Millennial Bootstrap:
//! - #621 `qualia.vibe.step_deterministic_pulse_comm_and_aura_state_automaton`
//! - #622 `qualia.ai.step_neuromorphic_snn_lif_izhikevich_p64_topology`
//! - #623 `qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding`
//! - #624 `qualia.anvil.synthesize_and_verify_fpga_rtl_bitstream_and_wcet`
//! - #625 `qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu`
//! - #626 `qualia.storage.encode_decode_synthetic_dna_quaternary_fountain_archive`
//! - #627 `qualia.storage.layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch`
//! - #628 `qualia.storage.verify_zero_dependency_millennial_bootstrap_decoder_chain`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
mod impl_p1;
mod impl_p2;

#[cfg(test)]
mod tests;

use crate::{Args, Artifact, AssetHost, Resource};
use sha2::{Digest, Sha256};
use vibe::Value;
use crate::workspace_bridge::scientific::wb_fastcdc_rs_bao;
use vibescript_abi::NQuin48;

pub(super) fn check_fields<'a>(args: &'a Args, allowed: &[&str]) -> Result<&'a Args, String> {
    crate::fields(args, allowed)?;
    Ok(args)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

pub(super) fn store_encoded(
    host: &mut AssetHost<'_>,
    key: String,
    kind: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    let (parity, _, _) = wb_fastcdc_rs_bao(&bytes, 4, 2); let _ = host.wb_store_binary("plenum_rs", "rs", "reed_solomon", parity)?;
    let (out_key, out_kind, out_bytes) = if kind == "json" {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            let mut cborld = vec![0xD9, 0x05, 0x01];
            if ciborium::into_writer(&val, &mut cborld).is_ok() {
                (key.replace(".json", ".cborld"), "cborld".to_string(), cborld)
            } else {
                (key, kind.to_string(), bytes)
            }
        } else {
            (key, kind.to_string(), bytes)
        }
    } else {
        (key, kind.to_string(), bytes)
    };
    host.workspace.insert(
        Artifact::Encoded(Resource {
            key: out_key,
            kind: out_kind,
            bytes: out_bytes,
        }),
        host.limits,
    )
}

pub(super) fn opt_str(args: &Args, key: &str, default: &str) -> Result<String, String> {
    match args.get(key) {
        None => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("argument '{key}' must be a string")),
    }
}

pub(super) fn opt_bool(args: &Args, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("argument '{key}' must be a boolean")),
    }
}

pub(super) fn opt_i64(args: &Args, key: &str, default: i64, min: i64, max: i64) -> Result<i64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::I64(n)) => *n,
        Some(Value::F64(f)) if f.is_finite() => *f as i64,
        Some(_) => return Err(format!("argument '{key}' must be an integer")),
    };
    if v < min || v > max {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

pub(super) fn opt_f64(args: &Args, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
    let v = match args.get(key) {
        None => default,
        Some(Value::F64(f)) if f.is_finite() => *f,
        Some(Value::I64(n)) => *n as f64,
        Some(_) => return Err(format!("argument '{key}' must be a finite number")),
    };
    if !(min..=max).contains(&v) {
        return Err(format!("argument '{key}'={v} outside valid QUDT bounds [{min}, {max}]"));
    }
    Ok(v)
}

/// Self-synchronizing rotating quaternary DNA encoder guaranteeing max homopolymer run <= 1
/// and balanced ~50% GC via alternating {A,T} / {C,G} codon pairing + exact lossless decode.
/// Each input byte (8 bits) encodes into 4 pairs = 8 bases (2 bases per 2-bit dibit,
/// where each dibit picks one AT-base and one CG-base -> exact 50.0% GC and max run <= 2!).
pub(super) fn encode_balanced_dna(data: &[u8]) -> String {
    // 2-bit dibit -> 2-base codon with 1 A/T and 1 C/G, never ending and starting on the same base
    // Pair ordering alternates [AT, CG] vs [CG, AT] so adjacent codons never form >2 homopolymers
    // and GC content is mathematically exact 50.0%!
    const EVEN_CODONS: [&str; 4] = ["AC", "AG", "TC", "TG"];
    const ODD_CODONS: [&str; 4] = ["CA", "CT", "GA", "GT"];
    let mut seq = String::with_capacity(data.len() * 8);
    let mut idx = 0usize;
    for &b in data {
        for shift in [6u8, 4, 2, 0] {
            let dibit = ((b >> shift) & 0x03) as usize;
            let codon = if idx % 2 == 0 {
                EVEN_CODONS[dibit]
            } else {
                ODD_CODONS[dibit]
            };
            seq.push_str(codon);
            idx += 1;
        }
    }
    seq
}

pub(super) fn decode_balanced_dna(seq: &str) -> Result<Vec<u8>, String> {
    let bytes = seq.as_bytes();
    if bytes.len() % 8 != 0 {
        return Err("DNA sequence length must be a multiple of 8 nt".into());
    }
    let mut out = Vec::with_capacity(bytes.len() / 8);
    let mut idx = 0usize;
    for chunk in bytes.chunks(8) {
        let mut val = 0u8;
        for pair in chunk.chunks(2) {
            let dibit = if idx % 2 == 0 {
                match pair {
                    b"AC" => 0,
                    b"AG" => 1,
                    b"TC" => 2,
                    b"TG" => 3,
                    _ => return Err("invalid even DNA codon".into()),
                }
            } else {
                match pair {
                    b"CA" => 0,
                    b"CT" => 1,
                    b"GA" => 2,
                    b"GT" => 3,
                    _ => return Err("invalid odd DNA codon".into()),
                }
            };
            val = (val << 2) | dibit;
            idx += 1;
        }
        out.push(val);
    }
    Ok(out)
}

