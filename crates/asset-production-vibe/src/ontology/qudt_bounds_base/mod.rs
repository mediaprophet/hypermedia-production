//! Base QUDT v3.5.3 parameter bounds dispatch (delegating to vol2/vol3/vol4 and Wave 15).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod consts_01;
mod consts_02;
mod consts_03;
mod consts_04;
mod match_01;
mod match_02;

use super::{canonical_morphism_id, qudt_bounds_vol2_vol3, qudt_bounds_wave15, MORPHISMS};
use std::collections::HashMap;
use std::sync::OnceLock;
use vibescript_abi::ParamQudtBoundsSpec;

fn bounds_index() -> &'static HashMap<&'static str, &'static [ParamQudtBoundsSpec]> {
    static INDEX: OnceLock<HashMap<&'static str, &'static [ParamQudtBoundsSpec]>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = HashMap::with_capacity(MORPHISMS.len());
        for m in MORPHISMS {
            let bounds = if let Some(b) = match_01::lookup(m.id) {
                b
            } else if let Some(b) = match_02::lookup(m.id) {
                b
            } else {
                let v234 = qudt_bounds_vol2_vol3::lookup_vol2_vol3_vol4_bounds(m.id);
                if !v234.is_empty() {
                    v234
                } else {
                    qudt_bounds_wave15::lookup(m.id)
                }
            };
            if !bounds.is_empty() {
                map.insert(m.id, bounds);
            }
        }
        map
    })
}

/// Physical units and bounds for named morphism arguments, including fields of
/// a legacy ABI argument record. Resolved in O(1) via a lazily built index.
pub fn morphism_param_qudt_bounds(id: &str) -> &'static [ParamQudtBoundsSpec] {
    let Some(canonical) = canonical_morphism_id(id) else {
        return &[];
    };
    bounds_index().get(canonical).copied().unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qudt_bounds_index_matches_sequential_fallback_for_all_morphisms() {
        for m in MORPHISMS {
            let expected = if let Some(b) = match_01::lookup(m.id) {
                b
            } else if let Some(b) = match_02::lookup(m.id) {
                b
            } else {
                let v234 = qudt_bounds_vol2_vol3::lookup_vol2_vol3_vol4_bounds(m.id);
                if !v234.is_empty() {
                    v234
                } else {
                    qudt_bounds_wave15::lookup(m.id)
                }
            };
            assert_eq!(morphism_param_qudt_bounds(m.id).len(), expected.len());
        }
        assert!(morphism_param_qudt_bounds("qualia.nonexistent.morphism").is_empty());
    }
}
