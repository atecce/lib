# Tesla's revenues by region, where its customers are (lib's
# companies::tsla::RevenuesByRegion, a crate::breakdown::Breakdown along
# geography): each filing's own quarter (a 10-K's year), from 2014, each
# line as filed. Norway (to 2019) and the Netherlands (2018-19) were
# named; the rest is "Other" to 2022, "Other international" since.
struct  RevenuesByRegion
fn      revenues_by_region
period  p
flow    quarter
from    ^United States$
to      ^Total$
has     ^China$
scale   auto

united_states                            ^United States$
china                                    ^China$
norway?                                  ^Norway$
netherlands?                             ^Netherlands$
other?                                   ^Other$
other_international?                     ^Other international$
total                                    ^Total$
