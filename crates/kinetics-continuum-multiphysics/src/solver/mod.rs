//! Numerical solvers: sparse matrices, Cholesky, LDLT, Lanczos, and nonlinear path following.

pub mod cholesky;
pub mod lanczos;
pub mod ldlt;
pub mod nonlinear;
pub mod sparse;

pub use cholesky::CholeskyFactor;
pub use lanczos::{Eigenpair, lanczos_eigensolver};
pub use ldlt::{Inertia, LdltFactor};
pub use nonlinear::{EquilibriumStep, newton_raphson_solve};
pub use sparse::CsrMatrix;
