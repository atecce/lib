# NVIDIA's revenue by region, where it bills its customers (lib's
# companies::nvda::RevenueByRegion, a crate::breakdown::Breakdown along
# geography): each filing's own quarter (a 10-K's year), each line as
# filed. The regions named changed over the years; each is an Option.
struct  RevenueByRegion
fn      revenue_by_region
period  p
flow    quarter
from    ^(United States|Other Americas|Taiwan|China( \(including Hong Kong\))?|Singapore|Other Asia Pacific|Europe)$
to      ^Total revenue$
has     ^United States$
scale   auto

united_states                            ^United States$
other_americas?                          ^Other Americas$
taiwan?                                  ^Taiwan$
china?                                   ^China( \(including Hong Kong\))?$
singapore?                               ^Singapore$
other_asia_pacific?                      ^Other Asia Pacific$
europe?                                  ^Europe$
other_countries?                         ^Other countries$
other?                                   ^Other$
total_revenue                            ^Total revenue$
