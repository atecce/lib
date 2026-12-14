# Apple's consolidated balance sheet as lib's companies::aapl::BalanceSheet,
# each line as filed. "Marketable securities" and "Term debt" are each a
# current and a non-current line: the first and last of them.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and shareholders' equity$
has     ^Total assets$
scale   auto

cash_and_cash_equivalents                ^Cash and cash equivalents$
marketable_securities                    ^Marketable securities$@1
accounts_receivable_net                  ^Accounts receivable(, net|, less allowances.*)$
vendor_non_trade_receivables             ^Vendor non-trade receivables$
inventories                              ^Inventories$
other_current_assets                     ^Other current assets$
non_current_marketable_securities        ^Marketable securities$@-1
property_plant_and_equipment_net         ^Property, plant and equipment, net$
intangible_assets_net                    ^Intangible assets, net$
other_non_current_assets                 ^Other non-current assets$
accounts_payable                         ^Accounts payable$
other_current_liabilities                ^Other current liabilities$
deferred_revenue                         ^Deferred revenue$
commercial_paper                         ^Commercial paper( and repurchase agreements?)?$
term_debt                                ^Term debt$@1
non_current_term_debt                    ^Term debt$@-1
other_non_current_liabilities            ^Other non-current liabilities$
common_stock_and_additional_paid_in_capital  ^Common stock and additional paid-in capital.*$
retained_earnings                        ^(Retained earnings|Accumulated deficit).*$
accumulated_other_comprehensive_income   ^Accumulated other comprehensive (income|loss).*$
