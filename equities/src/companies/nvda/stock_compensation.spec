# Stock-based compensation by function
# (crate::disclosures::StockBasedCompensation), each 10-Q's quarter (a
# 10-K's year), from its stock-based compensation disclosure, as filed.
struct  crate::disclosures::StockBasedCompensation
fn      stock_compensation
period  period
flow    quarter
from    ^Cost of (revenues?|sales)$
to      ^Total( stock-based compensation( expense)?)?$
has     ^Research and development$
has     ^S[ea]l[el]i?n?g?s?,? general and administrative$
scale   auto

cost_of_revenue                          ^Cost of (revenues?|sales)$
research_and_development                 ^Research and development$
selling_general_and_administrative       ^S[ea]l[el]i?n?g?s?,? general and administrative$
restructuring_and_other?                 ^Restructuring and other.*$
total                                    ^Total( stock-based compensation( expense)?)?$
