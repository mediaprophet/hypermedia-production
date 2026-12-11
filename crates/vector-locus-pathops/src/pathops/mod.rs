//! Path operations: booleans, pathfinder, shape builder, offset, and editing.

pub mod boolean;
pub mod edit;
pub mod fit;
pub mod offset;
pub mod pathfinder;
pub mod planar;

pub use boolean::{BoolOp, DEFAULT_PRECISION, area, boolean, normalize, unite_all};
pub use edit::{
    AverageAxis, SimplifyOptions, add_anchor_points, average, join, remove_redundant_points,
    simplify, simplify_with, smooth, split_into_grid,
};
pub use fit::{end_tangent, fit_cubics, fit_single, start_tangent};
pub use offset::{Cap, Join, offset_path, outline_stroke, stroke_region};
pub use pathfinder::{PathfinderOp, Region, Shape, pathfinder, regions};
pub use planar::{cut_out, interior_point, shape_builder};
