//! Mathematics, pure and general: dense matrices as rows (`Vec<Vec<f64>>`)
//! and their inverse (`matrix`); their unitary triangularization and least
//! squares (`qr`, Householder 1958); vectors in three dimensions (`vector`);
//! the calculus of fields, derivatives and integrals, numerically
//! (`calculus`); integral curves of a vector field, and RK4 beside the
//! symplectic Störmer–Verlet step for Hamiltonian systems (`ode`); the
//! calculus of variations, a functional over a path, its Euler–Lagrange
//! residual and a stationary path between fixed ends (`variation`); and a field
//! sampled on a regular lattice (`lattice`); the gamma function and its
//! kin (`special`); and a seeded stream of numbers for simulations that
//! must repeat (`random`). Nothing here knows what its numbers measure:
//! units, if any, are the caller's.

pub mod calculus;
pub mod lattice;
pub mod matrix;
pub mod ode;
pub mod qr;
pub mod random;
pub mod special;
pub mod variation;
pub mod vector;
