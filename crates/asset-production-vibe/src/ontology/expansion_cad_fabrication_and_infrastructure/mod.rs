//! Directory-backed split of `expansion_cad_fabrication_and_infrastructure` (22 morphisms).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;

pub(in crate::ontology) use part_01::START;
use super::AgenticMorphismSpec;

#[allow(long_running_const_eval)]
pub(super) const BATCH: &[AgenticMorphismSpec] = &super::concat_morphisms::<{
    part_01::PART.len() + part_02::PART.len()
}>(&[
    part_01::PART,
    part_02::PART,
]);
