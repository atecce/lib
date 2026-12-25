# Earnings per share and the shares behind them
# (crate::disclosures::EarningsPerShare), from the income statement's last
# lines: each filing's own quarter (a 10-K's year), as filed. The
# statement is in millions but its shares in thousands ("except number of
# shares, which are reflected in thousands"), its per-share figures as
# written.
struct  crate::disclosures::EarningsPerShare
fn      earnings_per_share
period  period
flow    quarter
from    ^Earnings per (common )?share:?$
to      ^Diluted:?$
has     ^Shares used in computing earnings per share:?$
scale   auto

basic                                    ^Basic:?$@1 !scale 1
diluted                                  ^Diluted:?$@1 !scale 1
basic_shares                             ^Basic:?$@2 !scale 1000
diluted_shares                           ^Diluted:?$@2 !scale 1000
