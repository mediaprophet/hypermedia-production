//! WP-SOTA-19 Phase 2 — 32-Material Hero Library Loader, Fail-Closed Validator,
//! Procedural Material DAG / Tiled KTX2 / EXR16 / `MM64` / `.10d` / `QBDL` v1 `.hmc`
//! Compiler & Phase 3 Reference Vertical Slice Packager.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

pub mod catalog;
pub mod compiler;
pub mod vertical_slice_compile;
pub mod vertical_slice_mesh;
pub mod yaml_lite;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod vertical_slice_tests;

pub use catalog::{
    load_ecopunk_hero_catalog, scan_prohibited_vocabulary, validate_catalog,
    validate_hero_material, validate_vertical_slice, CommonsMaturityMetadata, DagQacProfile,
    HeroMaterialCatalog, HeroMaterialEntry, Mat5LayerParams, OdrlPaydownMetadata,
    Phase3VerticalSliceDescriptor, QacAcousticProfile, SvtTierBudget, ThermalAssemblySpec,
    VerticalSliceCohort, DEFAULT_ECOPUNK_FAMILIES, MIN_HERO_MATERIALS,
};
pub use compiler::{
    compile_hero_material_batch, compile_hero_material_to_hmc, CompiledHeroBatch,
    CompiledHeroMaterialHmc, CompiledVerticalSliceHmc, FrozenCohortDescriptor, HeroCompileOptions,
};
pub use vertical_slice_compile::compile_phase3_vertical_slice_hmc;
