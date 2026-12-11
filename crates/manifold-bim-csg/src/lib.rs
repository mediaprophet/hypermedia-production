//! `manifold-bim-csg`
//!
//! UI-agnostic parametric BIM and solid geometry engine:
//! - Work-metered, non-recursive 3D BSP CSG booleans (`csg`)
//! - ISO 10303-21 STEP physical file parser (`step`)
//! - IFC4 / ISO 16739 architectural entity exporter (`ifc`)
//! - Parametric multi-layer walls, stairs, and MEP runs (`parametric`)

#![forbid(unsafe_code)]

pub mod brushes;
pub mod csg;
pub mod ifc;
pub mod parametric;
pub mod step;

pub use brushes::{
    ArchBrush, ArchBrushKind, DoorwaySpec, HalfSpacePlane, UsdaMeshPart, WallSide, arch_brushes,
    box_brush, brushes_to_map_text, brushes_to_usda_text, corridor_brushes, parse_map_text,
    prism_from_xz_ring, room_shell_brushes, stairwell_brushes, wedge_ramp_brush,
};
pub use csg::{
    Bsp, MAX_TRIANGLES, Meter, P3, Poly, area, bounds, cross, dot, intersect, subtract, union,
    volume,
};
pub use ifc::{IfcWriter, export_minimal_building, ifc_guid, step_string};
pub use parametric::{
    MepCategory, MepGeom, P2, StairLayout, StairPad, StairRun, WallAxis, WallLayer, dist_2d,
    generate_straight_stair, mitre_corner,
};
pub use step::{
    Entity as StepEntity, File as StepFile, V as StepVal, decode as step_decode,
    parse as parse_step,
};
