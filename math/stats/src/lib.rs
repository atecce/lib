//! Statistics, pure and general, order-free: least squares (`regression`),
//! correlation and variance inflation (`correlation`), the spurious
//! correlation of ratios (`ratios`, Pearson 1897), the linear discriminant
//! (`discriminant`, Fisher 1936), and the correlation coefficient in small
//! samples (`fisher`, Fisher 1915 and 1921). It names no domain it may be
//! used in: particulars depend on it, never it on them.

pub mod correlation;
pub mod discriminant;
pub mod fisher;
pub mod ratios;
pub mod regression;
