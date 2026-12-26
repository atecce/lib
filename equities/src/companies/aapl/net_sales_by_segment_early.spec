# Apple's net sales by reportable segment before Greater China was one (lib's
# companies::aapl::NetSalesBySegmentEarly, a crate::breakdown::Breakdown
# along geography), from its management's discussion, to fiscal 2012: each
# filing's own quarter (a 10-K's year), each line as filed.
struct  NetSalesBySegmentEarly
fn      net_sales_by_segment_early
period  p
flow    quarter
from    ^Americas net sales$
to      ^Total net sales$
end     first
has     ^Japan net sales$
scale   auto

americas                                 ^Americas net sales$
europe                                   ^Europe net sales$
japan                                    ^Japan net sales$
asia_pacific?                            ^Asia[- ]Pacific net sales$
retail?                                  ^Retail net sales$
other_segments?                          ^Other [Ss]egments net sales( \([a-z0-9]{1,2}\))?$
total_net_sales                          ^Total net sales$
