//! 3D vector geometry: bevel/extrude and surface of revolution.

pub mod bevel;
pub mod revolve;
pub mod visibility;

pub use bevel::{BevelStyle, Extrude, extrude};
pub use revolve::{Edge, Face, Revolve, V3, revolve};
pub use visibility::{VisibleFace, visible_faces};
