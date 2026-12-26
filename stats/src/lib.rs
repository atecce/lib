//! Statistics, pure and general: values by day (`Series`), least squares
//! (`regression`), correlation and variance inflation (`correlation`), and
//! the spurious correlation of ratios (`ratios`, Pearson 1897). Nothing here
//! is about finance; equities (the accounting), valuation (the models) and
//! backtest (the tests of strategies) build on it, and econometrics and
//! machine learning would, as crates of their own.

mod series;
pub mod correlation;
pub mod ratios;
pub mod regression;

pub use series::Series;
