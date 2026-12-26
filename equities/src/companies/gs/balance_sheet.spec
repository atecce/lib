# Goldman Sachs's consolidated balance sheet as lib's
# companies::gs::BalanceSheet, read from a 10-Q's or 10-K's text by
# perl/literals.pl, each line as filed (its labels carry what's at fair
# value and pledged: matched by their first words).
/// The consolidated statement of financial condition (balance sheet), in
/// Goldman's order: assets by liquidity, no current/non-current split.
struct  BalanceSheet
define  yes
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and shareholders' equity$
has     ^Total assets$
scale   auto

cash_and_cash_equivalents                  ^Cash and cash equivalents$
securities_purchased_under_agreements_to_resell  ^Securities purchased under agreements to resell.*$
securities_borrowed                        ^Securities borrowed.*$
customer_and_other_receivables             ^(Customer and other )?[Rr]eceivables.*$
trading_assets?                             ^Trading assets.*$
available_for_sale_securities?              ^Available-for-sale securities.*$
held_to_maturity_securities?                ^Held-to-maturity securities.*$
other_investments?                          ^Other investments.*$
loans                                      ^Loans.*$
other_assets                               ^Other assets.*$

deposits                                   ^Deposits.*$
securities_sold_under_agreements_to_repurchase  ^Securities sold under agreements to repurchase.*$
securities_loaned                          ^Securities loaned.*$
other_secured_financings                   ^Other secured financings.*$
customer_and_other_payables                ^(Customer and other )?[Pp]ayables.*$
trading_liabilities?                        ^Trading liabilities.*$
unsecured_short_term_borrowings            ^Unsecured short-term borrowings.*$
unsecured_long_term_borrowings             ^Unsecured long-term borrowings.*$
other_liabilities                          ^Other liabilities.*$

preferred_stock                            ^Preferred stock.*$
common_stock                               ^Common stock.*$
share_based_awards                         ^(Share-based awards|Restricted stock units and employee stock options)$
additional_paid_in_capital                 ^Additional paid-in capital$
retained_earnings                          ^Retained earnings$
accumulated_other_comprehensive_loss?       ^Accumulated other comprehensive (income|loss|income \(loss\))$
stock_held_in_treasury                     ^Stock held in treasury.*$
common_shares_outstanding                  ^Common stock.*shares outstanding.*$ ~ ([\d,]+) and ([\d,]+) shares outstanding
