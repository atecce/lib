# The product warranty reserve's roll-forward
# (crate::disclosures::ProductWarranty), each 10-Q's quarter (a 10-K's
# year), from its warranty disclosure, as filed.
struct  crate::disclosures::ProductWarranty
fn      warranties
period  period
flow    quarter
from    ^Balance at beginning of period$
to      ^Balance at end of period$
has     ^(Additions|Utilization|Deductions)$
scale   auto

beginning                                ^Balance at beginning of period$
accruals                                 ^Additions$
payments                                 ^(Utilization|Deductions)$ !negative
changes_in_estimates?                    ^Changes in (estimates|liability for pre-existing warranties).*$
other_changes?                           ^(Assumed warranty liability from acquisition|Acquisitions?)$
ending                                   ^Balance at end of period$
