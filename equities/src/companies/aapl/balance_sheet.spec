# Apple's consolidated balance sheet as lib's companies::aapl::BalanceSheet,
# each line as filed, from 2001. "Marketable securities" and "Term debt"
# are each a current and a non-current line since 2018 (the first of two,
# the last); before, "Short-term marketable securities" (or "investments")
# and "Long-term marketable securities", "Current portion of long-term
# debt" and "Long-term debt". "Accrued expenses" became "Other current
# liabilities"; deferred tax assets were current to fiscal 2015, goodwill
# apart to 2017, deferred revenue current and non-current from 2008; to
# 2007 its non-current liabilities one line, to 2004 its deferred tax
# liabilities, its long-term securities "Non-current debt and equity
# investments" (a label's tail repeated in 2003 and 2006: the markup's). The
# first 10-Q, December 2000's, is plain text: not read.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and shareholders' equity$
has     ^Total assets$
scale   auto

cash_and_cash_equivalents                CashAndCashEquivalents
marketable_securities                    ^Short-term (marketable securities|investments)$ || MarketableSecurities@1
accounts_receivable_net                  AccountsReceivableNet || ^Accounts receivable\b.*$
vendor_non_trade_receivables?            VendorNonTradeReceivables
inventories                              Inventories
deferred_tax_assets?                     ^Deferred tax assets$
other_current_assets                     OtherCurrentAssets
non_current_marketable_securities?       ^(Long-term marketable securities|Non-current debt and equity investments)$ || MarketableSecurities@2/2
property_plant_and_equipment_net         PropertyAndEquipmentNet || ^Property, plant,? and equipment, net$
goodwill?                                ^Goodwill$
intangible_assets_net?                   IntangibleAssetsNet || ^Acquired intangible assets(, net)?$
other_non_current_assets                 OtherAssets
accounts_payable                         AccountsPayable
other_current_liabilities                OtherCurrentLiabilities || ^Accrued expenses$
deferred_revenue?                        DeferredRevenue@1
commercial_paper?                        CommercialPaper
term_debt?                               ^(Current portion of long-term debt|Current debt)$ || ^Term debt$@1/2
non_current_term_debt?                   ^Long-term debt$ || ^Term debt$@-1
deferred_revenue_non_current?            ^Deferred revenue(,| -| –) non-current$ || ^Deferred revenue$@2/2
other_non_current_liabilities            ^Long-term debt and other non-current liabilities$ + ^Deferred tax liabilities$ || OtherLongTermLiabilities || ^(Non-current liabilities|Deferred tax liabilities)( ?and other non-current liabilities)*$
common_stock_and_additional_paid_in_capital  ^Common stock( and additional paid-in capital|, no par value).*$
retained_earnings                        ^(Retained earnings|Accumulated deficit).*$
accumulated_other_comprehensive_income   ^Accumulated other comprehensive .*$
deferred_stock_compensation?             ^(Acquisition-related )?[Dd]eferred stock compensation$
