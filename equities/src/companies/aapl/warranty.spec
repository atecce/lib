# Apple's product warranty reserve's roll-forward
# (crate::disclosures::ProductWarranty), each 10-Q's quarter (a 10-K's
# year), from its warranty note, as filed (fiscal 2002 to 2022: it stopped
# printing it after).
struct  crate::disclosures::ProductWarranty
fn      warranties
period  period
flow    quarter
from    ^Beginning accrued warranty and related costs$
to      ^Ending accrued warranty and related costs$
scale   auto
const   changes_in_estimates: None
const   other_changes: None

beginning                                ^Beginning accrued warranty and related costs$
payments                                 ^Cost of warranty claims$
accruals                                 ^Accruals for product warrant(y|ies)$
ending                                   ^Ending accrued warranty and related costs$
