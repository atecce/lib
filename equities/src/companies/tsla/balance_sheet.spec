# Tesla's consolidated balance sheet as lib's companies::tsla::BalanceSheet,
# read from a 10-Q's or 10-K's text by perl/statement.pl, each line as
# filed: the lines Tesla showed apart through 2019 are Options.
struct  BalanceSheet
fn      balance_sheets
from    ^Cash and cash equivalents$
to      ^Total liabilities and equity$
scale   auto

cash_and_cash_equivalents                       ^Cash and cash equivalents$
marketable_securities                           ^Short-term (investments|marketable securities)$
accounts_receivable_net                         ^Accounts receivable, net$
inventories                                     ^Inventor(y|ies)$
prepaid_expenses_and_other_current_assets       ^Prepaid expenses and other current assets$
operating_lease_vehicles_net                    ^Operating lease vehicles, net$
solar_energy_systems_net                        ^Solar energy systems,( leased and to be leased,)? net$
property_and_equipment_net                      ^Property, plant and equipment, net$
operating_lease_assets                          ^Operating lease right-of-use assets$
digital_assets                                  ^Digital assets(, net)?$
intangible_assets_net                           ^Intangible assets, net$
goodwill                                        ^Goodwill$
deferred_income_tax_assets                      ^Deferred tax assets$
other_assets                                    ^Other (non-current )?assets$
accounts_payable                                ^Accounts payable$
accrued_and_other_current_liabilities           ^Accrued liabilities and other$
deferred_revenue                                ^Deferred revenue$
customer_deposits                               ^Customer deposits$
current_portion_of_debt_and_finance_leases      ^Current portion of (long-term )?debt and (finance|capital) leases$
debt_and_finance_leases_net_of_current_portion  ^(Long-term )?[Dd]ebt and (finance|capital) leases, net of current portion$
deferred_revenue_net_of_current_portion         ^Deferred revenue, net of current portion$
other_long_term_liabilities                     ^Other long-term liabilities$
stockholders_equity                             ^Total stockholders' equity$

# Lines filed apart through 2019, folded in since (Options: None where folded).
restricted_cash?                                ^Restricted cash$
mypower_customer_notes_receivable_net_of_current_portion?  ^MyPower customer notes receivable, net of current portion$
restricted_cash_net_of_current_portion?         ^Restricted cash, net of current portion$
resale_value_guarantees?                        ^Resale value guarantees$
resale_value_guarantees_net_of_current_portion? ^Resale value guarantees, net of current portion$
