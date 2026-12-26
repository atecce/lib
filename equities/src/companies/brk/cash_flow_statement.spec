# Berkshire Hathaway's consolidated statement of cash flows as lib's
# companies::brk::CashFlowsAsFiled, each line as filed: the year to date.
# Each section has an "Other", some filings renaming one of them: the
# operating section's "Other, including asset impairment charges" (2020-21)
# and the financing section's "Other, principally transactions with
# noncontrolling interests" (from 2022), so a plain "Other"'s place shifts:
# the investing section's is the first plain one where the operating
# section's is renamed, else the second. Its cash at the period's end is
# "at the end of the year", "of the first quarter" and so on.
/// Its statement of cash flows over the year to date, as filed.
struct  CashFlowsAsFiled
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      cash_flow_statements
period  p
flow    ytd
from    ^Net earnings( \(loss\))?$
to      ^Cash and cash equivalents and restricted cash at (the )?end of (the )?(year|first quarter|second quarter|third quarter) ?\*?$
has     ^Net cash flows from financing activities$
scale   auto

net_earnings                             ^Net earnings( \(loss\))?$
investment_gains                         ^Investment (gains/losses|\(gains\) losses)$
depreciation_and_amortization            ^Depreciation and amortization$
discount_accretion?                      ^Discount accretion on investments, principally U\.S\. Treasury Bills$
equity_method_impairments?               ^Equity method investment impairment losses$
other_operating                          ^Other, including asset impairment charges$ || ^Other$@1
unpaid_losses                            ^(Losses|Unpaid losses) and loss adjustment expenses$
deferred_charges_reinsurance             ^Deferred charges( reinsurance assumed|\s*-\s*retroactive reinsurance)$
unearned_premiums                        ^Unearned (insurance )?premiums$
receivables_and_originated_loans         ^Receivables and originated loans$
inventories?                             ^Inventories$
other_assets                             ^Other assets$
other_liabilities                        ^Other liabilities$
income_taxes                             ^Income taxes$
net_cash_from_operating_activities       ^Net cash flows from operating activities$
purchases_of_treasury_bills_and_fixed_maturities  ^Purchases of U\.S\. Treasury Bills and fixed maturity securities$
purchases_of_equity_securities           ^Purchases of equity securities$
sales_of_treasury_bills_and_fixed_maturities  ^Sales of U\.S\. Treasury Bills and fixed maturity securities$
redemptions_of_treasury_bills_and_fixed_maturities  ^Redemptions and maturities of U\.S\. Treasury Bills and fixed maturity securities$
sales_of_equity_securities               ^Sales( and redemptions)? of equity securities$
purchases_of_loans?                      ^Purchases of loans and finance receivables$
collections_of_loans?                    ^Collections of loans and finance receivables$
acquisitions_of_businesses?              ^Acquisitions of businesses, net of cash acquired$
capital_expenditures                     ^Purchases of property, plant and equipment and equipment held for lease$
other_investing                          ^Other$@1 if ^Other, including asset impairment charges$ || ^Other$@2
net_cash_from_investing_activities       ^Net cash flows from investing activities$
insurance_and_other_borrowings?          ^Proceeds from borrowings of insurance and other businesses$
railroad_utilities_and_energy_borrowings?  ^Proceeds from borrowings of railroad, utilities and energy businesses$
insurance_and_other_repayments           ^Repayments of borrowings of insurance and other businesses$
railroad_utilities_and_energy_repayments ^Repayments of borrowings of railroad, utilities and energy businesses$
short_term_borrowings                    ^Changes in short[ -]term borrowings, net$
treasury_stock?                          ^Acquisitions? of treasury stock$
other_financing                          ^Other, principally transactions with noncontrolling interests$ || ^Other$@-1
net_cash_from_financing_activities       ^Net cash flows from financing activities$
effect_of_exchange_rate_changes          ^Effects of foreign currency exchange rate changes$
net_change_in_cash                       ^(Increase|Decrease|Increase \(decrease\)) in cash and cash equivalents and restricted cash$
cash_at_beginning                        ^Cash and cash equivalents and restricted cash at (the )?beginning of (the )?year ?\*?$
cash_at_end                              ^Cash and cash equivalents and restricted cash at (the )?end of (the )?(year|first quarter|second quarter|third quarter) ?\*?$
