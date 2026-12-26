//! Directory-backed parity-sealed NQuin48 ontology triples (3,900 triples: 1,300 × 3).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;
mod part_03;
mod part_04;
mod part_05;
mod part_06;
mod part_07;
mod part_08;
mod part_09;
mod part_10;
mod part_wave15;

use vibescript_abi::NQuin48;

const fn concat_nquins<const N: usize>(parts: &[&[NQuin48]]) -> [NQuin48; N] {
    let seed = parts[0][0];
    let mut out = [seed; N];
    let mut off = 0;
    let mut p = 0;
    while p < parts.len() {
        let mut i = 0;
        while i < parts[p].len() {
            out[off] = parts[p][i];
            off += 1;
            i += 1;
        }
        p += 1;
    }
    assert!(off == N);
    out
}

#[allow(long_running_const_eval)]
const ALL_NQUINS: [NQuin48; part_01::PART.len() + part_02::PART.len() + part_03::PART.len() + part_04::PART.len() + part_05::PART.len() + part_06::PART.len() + part_07::PART.len() + part_08::PART.len() + part_09::PART.len() + part_10::PART.len() + part_wave15::PART.len()] = concat_nquins(&[
    part_01::PART,
    part_02::PART,
    part_03::PART,
    part_04::PART,
    part_05::PART,
    part_06::PART,
    part_07::PART,
    part_08::PART,
    part_09::PART,
    part_10::PART,
    part_wave15::PART,
]);

/// Compile-time parity-sealed `NQuin48` ontology triples (3 per morphism: precondition, postcondition, invariant).
pub static ONTOLOGY_NQUINS: &[NQuin48] = &ALL_NQUINS;
