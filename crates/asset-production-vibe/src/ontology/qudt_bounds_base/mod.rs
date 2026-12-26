//! Base QUDT v3.5.3 parameter bounds dispatch (delegating to vol2/vol3/vol4 and Wave 15).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod consts_01;
mod consts_02;
mod consts_03;
mod consts_04;
mod match_01;
mod match_02;

use super::{canonical_morphism_id, qudt_bounds_vol2_vol3, qudt_bounds_wave15};
use vibescript_abi::ParamQudtBoundsSpec;

/// Physical units and bounds for named morphism arguments, including fields of
/// a legacy ABI argument record.
pub fn morphism_param_qudt_bounds(id: &str) -> &'static [ParamQudtBoundsSpec] {
    let Some(canonical) = canonical_morphism_id(id) else {
        return &[];
    };
    if let Some(b) = match_01::lookup(canonical) { return b; }
    if let Some(b) = match_02::lookup(canonical) { return b; }
    let v234 = qudt_bounds_vol2_vol3::lookup_vol2_vol3_vol4_bounds(canonical);
    if !v234.is_empty() {
        return v234;
    }
    qudt_bounds_wave15::lookup(canonical)
}
