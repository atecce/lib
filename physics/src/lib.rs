//! Physics, pure and general: vectors in three dimensions, the calculus of
//! fields, electromagnetism for steady currents, and fields sampled for
//! drawing. SI units throughout, stated in each item's documentation.
//!
//! Its first use is Feynman, a Vision Pro app that draws the fields of a
//! model DC transmission line (a 12 V supply, a resistor for the line, a
//! load) from the voltages and currents its sensors measure: B around the
//! conductors, E between them, and the Poynting vector S = E × B / μ₀
//! carrying the power through the space beside the wires (Feynman,
//! Lectures on Physics II, ch. 27).

pub mod calculus;
pub mod em;
pub mod grid;
pub mod vec3;

pub use vec3::Vec3;
