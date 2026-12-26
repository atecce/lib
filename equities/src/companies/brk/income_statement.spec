# Berkshire Hathaway's consolidated statement of earnings as lib's
# companies::brk::IncomeStatementAsFiled, each line as filed: the quarter's (a
# 10-K's year). Revenues and costs each in two sections, Insurance and
# Other, and Railroad, Utilities and Energy, each with an unlabelled
# "Total": the revenues' the first two, the costs' the last two (a fifth,
# between them, where the 2020 10-K totals its gains). Its labels' "(loss)"
# comes and goes with the sign; "Freight rail" became "Railroad", "Energy"
# "Utility and energy", then "Utilities and energy".
/// Its statement of earnings over a period (a 10-Q's quarter, a 10-K's
/// year), each line as filed, its segments' totals among them.
struct  IncomeStatementAsFiled
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      income_statements
period  p
flow    quarter
from    ^Insurance premiums earned$
to      ^Net earnings( \(loss\))? attributable to Berkshire( Hathaway)? shareholders$
has     ^Total costs and expenses$
scale   auto

insurance_premiums_earned                ^Insurance premiums earned$
sales_and_service_revenues               ^Sales and service revenues$
leasing_revenues                         ^Leasing revenues$
interest_dividend_and_other_investment_income  ^Interest, dividend and other investment income$
insurance_and_other_revenues             ^Total$@1
railroad_revenues                        ^(Freight rail|Railroad) transportation revenues$
utilities_and_energy_revenues            ^(Energy|Utility and energy|Utilities and energy) operating revenues$
service_revenues_and_other_income        ^Service revenues and other income$
railroad_utilities_and_energy_revenues   ^Total$@2
total_revenues                           ^Total revenues$
investment_gains                         ^Investment gains \(losses\)$ || ^Investment and derivative contract gains( \(losses\)|/losses)?:?$
/// Apart to 2019; investment gains' since.
derivative_gains?                        ^Derivative contract gains \(losses\)$
insurance_losses                         ^Insurance losses and loss adjustment expenses$
life_annuity_and_health_benefits         ^Life, annuity and health (insurance )?benefits$
insurance_underwriting_expenses          ^Insurance underwriting expenses$
cost_of_sales_and_services               ^Cost of sales and services$
cost_of_leasing                          ^Cost of leasing$
selling_general_and_administrative       ^Selling, general and administrative expenses$
insurance_and_other_interest_expense     ^Interest expense$@1
insurance_and_other_costs                ^Total$@-2
railroad_expenses                        ^(Freight rail|Railroad) transportation expenses$
utilities_and_energy_costs               ^Utilit(y|ies) and energy cost of sales and other expenses$
other_expenses                           ^Other expenses$
railroad_utilities_and_energy_interest_expense  ^Interest expense$@-1
railroad_utilities_and_energy_costs      ^Total$@-1
total_costs_and_expenses                 ^Total costs and expenses$
goodwill_and_intangible_impairments?     ^Goodwill and intangible asset impairments$
earnings_before_taxes_and_equity_method  ^Earnings( \(loss\))? before income taxes and equity method earnings( \(losses\))?$
equity_method_earnings                   ^Equity method earnings( \(loss(es)?\))?$
earnings_before_income_taxes             ^Earnings( \(loss\))? before income taxes$
income_tax_expense                       ^Income tax expense( \(benefit\))?$
net_earnings                             ^Net earnings( \(loss\))?$
noncontrolling_interests                 ^Earnings( \(loss\))? attributable to noncontrolling interests$
net_earnings_attributable_to_shareholders  ^Net earnings( \(loss\))? attributable to Berkshire( Hathaway)? shareholders$
