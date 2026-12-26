# Net income per share and the shares behind it
# (crate::disclosures::EarningsPerShare), from the income statement's last
# lines: each filing's own quarter (a 10-K's year), as filed; shares in the
# statement's own unit, per-share figures as written.
struct  crate::disclosures::EarningsPerShare
fn      earnings_per_share
period  period
flow    quarter
from    ^Net (income|loss|income \(loss\)) per (common )?share:?$
to      ^Diluted:?$
has     ^Weighted average shares used in per share computation:?$
scale   auto

basic                                    ^Basic:?$@1 !scale 1
diluted                                  ^Diluted:?$@1 !scale 1
basic_shares                             ^Basic:?$@2
diluted_shares                           ^Diluted:?$@2
