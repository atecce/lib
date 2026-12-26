# JPMorgan Chase's consolidated statement of cash flows as lib's
# companies::jpm::CashFlowStatement, each line as filed: the year to date.
# Held-to-maturity and available-for-sale securities each have their
# "Proceeds from paydowns and maturities" and "Purchases", in that order
# ("@1", "@-1"); the subtotals' labels change with their sign; First
# Republic's acquisition (2023-24), the Visa share exchange (from 2024) and
# the Fed's money market facility (2020) have lines of their own.
/// Its consolidated statement of cash flows over the year to date, each
/// line as filed: what uses cash negative. Held-to-maturity and
/// available-for-sale securities apart; First Republic's acquisition
/// (2023-24), the Visa share exchange (from 2024) and the Fed's money
/// market facility (2020), where filed.
struct  CashFlowStatement
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      cash_flow_statements
period  p
flow    ytd
from    ^Net income$
to      ^Cash and due from banks and deposits with banks at the end of the period$
has     ^Dividends paid$
scale   auto

net_income                               ^Net income$
provision_for_credit_losses              ^Provision for credit losses$
depreciation_and_amortization            ^Depreciation and amortization$
deferred_tax                             ^Deferred tax (expense|benefit|\(benefit\)/expense)(\([a-z]\))?$
bargain_purchase_gain?                   ^(Estimated )?[Bb]argain purchase gain associated with the First Republic acquisition$
visa_share_exchange_gain?                ^Initial gain on the Visa share exchange$
other_adjustments                        ^Other$
originations_of_loans_held_for_sale      ^Originations and purchases of loans held-for-sale(\([a-z]\))?$
proceeds_from_loans_held_for_sale        ^Proceeds from sales, securitizations and paydowns of loans held-for-sale(\([a-z]\))?$
trading_assets                           ^Trading assets(\([a-z]\))?$
securities_borrowed                      ^Securities borrowed$
accrued_interest_and_accounts_receivable ^Accrued interest and accounts receivable$
other_assets                             ^Other assets(\([a-z]\))?$
trading_liabilities                      ^Trading liabilities$
accounts_payable_and_other_liabilities   ^Accounts payable and other liabilities(\([a-z]\))?$
other_operating_adjustments              ^Other operating adjustments(\([a-z]\))?$
net_cash_from_operating_activities       ^Net cash .*operating activities$
federal_funds_sold_and_resale_agreements ^Federal funds sold and securities purchased under resale agreements$
held_to_maturity_paydowns_and_maturities ^Proceeds from paydowns and maturities$@1
held_to_maturity_purchases               ^Purchases$@1
available_for_sale_paydowns_and_maturities  ^Proceeds from paydowns and maturities$@-1
available_for_sale_sales                 ^Proceeds from sales$
available_for_sale_purchases             ^Purchases$@-1
sales_of_loans_held_for_investment       ^Proceeds from sales and securitizations of loans held-for-investment$
other_changes_in_loans                   ^Other changes in loans, net(\([a-z]\))?$
first_republic_acquisition?              ^Net cash used in (the )?First Republic [Aa]cquisition$
money_market_facility_purchases?         ^(Net )?[Pp]urchases of assets pursuant to nonrecourse advances provided by the FRBB under the MMLF$
all_other_investing                      ^All other investing activities, net$
net_cash_from_investing_activities       ^Net cash .*investing activities$
deposits                                 ^Deposits$
federal_funds_purchased_and_repurchase_agreements  ^Federal funds purchased and securities loaned or sold under repurchase agreements$
short_term_borrowings                    ^Short-term borrowings$
beneficial_interests_issued_by_consolidated_vies  ^Beneficial interests issued by consolidated VIEs$
proceeds_from_long_term_borrowings       ^Proceeds from long-term borrowings$
payments_of_long_term_borrowings         ^Payments of long-term borrowings$
proceeds_from_preferred_stock?           ^Proceeds from issuance of preferred stock$
redemption_of_preferred_stock?           ^Redemption of preferred stock$
treasury_stock_repurchased               ^Treasury stock repurchased$
dividends_paid                           ^Dividends paid$
all_other_financing                      ^All other financing activities, net$
net_cash_from_financing_activities       ^Net cash .*financing activities$
effect_of_exchange_rate_changes          ^Effect of exchange rate changes on cash and due from banks and deposits with banks$
net_change_in_cash                       ^Net (increase|decrease|increase/\(decrease\)|\(decrease\)/increase) in cash and due from banks and deposits with banks$
cash_at_beginning                        ^Cash and due from banks and deposits with banks at the beginning of the period$
cash_at_end                              ^Cash and due from banks and deposits with banks at the end of the period$
