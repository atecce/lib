//! Mathematics, pure and general: dense matrices as rows (`Vec<Vec<f64>>`)
//! and their inverse. The callers are small regressions (a few dozen
//! columns): stats' least squares and backtest's standard errors share one
//! inverse here rather than each keeping its own.

pub mod matrix;
