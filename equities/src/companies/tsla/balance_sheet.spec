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
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities(,| and) (convertible preferred stock and )?(stockholders' )?(equity|deficit)( \(deficit\))?$
scale   auto

cash_and_cash_equivalents                       ^Cash and cash equivalents$
marketable_securities                           ^Short-term (investments|marketable securities)$ || ^Restricted cash and marketable securities$
accounts_receivable_net                         ^Accounts receivable(, net)?$
inventories                                     ^Inventor(y|ies)$
prepaid_expenses_and_other_current_assets       ^Prepaid expenses and other current assets$
operating_lease_vehicles_net                    ^Operating lease vehicles, net$
solar_energy_systems_net                        ^(Solar energy systems,( leased and to be leased,)?|Energy generation and storage systems,) net$
property_and_equipment_net                      ^Property(, plant)? and equipment, net$
operating_lease_assets                          ^Operating lease right-of-use assets$
digital_assets                                  ^Digital assets(, net)?$
intangible_assets_net                           ^Intangible assets, net$
goodwill                                        ^Goodwill$
deferred_income_tax_assets                      ^Deferred tax assets$
other_assets                                    ^Other (non-current )?assets$
accounts_payable                                ^Accounts payable$
accrued_and_other_current_liabilities           ^Accrued liabilities( and other)?$
deferred_revenue                                ^Deferred revenue$@1
customer_deposits                               ^(Customer deposits|Reservation payments)$
current_portion_of_debt_and_finance_leases      ^Current portion of (long-term )?debt and (finance|capital) leases$ || ^Long-term debt and capital leases$@1/2 || ^Capital lease obligations, current portion$ + ^Long-term debt, current portion$ + ^Convertible (debt|senior notes)(, current portion)?$ + ^Convertible senior notes and other debt$@1/1 || ^Capital lease obligations$@1/2 + ^Convertible senior notes and other debt$@1/2
debt_and_finance_leases_net_of_current_portion  ^(Long-term )?[Dd]ebt and (finance|capital) leases, net of current portion$ || ^Long-term debt and capital leases$@2/2 || ^Long-term debt and capital leases$@1/1 || ^Capital lease obligations, less current portion$ + ^Long-term debt(, net)?(, less current portion)?$ + ^Convertible (debt|senior notes( and other debt)?), less current portion$ || ^Capital lease obligations$@2/2 + ^Convertible senior notes and other debt$@2/2
deferred_revenue_net_of_current_portion         ^Deferred revenue, (net of|less) current portion$ || ^Deferred revenue$@2/2
other_long_term_liabilities                     ^Other long-term liabilities$
stockholders_equity                             ^Total stockholders' (equity|deficit)( \(deficit\))?$
restricted_cash?                                ^Restricted cash$@1/2 || ^Restricted cash$ if ^Restricted cash, net of current portion$
mypower_customer_notes_receivable_net_of_current_portion?  ^MyPower customer notes receivable, net of current portion$
restricted_cash_net_of_current_portion?         ^Restricted cash, net of current portion$ || ^Restricted cash$@2/2 || ^Restricted cash$@1/1
resale_value_guarantees?                        ^Resale value guarantees, current portion$ || ^Resale value guarantees$@1/2 || ^Resale value guarantees$ if ^Resale value guarantees, (net of|less) current portion$ || ^Resale value guarantees$ if ^Resale value guarantee$
resale_value_guarantees_net_of_current_portion? ^Resale value guarantees, (net of|less) current portion$ || ^Resale value guarantees$@2/2 || ^Resale value guarantee$@1/1
warrant_liability?                              ^(Common|Convertible preferred) stock warrant liability$
current_portion_of_solar_bonds_and_notes_to_related_parties?  ^Current portion of (solar bonds( and promissory notes)?|promissory notes) issued to related parties$
solar_bonds_to_related_parties_net_of_current_portion?        ^Solar bonds issued to related parties, net of current portion$
convertible_senior_notes_to_related_parties?    ^Convertible senior notes issued to related parties$
convertible_senior_notes_in_temporary_equity?   ^(Convertible senior notes \(Notes? \d+\)|[\d.]+% convertible senior notes due \d{4} \(\d{4} Notes\))$
convertible_preferred_stock?                    ^Total convertible preferred stock$
redeemable_noncontrolling_interests?            ^Redeemable noncontrolling interests in subsidiaries$
noncontrolling_interests?                       ^Noncontrolling interests in subsidiaries$
