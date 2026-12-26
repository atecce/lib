# The percentages beside it (crate::disclosures::GrossMarginPercentByKind):
# each kind's gross margin over its own net sales, and the total's, as
# printed. To fiscal 2020 the percentages follow the dollars in one table:
# the last Products and Services rows are the percentages.
struct  crate::disclosures::GrossMarginPercentByKind
fn      gross_margin_percent_by_kind
period  period
flow    quarter
from    ^Products$
to      ^Total gross margin percentage$
has     ^Services$
scale   1

products     ^Products$@-1 !percent
services     ^Services$@-1 !percent
total        ^Total gross margin percentage$ !percent
