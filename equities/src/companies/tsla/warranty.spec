# The product warranty reserve's roll-forward
# (crate::disclosures::ProductWarranty), each 10-Q's quarter (a 10-K's
# year), from its warranty disclosure, as filed.
struct  crate::disclosures::ProductWarranty
fn      warranties
period  period
flow    quarter
from    ^Accrued warranty\s*[-—–]+\s*beginning of period$
to      ^Accrued warranty\s*[-—–]+\s*end of period$
scale   auto

beginning                                ^Accrued warranty\s*[-—–]+\s*beginning of period$
accruals                                 ^Provision for warranty$
payments                                 ^Warranty costs incurred$
changes_in_estimates?                    ^(Net changes|Changes) in (a )?liability for pre-existing warranties.*$
other_changes?                           ^(Assumed warranty liability from acquisition|Additional warranty accrued from adoption of the new revenue standard)$
ending                                   ^Accrued warranty\s*[-—–]+\s*end of period$
