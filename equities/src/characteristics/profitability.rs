//! Operating profitability: operating income over the last year, over book
//! equity (Fama and French's, with operating income for revenue less its
//! costs; RMW is long the high).

use super::{known_at, Context, Def};

pub const DEFS: &[Def] = &[Def {
    key: "profitability",
    low_minus_high: false,
    usd_only: false,
    compute: |c: &Context| known_at(c.reports, "OperatingIncome", "12m", c.date).map(|(_, v)| v).zip(c.book()).map(|(o, b)| o / b),
}];
