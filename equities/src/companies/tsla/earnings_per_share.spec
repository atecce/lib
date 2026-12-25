# Net income per share of common stock and the shares behind it
# (crate::disclosures::EarningsPerShare), from the income statement's last
# lines: each filing's own quarter (a 10-K's year), as filed; shares in the
# statement's own unit, per-share figures as written. Read where basic and
# diluted are printed apart (the loss years' single "basic and diluted"
# line isn't).
struct  crate::disclosures::EarningsPerShare
fn      earnings_per_share
period  period
flow    quarter
from    ^Net (income|loss|income \(loss\)) per share of common stock attributable to common stockholders$
to      ^Diluted$
has     ^Weighted average shares used in computing net (income|loss|income \(loss\)) per share of common stock$
scale   auto

basic                                    ^Basic$@1 !scale 1
diluted                                  ^Diluted$@1 !scale 1
basic_shares                             ^Basic$@2
diluted_shares                           ^Diluted$@2
