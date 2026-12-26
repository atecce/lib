# Berkshire Hathaway's consolidated balance sheet's assets as lib's
# companies::brk::AssetsAsFiled, each line as filed, at the period's end: its
# Insurance and Other section (its float's investments, its operating
# businesses' assets), then its Railroad, Utilities and Energy section,
# each with its unlabelled "Total"; then all of them ("Total assets" from
# late 2024, unlabelled before). The labels both sections share by place
# ("@1", "@-1").
/// Its balance sheet's assets at a day, as filed.
struct  AssetsAsFiled
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      assets
from    ^Cash and cash equivalents\*?$
to      ^(Total assets|Total)$
has     ^Equipment held for lease$
scale   auto

cash_and_cash_equivalents                ^Cash and cash equivalents\*?$@1
treasury_bills                           ^Short-term investments in U\.S\. Treasury Bills\**$
fixed_maturity_securities                ^Investments in fixed maturity securities$
equity_securities                        ^Investments in equity securities$
equity_method_investments                ^Equity method investments$
loans_and_finance_receivables            ^Loans and finance receivables$
other_receivables                        ^Other receivables$
inventories                              ^Inventories$
property_plant_and_equipment             ^Property, plant and equipment$@1
equipment_held_for_lease                 ^Equipment held for lease$
goodwill                                 ^Goodwill$@1
other_intangible_assets                  ^Other intangible assets$
deferred_charges_retroactive_reinsurance ^Deferred charges( under|\s*-)? retroactive reinsurance( contracts)?$
other                                    ^Other$@1
insurance_and_other                      ^Total$@1
railroad_utilities_and_energy_cash       ^Cash and cash equivalents\*?$@-1
railroad_utilities_and_energy_receivables  ^Receivables$
railroad_utilities_and_energy_property   ^Property, plant and equipment$@-1
railroad_utilities_and_energy_goodwill   ^Goodwill$@-1
regulatory_assets                        ^Regulatory assets$
railroad_utilities_and_energy_other      ^Other$@-1
railroad_utilities_and_energy            ^Total$@2
total_assets                             ^Total assets$ || ^Total$@-1
