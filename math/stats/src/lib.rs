//! Statistics, pure and general: values by day (`Series`), least squares
//! (`regression`), correlation and variance inflation (`correlation`), and
//! the spurious correlation of ratios (`ratios`, Pearson 1897). It names no
//! domain it may be used in: particulars depend on it, never it on them.

mod series;
pub mod correlation;
pub mod ratios;
pub mod regression;

pub use series::Series;
