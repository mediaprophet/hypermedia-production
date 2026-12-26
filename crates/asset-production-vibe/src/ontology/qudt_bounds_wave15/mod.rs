//! Wave 15 static QUDT v3.5.3 parameter bounds (`#1,187–#1,300`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_a;
mod part_b;

use vibescript_abi::ParamQudtBoundsSpec;

pub(super) fn lookup(id: &str) -> &'static [ParamQudtBoundsSpec] {
    let a = part_a::lookup(id);
    if !a.is_empty() {
        return a;
    }
    part_b::lookup(id)
}
