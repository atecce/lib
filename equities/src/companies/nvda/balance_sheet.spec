# NVIDIA's condensed consolidated balance sheet as lib's
# companies::nvda::BalanceSheet, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl, each line as filed.
struct  BalanceSheet
define  yes
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^(Total liabilities(,| and) (convertible debt conversion obligation and )?(share|stock)holders' equity|Total)$
has     ^Total (current )?assets$
scale   auto

cash_and_cash_equivalents                CashAndCashEquivalents
marketable_securities                    MarketableSecurities
accounts_receivable_net                  AccountsReceivableNet
inventories                              Inventories
prepaid_expenses_and_other_current_assets  PrepaidExpensesAndOtherCurrentAssets + ^Prepaid and deferred (income )?taxes$ + ^Restricted cash$

property_and_equipment_net               PropertyAndEquipmentNet
operating_lease_assets?                   OperatingLeaseAssets
goodwill                                 Goodwill + ^Goodwill and intangible assets, net$
intangible_assets_net?                    IntangibleAssetsNet
deferred_income_tax_assets?               DeferredIncomeTaxAssets || ^Deferred [Ii]ncome [Tt]axes(, non-current)?$
other_assets                             OtherAssets

accounts_payable                         AccountsPayable
accrued_and_other_current_liabilities    AccruedAndOtherCurrentLiabilities + ^Interest payable on convertible debenture$ + ^Deferred revenue$
short_term_debt?                          ShortTermDebt + ^(Current portion of (note and )?capital lease obligations|Notes [Pp]ayable and other)$

long_term_debt?                           LongTermDebt + ^Long-term convertible debenture$
long_term_operating_lease_liabilities?    LongTermOperatingLeaseLiabilities
other_long_term_liabilities?              OtherLongTermLiabilities + ^(long-term liabilities|Deferred income tax liabilities)$

/// Total shareholders' equity, as filed: with the liabilities, what
/// the assets come to (a test).
shareholders_equity                      StockholdersEquity

// Lines a filing shows apart, or doesn't have (None): the marketable
// equity securities and the non-marketable ones NVIDIA's balance sheet
// shows on lines of their own from fiscal 2026.
marketable_equity_securities?            EquitySecuritiesFvNi
non_marketable_securities?               ^Non-marketable (equity )?securities$
/// Capital lease obligations due after a year (fiscal 2009-2016: its
/// Santa Clara buildings; us-gaap's CapitalLeaseObligationsNoncurrent).
capital_lease_obligations_long_term?     ^Capital lease obligations, (long[- ]term|less current portion)$
/// The convertible notes' conversion obligation, between liabilities
/// and equity (fiscal 2016-2019: temporary equity, us-gaap's
/// TemporaryEquityCarryingAmountAttributableToParent).
convertible_debt_conversion_obligation?  ^Convertible debt conversion obligation$
