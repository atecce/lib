# Tesla's segments' results (lib's companies::tsla::SegmentResults, a
# crate::breakdown::Breakdown along segments): its automotive and its
# energy generation and storage segments' revenues and gross profit (and
# cost of revenues, since 2024), each filing's own quarter (a 10-K's
# year), from 2017. The table heads each segment's lines with its name,
# so they are read headed: "Automotive segment: Revenues".
struct  SegmentResults
fn      segment_results
period  p
flow    quarter
from    ^Automotive( & services and other)? segment$
to      ^Gross profit$
has     ^Energy generation and storage segment$
headings yes
scale   auto

automotive_revenues                      ^Automotive( & services and other)? segment: Revenues$
automotive_cost_of_revenues?             ^Automotive( & services and other)? segment: Cost of revenues$
automotive_gross_profit                  ^Automotive( & services and other)? segment: Gross profit$
energy_revenues                          ^Energy generation and storage segment: Revenues$
energy_cost_of_revenues?                 ^Energy generation and storage segment: Cost of revenues$
energy_gross_profit                      ^Energy generation and storage segment: Gross profit$
