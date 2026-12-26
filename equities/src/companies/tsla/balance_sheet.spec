# Tesla's consolidated balance sheet as lib's companies::tsla::BalanceSheet,
# read from a 10-Q's or 10-K's text by perl/literals.pl, each line as filed
# (the lines of some years only are Options), from its first 10-Q (2010).
# Its wordings changed (2012's "Reservation payments" are today's
# "Customer deposits"), and some layouts file a line twice, current and
# not, under one label ("Capital lease obligations" in 2015): "@n/m" takes
# the nth of m such rows, "if" counts a row only beside another. The
# balance identity (total_liabilities_and_equity) is held to each sheet in
# a test.
struct  BalanceSheet
define  yes
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities(,| and) (convertible preferred stock and )?(stockholders' )?(equity|deficit)( \(deficit\))?$
scale   auto

cash_and_cash_equivalents                       CashAndCashEquivalents
marketable_securities?                           MarketableSecurities || ^Restricted cash and marketable securities$
accounts_receivable_net                         AccountsReceivableNet
inventories                                     Inventories
prepaid_expenses_and_other_current_assets       PrepaidExpensesAndOtherCurrentAssets

operating_lease_vehicles_net?                    OperatingLeaseVehiclesNet
solar_energy_systems_net?                        SolarEnergySystemsNet

property_and_equipment_net                      PropertyAndEquipmentNet
operating_lease_assets?                          OperatingLeaseAssets
digital_assets?                                  DigitalAssets
intangible_assets_net?                           IntangibleAssetsNet
goodwill?                                        Goodwill
deferred_income_tax_assets?                      DeferredIncomeTaxAssets || ^Deferred [Ii]ncome [Tt]axes(, non-current)?$
other_assets                                    OtherAssets

accounts_payable                                AccountsPayable
accrued_and_other_current_liabilities           AccruedAndOtherCurrentLiabilities
deferred_revenue                                DeferredRevenue@1
customer_deposits?                               ^(Customer deposits|Reservation payments)$
current_portion_of_debt_and_finance_leases      ShortTermDebt || ^Long-term debt and capital leases$@1/2 || ^Capital lease obligations, current portion$ + ^Long-term debt, current portion$ + ^Convertible (debt|senior notes)(, current portion)?$ + ^Convertible senior notes and other debt$@1/1 || ^Capital lease obligations$@1/2 + ^Convertible senior notes and other debt$@1/2

debt_and_finance_leases_net_of_current_portion  DebtAndFinanceLeasesNetOfCurrentPortion || ^Long-term debt and capital leases$@2/2 || ^Long-term debt and capital leases$@1/1 || ^Capital lease obligations, less current portion$ + ^Long-term debt(, net)?(, less current portion)?$ + ^Convertible (debt|senior notes( and other debt)?), less current portion$ || ^Capital lease obligations$@2/2 + ^Convertible senior notes and other debt$@2/2
deferred_revenue_net_of_current_portion         DeferredRevenueNetOfCurrentPortion || DeferredRevenue@2/2
other_long_term_liabilities                     OtherLongTermLiabilities

stockholders_equity                             StockholdersEquity

// Lines a filing shows apart, or folds into another (None): restricted
// cash, MyPower notes and resale value guarantees stood alone through
// the 2019 10-K; from 2020 they're in prepaid expenses, other assets,
// accrued liabilities and other long-term liabilities, and the 2020
// filings restate 2019's year-end so. A sheet says what its filing
// said; the folded_* methods give the later presentation for any.
restricted_cash?                                ^Restricted cash$@1/2 || ^Restricted cash$ if ^Restricted cash, net of current portion$
mypower_customer_notes_receivable_net_of_current_portion?  LongTermAccountsNotesAndLoansReceivableNetNoncurrent
restricted_cash_net_of_current_portion?         ^Restricted cash, net of current portion$ || ^Restricted cash$@2/2 || ^Restricted cash$@1/1
resale_value_guarantees?                        ^Resale value guarantees, current portion$ || ^Resale value guarantees$@1/2 || ^Resale value guarantees$ if ^Resale value guarantees, (net of|less) current portion$ || ^Resale value guarantees$ if ^Resale value guarantee$
resale_value_guarantees_net_of_current_portion? ^Resale value guarantees, (net of|less) current portion$ || ^Resale value guarantees$@2/2 || ^Resale value guarantee$@1/1

// Lines of some years only (None in the others). Liabilities: the
// warrants' liability (the convertible preferred's in 2010, the common's
// to 2013, us-gaap's DerivativeLiabilitiesNoncurrent), SolarCity's
// solar bonds and notes to related parties (2016-2018,
// NotesPayableRelatedParties*).
warrant_liability?                              ^(Common|Convertible preferred) stock warrant liability$
current_portion_of_solar_bonds_and_notes_to_related_parties?  ^Current portion of (solar bonds( and promissory notes)?|promissory notes) issued to related parties$
solar_bonds_to_related_parties_net_of_current_portion?        ^Solar bonds issued to related parties, net of current portion$
convertible_senior_notes_to_related_parties?    ^Convertible senior notes issued to related parties$
// Between liabilities and equity (temporary equity): convertible notes
// redeemable for cash (2013-2019, TemporaryEquityCarryingAmount...),
// the redeemable noncontrolling interests (2016 on,
// RedeemableNoncontrollingInterestEquityCarryingAmount), and before
// the IPO the convertible preferred stock (2010,
// TemporaryEquityCarryingAmountAttributableToParent).
convertible_senior_notes_in_temporary_equity?   ^(Convertible senior notes \(Notes? \d+\)|[\d.]+% convertible senior notes due \d{4} \(\d{4} Notes\))$
convertible_preferred_stock?                    ^Total convertible preferred stock$
redeemable_noncontrolling_interests?            RedeemableNoncontrollingInterestEquityCarryingAmount
// In equity, beside the stockholders' (2016 on, MinorityInterest).
noncontrolling_interests?                       MinorityInterest
