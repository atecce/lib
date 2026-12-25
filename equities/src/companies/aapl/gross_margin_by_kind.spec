# Apple's gross margin by kind (crate::disclosures::GrossMarginByKind), from
# fiscal 2019, when its management's discussion began printing products'
# and services' margins apart: each 10-Q's quarter and 10-K's year, the
# period's column first.
struct  crate::disclosures::GrossMarginByKind
fn      gross_margin_by_kind
period  period
flow    quarter
from    ^Products$
to      ^Total gross margin$
has     ^Services$
end     first
scale   auto

products     ^Products$
services     ^Services$
total        ^Total gross margin$
