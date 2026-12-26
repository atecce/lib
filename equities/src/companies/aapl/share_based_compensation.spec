# Share-based compensation and its income tax benefit
# (crate::disclosures::ShareBasedCompensationTax), from the note's two-line
# table: each filing's own quarter (a 10-K's year), as filed. (The cash
# flow statement's "Share-based compensation expense" row is its own: no
# benefit line follows it there.)
struct  crate::disclosures::ShareBasedCompensationTax
fn      share_based_compensation
period  period
flow    quarter
from    ^Share-based compensation expense$
to      ^Income tax benefit related to share-based compensation expense$
scale   auto

expense                                  ^Share-based compensation expense$
income_tax_benefit                       ^Income tax benefit related to share-based compensation expense$ !negative
