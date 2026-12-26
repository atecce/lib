//! Statistics, pure and general, order-free: least squares (`regression`),
//! correlation and variance inflation (`correlation`), the spurious
//! correlation of ratios (`ratios`, Pearson 1897), and the linear
//! discriminant (`discriminant`, Fisher 1936). It names no domain it may be
//! used in: particulars depend on it, never it on them.

pub mod correlation;
pub mod discriminant;
pub mod ratios;
pub mod regression;
