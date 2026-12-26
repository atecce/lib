# The provision for income taxes and the effective tax rate
# (crate::disclosures::EffectiveTaxRate), from the results of operations'
# income tax table: each filing's own quarter (a 10-K's year), as filed;
# the rate in percent as printed.
struct  crate::disclosures::EffectiveTaxRate
fn      effective_tax_rate
period  period
flow    quarter
from    ^(\(Benefit from\) )?[Pp]rovision for income taxes$
to      ^Effective tax rate$
scale   auto

provision                                ^(\(Benefit from\) )?[Pp]rovision for income taxes$
rate_percent                             ^Effective tax rate$ !scale 1
