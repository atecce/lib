//! Book-to-market: book equity over market value (HML is long the high:
//! high is "value", low is "growth"). None where book equity is negative.

use super::{Context, Def};

pub const DEFS: &[Def] = &[Def {
    key: "book_to_market",
    low_minus_high: false,
    usd_only: false,
    compute: |c: &Context| c.book().zip(c.size()).map(|(b, m)| b / m),
}];
