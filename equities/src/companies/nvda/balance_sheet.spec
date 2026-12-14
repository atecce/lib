# NVIDIA's condensed consolidated balance sheet as lib's
# companies::nvda::BalanceSheet, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl, each line as filed.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^(Total liabilities(,| and) (convertible debt conversion obligation and )?(share|stock)holders' equity|Total)$
has     ^Total (current )?assets$
scale   auto

cash_and_cash_equivalents                ^Cash and cash equivalents$
marketable_securities                    ^Marketable (debt )?securities$
accounts_receivable_net                  ^Accounts receivable(, net|, less allowances.*)$
inventories                              ^Inventor(y|ies)(, net)?$
prepaid_expenses_and_other_current_assets  ^Prepaid expenses and other( current assets)?$ + ^Prepaid and deferred (income )?taxes$ + ^Restricted cash$
property_and_equipment_net               ^Property and equipment, net$
operating_lease_assets                   ^Operating lease assets$
goodwill                                 ^Goodwill( and intangible assets, net)?$
intangible_assets_net                    ^Intangible assets, net$
deferred_income_tax_assets               ^Deferred [Ii]ncome [Tt]ax(es| assets)(, non-current)?$
other_assets                             ^(Other|Deposits and other) assets$
accounts_payable                         ^Accounts payable$
accrued_and_other_current_liabilities    ^Accrued (and other current liabilities|liabilities( and other( current liabilities)?)?)$ + ^Interest payable on convertible debenture$ + ^Deferred revenue$
short_term_debt                          ^((Convertible )?[Ss]hort-term debt|Convertible debt, short-term|Current portion of (note and )?capital lease obligations|Notes [Pp]ayable and other)$
long_term_debt                           ^(Long-term debt|Long-term convertible debenture)$
long_term_operating_lease_liabilities    ^Long-term operating lease liabilities$
other_long_term_liabilities              ^((Other )?[Ll]ong-term liabilities|Deferred tax and other long-term liabilities|Deferred income tax liabilities)$
shareholders_equity                      ^Total (share|stock)holders' equity$
marketable_equity_securities?            ^Marketable equity securities$
non_marketable_securities?               ^Non-marketable (equity )?securities$
capital_lease_obligations_long_term?     ^Capital lease obligations, (long[- ]term|less current portion)$
convertible_debt_conversion_obligation?  ^Convertible debt conversion obligation$
