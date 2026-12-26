# Apple's gross margin (crate::disclosures::GrossMargin), each 10-Q's
# quarter and 10-K's year, from its management's discussion: net sales,
# cost of sales, gross margin and its percentage, the period's column
# first. To fiscal 2018; after, the discussion prints products' and
# services' margins apart (not this).
struct  crate::disclosures::GrossMargin
fn      gross_margin
period  period
flow    quarter
from    ^Net sales$
to      ^Gross margin percentage$
has     ^Cost of sales$
has     ^Gross margin$
scale   auto

net_sales          ^Net sales$
cost_of_sales      ^Cost of sales$
gross_margin       ^Gross margin$
percent            ^Gross margin percentage$ !percent !scale 1
