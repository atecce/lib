# JPMorgan Chase's consolidated statement of income as lib's
# companies::jpm::IncomeStatement, each line as filed: the quarter's (a
# 10-K's year). Its revenue is noninterest revenue (fees, trading, card
# income) and net interest income; footnote marks ("(a)") come and go.
/// Its consolidated statement of income over a period (a 10-Q's quarter,
/// a 10-K's year). Asset management fees were one line with commissions
/// to 2022, two since.
struct  IncomeStatement
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      income_statements
period  p
flow    quarter
from    ^Investment banking fees$
to      ^Net income$
has     ^Net interest income$
has     ^Interest expense$
has     ^Occupancy expense$
has     ^Income before income tax expense$
scale   auto

investment_banking_fees                  ^Investment banking fees$
principal_transactions                   ^Principal transactions$
lending_and_deposit_related_fees         ^Lending- and deposit-related fees(\([a-z]\))?$
asset_management_administration_and_commissions?  ^Asset management, administration and commissions(\([a-z]\))?$
asset_management_fees?                   ^Asset management fees$
commissions_and_other_fees?              ^Commissions and other fees$
/// Gains, or losses (negative), on its investment securities.
investment_securities_gains              ^Investment securities (gains|losses|gains/\(losses\))$ || ^Securities (gains|losses|gains/\(losses\))(\([a-z]\))?$
mortgage_fees_and_related_income         ^Mortgage fees and related income$
card_income                              ^Card income(\([a-z]\))?$
other_income                             ^Other income(\([a-z]\))?$
noninterest_revenue                      ^Noninterest revenue$
interest_income                          ^Interest income$
interest_expense                         ^Interest expense$
net_interest_income                      ^Net interest income$
total_net_revenue                        ^Total net revenue$
provision_for_credit_losses              ^Provision for credit losses$
compensation_expense                     ^Compensation expense$
occupancy_expense                        ^Occupancy expense$
technology_communications_and_equipment  ^Technology, communications and equipment expense$
professional_and_outside_services        ^Professional and outside services$
marketing                                ^Marketing(\([a-z]\))?$
other_expense                            ^Other expense$
total_noninterest_expense                ^Total noninterest expense$
income_before_income_tax_expense         ^Income before income tax expense$
income_tax_expense                       ^Income tax expense(\([a-z]\))?$
net_income                               ^Net income$
