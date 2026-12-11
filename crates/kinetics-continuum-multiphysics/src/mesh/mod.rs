//! Computational mesh algorithms: 2D CDT, 3D tetrahedral/hexahedral meshing, and quality metrics.

pub mod cdt;
pub mod hex;
pub mod quality;
pub mod tet;

pub use cdt::{Point2D, Triangle, orient2d, triangulate_2d};
pub use hex::{HexMesh, Hexahedron, generate_box_hex_mesh};
pub use quality::{hex_scaled_jacobian, laplacian_smooth_step};
pub use tet::{Point3D, Tetrahedron, hex_to_tets, tet_volume};
