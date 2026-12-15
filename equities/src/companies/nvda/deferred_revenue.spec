# NVIDIA's deferred revenue roll-forward (crate::disclosures::DeferredRevenue),
# the year to date, from fiscal 2025, as filed.
struct  crate::disclosures::DeferredRevenue
fn      deferred_revenue
period  period
flow    ytd
from    ^Balance at beginning of period$
to      ^Balance at end of period$
has     ^Deferred revenue additions$
scale   auto

beginning                                ^Balance at beginning of period$
additions                                ^Deferred revenue additions$
recognized                               ^Revenue recognized$ !negative
ending                                   ^Balance at end of period$
