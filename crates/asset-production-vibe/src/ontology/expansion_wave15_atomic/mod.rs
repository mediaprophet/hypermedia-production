//! Wave 15 (`#1,187–#1,300`, 114 atomic composable morphisms, `func_id 1200..=1313`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;
mod part_03;
mod part_04;
mod part_05;
mod part_06;
mod part_07;
mod part_08;

use super::AgenticMorphismSpec;

#[allow(long_running_const_eval)]
pub(super) const BATCH: &[AgenticMorphismSpec] = &super::concat_morphisms::<{
    part_01::PART.len() + part_02::PART.len() + part_03::PART.len() + part_04::PART.len() + part_05::PART.len() + part_06::PART.len() + part_07::PART.len() + part_08::PART.len()
}>(&[
    part_01::PART,
    part_02::PART,
    part_03::PART,
    part_04::PART,
    part_05::PART,
    part_06::PART,
    part_07::PART,
    part_08::PART,
]);
