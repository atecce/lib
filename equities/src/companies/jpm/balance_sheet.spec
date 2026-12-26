# JPMorgan Chase's consolidated balance sheet as lib's
# companies::jpm::BalanceSheet, each line as filed, at the period's end:
# what it holds (cash, deposits at other banks, reverse repos, securities
# borrowed, trading assets, investment securities, loans) and how it's
# funded. Its labels carry parentheticals whose amounts change each filing
# ("Trading assets (included assets pledged of $89,073 ...)"), and
# footnote marks, alone or before them ("Other assets(a) (included
# ...)"). Investment securities are one line to 2019; from 2020,
# available-for-sale and held-to-maturity, and their subtotal.
/// Its consolidated balance sheet at a day. Investment securities are one
/// line to 2019; from 2020, available-for-sale and held-to-maturity, and
/// `investment_securities` their subtotal. What reduces a total (the
/// allowance for loan losses, treasury stock, the RSU trust's shares), as
/// filed, negative.
struct  BalanceSheet
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      balance_sheets
from    ^Cash and due from banks$
to      ^Total liabilities and stockholders' equity$
has     ^Deposits with banks$
scale   auto

cash_and_due_from_banks                  ^Cash and due from banks$
deposits_with_banks                      ^Deposits with banks$
federal_funds_sold_and_resale_agreements ^Federal funds sold and securities purchased under resale agreements(\([a-z]\))?( \(.*\))?$
securities_borrowed                      ^Securities borrowed(\([a-z]\))?( \(.*\))?$
trading_assets                           ^Trading assets(\([a-z]\))?( \(.*\))?$ || ^Debt and equity instruments.*$@1/2 + ^Derivative receivables$
available_for_sale_securities?           ^Available-for-sale securities(\([a-z]\))?( \(.*\))?$
held_to_maturity_securities?             ^Held-to-maturity securities(,? \(?net of allowance for credit losses.*)?$
investment_securities                    ^Investment securities, net of allowance for credit losses$ || ^Investment securities(\([a-z]\))?( \(.*\))?$ || ^Securities( \(.*\))?$
loans                                    ^Loans(\([a-z]\))?( \(.*\))?$
allowance_for_loan_losses                ^Allowance for loan losses$
loans_net                                ^Loans, net of allowance for loan losses$
accrued_interest_and_accounts_receivable ^Accrued interest and accounts receivable$
premises_and_equipment                   ^Premises and equipment$
goodwill_msrs_and_other_intangibles      ^Goodwill, MSRs and other intangible assets$ || ^Goodwill$ + ^Mortgage servicing rights$ + ^Other intangible assets$
other_assets                             ^Other assets(\([a-z]\))?( \(.*\))?$
total_assets                             ^Total assets(\([a-z]\))?$
deposits                                 ^Deposits(\([a-z]\))?( \(.*\))?$
federal_funds_purchased_and_repurchase_agreements  ^Federal funds purchased and securities loaned or sold under repurchase agreements(\([a-z]\))?( \(.*\))?$
short_term_borrowings                    ^Short-term borrowings(\([a-z]\))?( \(.*\))?$ || ^Commercial paper( \(.*\))?$ + ^Other borrowed funds( \(.*\))?$
trading_liabilities                      ^Trading liabilities$ || ^Debt and equity instruments.*$@2/2 + ^Derivative payables$
accounts_payable_and_other_liabilities   ^Accounts payable and other liabilities(\([a-z]\))?( \(.*\))?$
beneficial_interests_issued_by_consolidated_vies  ^Beneficial interests issued by consolidated (VIEs|variable interest entities)(\([a-z]\))?( \(.*\))?$
long_term_debt                           ^Long-term debt(\([a-z]\))?( \(.*\))?$
total_liabilities                        ^Total liabilities(\([a-z]\))?$
preferred_stock                          ^Preferred stock(\([a-z]\))?( \(.*\))?$
common_stock                             ^Common stock(\([a-z]\))?( \(.*\))?$
additional_paid_in_capital               ^Additional paid-in capital$
retained_earnings                        ^Retained earnings$
accumulated_other_comprehensive_income   ^Accumulated other comprehensive (income|loss|losses|income/\(loss\)|income/loss|\(loss\))$
shares_held_in_rsu_trust?                ^Shares held in (restricted stock units|RSU Trust).*$
treasury_stock                           ^Treasury stock, at cost(\([a-z]\))?( \(.*\))?$
total_stockholders_equity                ^Total stockholders' equity$
total_liabilities_and_stockholders_equity  ^Total liabilities and stockholders' equity$
