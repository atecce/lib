# Apple's cash, cash equivalents and marketable securities by type
# (crate::disclosures::SecuritiesByType), at each 10-Q's and 10-K's day,
# from its fair value note's first table (the period's; the last year
# end's follows): cash, then each security's adjusted cost, unrealized
# gains and losses, fair value and where it sits, a cell each, and the
# totals. Its levels' headings and subtotals aren't securities.
struct  crate::disclosures::SecuritiesByType
fn      securities
from    ^Cash$
to      ^Total$
has     ^Subtotal$
scale   auto

cash                               ^Cash$ !column 1
adjusted_cost*                     ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 1
unrealized_gains*                  ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 2
unrealized_losses*                 ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 3
fair_value*                        ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 4
in_cash_equivalents*               ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 5
in_current*                        ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 6
in_non_current*                    ^(?!Cash$|Subtotal$|Total$|Level\b)\S.*$ !column 7
total_adjusted_cost                ^Total$ !column 1
total_fair_value                   ^Total$ !column 4
total_cash_and_cash_equivalents    ^Total$ !column 5
total_current                      ^Total$ !column 6
total_non_current                  ^Total$ !column 7
