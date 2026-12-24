//! Size: market value, in its listing's currency (Fama and French's SMB is
//! long the small). Its distribution in dollars only: across currencies
//! the values don't compare.

use super::{Context, Def};

pub const DEFS: &[Def] = &[Def { key: "size", low_minus_high: true, usd_only: true, compute: |c: &Context| c.size() }];
