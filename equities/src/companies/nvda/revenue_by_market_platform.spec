# NVIDIA's revenue by market platform (lib's
# companies::nvda::RevenueByMarketPlatform, a crate::breakdown::Breakdown
# along products): each filing's own quarter (a 10-K's year), from fiscal
# 2016, each line as filed. Its data center's parts follow it in some
# years: compute and networking (fiscal 2024-25), hyperscale and AI
# clouds, industrial and enterprise (2026 on, when edge computing took
# gaming's, visualization's and automotive's place). Every line an Option:
# the platforms changed.
struct  RevenueByMarketPlatform
fn      revenue_by_market_platform
period  p
flow    quarter
from    ^(Data Center|Datacenter|Compute|Gaming)$
to      ^Total revenue$
has     ^(Gaming|Edge Computing|Hyperscale)$
has     ^(Data Center|Datacenter|Compute|Hyperscale)$
scale   auto

data_center?                             ^Data ?[Cc]enter$
compute?                                 ^Compute$
networking?                              ^Networking$
hyperscale?                              ^Hyperscale$
ai_clouds_industrial_and_enterprise?     ^AI Clouds, Industrial, & Enterprise$
gaming?                                  ^Gaming$
professional_visualization?              ^Professional Visualization$
automotive?                              ^Automotive$
oem_and_other?                           ^OEM (&|and) (Other|IP)$
edge_computing?                          ^Edge Computing$
total_revenue                            ^Total revenue$
