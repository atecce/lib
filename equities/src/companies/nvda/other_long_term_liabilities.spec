# NVIDIA's other long-term liabilities by kind (lib's
# companies::nvda::OtherLongTermLiabilities), at each 10-Q's and 10-K's
# day from fiscal 2009, as filed: the kinds named changed over the years,
# so each is an Option but the income tax payable and the rest.
/// Other long-term liabilities by kind, at a day, as filed from fiscal
/// 2009: each an Option but the income tax payable and the rest.
struct  OtherLongTermLiabilities
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      other_long_term_liabilities
from    ^(Deferred income tax( liability)?|Income tax payable)$
to      ^Total other long-term liabilities$
has     ^Income tax payable$
scale   auto

income_tax_payable                       ^Income tax payable$
deferred_income_tax?                     ^Deferred income tax( liability)?$
/// Deferred revenue (from Intel's cross license agreement, fiscal
/// 2011-13).
deferred_revenue?                        ^Deferred revenue( from Intel [Cc]ross [Ll]icense [Aa]greement)?$
licenses_payable?                        ^Licenses payable$
employee_benefits?                       ^Employee benefits( liability)?$
asset_retirement_obligations?            ^Asset retirement obligations$
contributions_payable?                   ^Contributions payable$
deferred_rent?                           ^Deferred rent$
interest_rate_swap?                      ^Interest rate swap$
other                                    ^Other$
total                                    ^Total other long-term liabilities$
