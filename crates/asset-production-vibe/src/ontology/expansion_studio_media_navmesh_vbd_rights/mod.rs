//! Directory-backed split of `expansion_studio_media_navmesh_vbd_rights` (49 morphisms).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;
mod part_03;

use super::AgenticMorphismSpec;

#[allow(long_running_const_eval)]
pub(super) const BATCH: &[AgenticMorphismSpec] = &super::concat_morphisms::<{
    part_01::PART.len() + part_02::PART.len() + part_03::PART.len()
}>(&[
    part_01::PART,
    part_02::PART,
    part_03::PART,
]);
