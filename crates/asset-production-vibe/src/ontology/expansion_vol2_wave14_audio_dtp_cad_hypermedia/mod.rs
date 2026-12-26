//! Directory-backed split of `expansion_vol2_wave14_audio_dtp_cad_hypermedia` (74 morphisms).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;
mod part_03;
mod part_04;
mod part_05;
mod part_06;

use super::AgenticMorphismSpec;

#[allow(long_running_const_eval)]
pub(super) const BATCH: &[AgenticMorphismSpec] = &super::concat_morphisms::<{
    part_01::PART.len() + part_02::PART.len() + part_03::PART.len() + part_04::PART.len() + part_05::PART.len() + part_06::PART.len()
}>(&[
    part_01::PART,
    part_02::PART,
    part_03::PART,
    part_04::PART,
    part_05::PART,
    part_06::PART,
]);
