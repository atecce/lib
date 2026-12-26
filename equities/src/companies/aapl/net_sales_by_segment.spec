# Apple's net sales by reportable segment, its regions (lib's
# companies::aapl::NetSalesBySegment, a crate::breakdown::Breakdown along
# geography): each filing's own quarter (a 10-K's year), each line as
# filed. Retail was a segment of its own to 2014.
struct  NetSalesBySegment
fn      net_sales_by_segment
period  p
flow    quarter
from    ^Americas$
to      ^Total net sales$
end     first
has     ^Greater China( \([a-z0-9]{1,2}\))?$
scale   auto

americas                                 ^Americas( \([a-z0-9]{1,2}\))?$
europe                                   ^Europe( \([a-z0-9]{1,2}\))?$
greater_china                            ^Greater China( \([a-z0-9]{1,2}\))?$
japan                                    ^Japan( \([a-z0-9]{1,2}\))?$
rest_of_asia_pacific                     ^Rest of Asia Pacific( \([a-z0-9]{1,2}\))?$
retail?                                  ^Retail( \([a-z0-9]{1,2}\))?$
total_net_sales                          ^Total net sales$
