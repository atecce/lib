# NVIDIA's revenue by reportable segment (lib's
# companies::nvda::RevenueBySegment, a crate::breakdown::Breakdown along
# segments): its compute & networking and its graphics, each filing's own
# quarter (a 10-K's year), as filed from fiscal 2023.
struct  RevenueBySegment
fn      revenue_by_segment
period  p
flow    quarter
from    ^Compute & Networking$
to      ^Total$
has     ^Graphics$
scale   auto

compute_and_networking                   ^Compute & Networking$
graphics                                 ^Graphics$
total                                    ^Total$
