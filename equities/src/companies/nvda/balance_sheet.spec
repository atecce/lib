# NVIDIA's condensed consolidated balance sheet as lib's
# companies::nvda::BalanceSheet, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl, each line as filed.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and (share|stock)holders' equity$
has     ^Total assets$
scale   auto

cash_and_cash_equivalents                ^Cash and cash equivalents$
marketable_securities                    ^Marketable (debt )?securities$
accounts_receivable_net                  ^Accounts receivable, net$
inventories                              ^Inventories$
prepaid_expenses_and_other_current_assets  ^Prepaid expenses and other current assets$
property_and_equipment_net               ^Property and equipment, net$
operating_lease_assets                   ^Operating lease assets$
goodwill                                 ^Goodwill$
intangible_assets_net                    ^Intangible assets, net$
deferred_income_tax_assets               ^Deferred income tax assets$
other_assets                             ^Other assets$
accounts_payable                         ^Accounts payable$
accrued_and_other_current_liabilities    ^Accrued and other current liabilities$
short_term_debt                          ^Short-term debt$
long_term_debt                           ^Long-term debt$
long_term_operating_lease_liabilities    ^Long-term operating lease liabilities$
other_long_term_liabilities              ^Other long-term liabilities$
marketable_equity_securities?            ^Marketable equity securities$
non_marketable_securities?               ^Non-marketable (equity )?securities$
