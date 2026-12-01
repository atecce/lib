//! Statistics, pure and general: values by day (`Series`), and least squares
//! (`regression`). Nothing here is about finance; equities (the accounting),
//! valuation (the models) and backtest (the tests of strategies) build on
//! it, and econometrics and machine learning would, as crates of their own.

mod series;
pub mod regression;

pub use series::Series;
