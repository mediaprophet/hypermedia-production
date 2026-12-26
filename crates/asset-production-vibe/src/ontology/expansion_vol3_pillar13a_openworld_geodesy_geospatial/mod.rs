//! Directory-backed split of `expansion_vol3_pillar13a_openworld_geodesy_geospatial` (28 morphisms).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;

use super::AgenticMorphismSpec;

#[allow(long_running_const_eval)]
pub(super) const BATCH: &[AgenticMorphismSpec] = &super::concat_morphisms::<{
    part_01::PART.len() + part_02::PART.len()
}>(&[
    part_01::PART,
    part_02::PART,
]);
