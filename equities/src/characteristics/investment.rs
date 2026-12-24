//! Investment: total assets' growth over the year, how fast it's investing
//! (CMA, conservative minus aggressive, is long the low).

use super::{known_at, year_before, Context, Def};

pub const DEFS: &[Def] = &[Def {
    key: "investment",
    low_minus_high: true,
    usd_only: false,
    compute: |c: &Context| known_at(c.reports, "TotalAssets", "pit", c.date).and_then(|(end, now)| {
        let before = year_before(c.reports, "TotalAssets", "pit", end, c.date)?;
        (before > 0.0).then(|| now / before - 1.0)
    }),
}];
