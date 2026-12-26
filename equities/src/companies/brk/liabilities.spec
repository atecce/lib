# Berkshire Hathaway's consolidated balance sheet's liabilities and equity
# as lib's companies::brk::LiabilitiesAsFiled, each line as filed, at the
# period's end: its Insurance and Other section (its float: unpaid losses,
# unearned premiums, policyholder liabilities; and its operating
# businesses' payables and borrowings), its Railroad, Utilities and Energy
# section, each with its unlabelled "Total"; deferred taxes; its equity.
# The labels both sections share by place ("@1", "@-1"); redeemable
# noncontrolling interests (2023) stand between the liabilities and equity.
/// Its balance sheet's liabilities and equity at a day, as filed.
struct  LiabilitiesAsFiled
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      liabilities_and_equity
from    ^Unpaid losses and loss adjustment expenses$
to      ^(Total liabilities(, redeemable noncontrolling interests)? and shareholders' equity|Total)$
has     ^Total shareholders' equity$
scale   auto

unpaid_losses                            ^Unpaid losses and loss adjustment expenses$
unpaid_losses_retroactive_reinsurance?   ^Unpaid losses and loss adjustment expenses( under|\s*-)? retroactive reinsurance( contracts)?$
unearned_premiums                        ^Unearned (insurance )?premiums$
life_annuity_and_health_benefits         ^Life, annuity and health insurance benefits$
other_policyholder_liabilities           ^Other (insurance )?policyholder liabilities$
treasury_bills_payable?                  ^Payable for purchases? of (short-term investments in )?U\.S\. Treasury Bills$
accounts_payable_and_other_liabilities   ^Accounts payable, accruals and other liabilities$@1
derivative_contract_liabilities?         ^Derivative contract liabilities$
aircraft_repurchase_and_unearned_lease_revenues  ^Aircraft repurchase liabilities and unearned lease revenues$
notes_payable_and_other_borrowings       ^Notes payable and other borrowings$@1
insurance_and_other                      ^Total$@1
railroad_utilities_and_energy_payables   ^Accounts payable, accruals and other liabilities$@-1
regulatory_liabilities                   ^Regulatory liabilities$
railroad_utilities_and_energy_borrowings ^Notes payable and other borrowings$@-1
railroad_utilities_and_energy            ^Total$@2
income_taxes_principally_deferred        ^Income taxes, principally deferred$
total_liabilities                        ^Total liabilities$
redeemable_noncontrolling_interests?     ^Redeemable noncontrolling interests$
common_stock                             ^Common stock( at par value)?$
capital_in_excess_of_par                 ^Capital in excess of par value$
accumulated_other_comprehensive_income   ^Accumulated other comprehensive income$
retained_earnings                        ^Retained earnings$
treasury_stock                           ^Treasury stock, at cost$
shareholders_equity                      ^Berkshire( Hathaway)? shareholders' equity$
noncontrolling_interests                 ^Noncontrolling interests$
total_shareholders_equity                ^Total shareholders' equity$
total_liabilities_and_equity             ^Total liabilities(, redeemable noncontrolling interests)? and shareholders' equity$ || ^Total$@-1
