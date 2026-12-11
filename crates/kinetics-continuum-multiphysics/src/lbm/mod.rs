//! Lattice Boltzmann fluid dynamics: D3Q19 two-relaxation-time (TRT) incompressible solver.

pub mod d3q19;

pub use d3q19::{C_DIRS, LbmGrid3D, OPPOSITE, WEIGHTS, equilibrium_d3q19};
