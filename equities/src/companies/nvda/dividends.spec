# Cash dividends declared per share (crate::disclosures::DividendsPerShare),
# each filing's own: a 10-Q's quarter, a 10-K's year (its fourth quarter
# is the year less the three before), as filed (per share as the shares
# were then), unscaled. With the splits, what un-adjusts the compiled
# closes (crate::prices::actual). From 2019, dividends_in_label.spec.
struct  crate::disclosures::DividendsPerShare
fn      dividends_per_share
period  period
flow    quarter
from    ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
to      ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
scale   1

per_share                                ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
