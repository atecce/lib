//! Physics, pure and general: electromagnetism in SI units for steady
//! currents and charges (`em`): the magnetic field of currents by
//! Biot–Savart, the electric field of charged segments, and the Poynting
//! vector S = E × B / μ₀, the flow of energy through the space beside the
//! conductors (Feynman, Lectures on Physics II, ch. 27). Units are stated
//! in each item's documentation.
//!
//! The mathematics it is built on is `math`'s, re-exported here at its
//! old paths: vectors (`Vec3`), the calculus of fields (`calculus`), and
//! fields sampled on a lattice and traced along their streamlines
//! (`grid`).
//!
//! Maxwell's own equations (`maxwell_1865`), in his notation and units, as
//! printed in 1865, with Heaviside's later condensation beside them
//! (`heaviside`); their printed lines are in data/, each source in
//! data/documents.tsv.
//!
//! Lagrangian and Hamiltonian mechanics (`mechanics`): the principle of
//! stationary action and Hamilton's canonical equations, keyed to his two
//! Essays on a General Method in Dynamics (1834, 1835), transcribed in
//! data/; the motion by `math::variation` and `math::ode`.
//!
//! A building's branch circuits (`wiring`): a run's resistance and voltage
//! drop, a circuit's load against its breaker and ampacity, the field
//! beside a cable; for modelling and seeing wiring, not working on it.

pub mod em;
pub mod heaviside;
pub mod maxwell_1865;
pub mod mechanics;
pub mod wiring;

pub use math::calculus;
pub use math::vector::Vec3;

/// Vectors in three dimensions (`math::vector`).
pub mod vec3 {
    pub use math::vector::Vec3;
}

/// A field sampled on a regular grid (`math::lattice`) and its streamlines
/// (`math::ode`).
pub mod grid {
    pub use math::lattice::Grid;
    pub use math::ode::streamline;
}
