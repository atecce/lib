# Apple's consolidated balance sheet as lib's companies::aapl::BalanceSheet,
# each line as filed. "Marketable securities" and "Term debt" are each a
# current and a non-current line: the first and last of them.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and shareholders' equity$
has     ^Total assets$
scale   auto

cash_and_cash_equivalents                CashAndCashEquivalents
marketable_securities                    MarketableSecurities@1
accounts_receivable_net                  AccountsReceivableNet
vendor_non_trade_receivables             VendorNonTradeReceivables
inventories                              Inventories
other_current_assets                     OtherCurrentAssets
non_current_marketable_securities        MarketableSecurities@-1
property_plant_and_equipment_net         PropertyAndEquipmentNet
intangible_assets_net?                    IntangibleAssetsNet
other_non_current_assets                 OtherAssets
accounts_payable                         AccountsPayable
other_current_liabilities                OtherCurrentLiabilities
deferred_revenue                         DeferredRevenue
commercial_paper                         CommercialPaper
term_debt                                ^Term debt$@1
non_current_term_debt                    ^Term debt$@-1
other_non_current_liabilities            OtherLongTermLiabilities
common_stock_and_additional_paid_in_capital  ^Common stock and additional paid-in capital.*$
retained_earnings                        ^(Retained earnings|Accumulated deficit).*$
accumulated_other_comprehensive_income   ^Accumulated other comprehensive (income|loss).*$
