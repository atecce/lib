# NVIDIA's notes outstanding (crate::disclosures::DebtNotes), at each
# 10-Q's and 10-K's day, from its debt disclosure: each note's carrying
# amount, the discounts and costs netted, and the net carrying amount. A
# note's row prints its remaining term and rate before its amounts, the
# totals' rows only the amounts: each row's this-period amount is its
# second cell from the end (the last year end's, the last).
struct  crate::disclosures::DebtNotes
fn      notes
from    ^\d.*Notes Due \d{4}$
to      ^Net carrying amount$
column  -2
scale   auto

notes*                                       ^\d.*Notes Due \d{4}$
unamortized_discount_and_issuance_costs?     ^Unamortized debt discount( and issuance costs)?$
net_carrying_amount?                         ^Net carrying amount$
