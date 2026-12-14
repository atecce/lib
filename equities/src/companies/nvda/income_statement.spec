# NVIDIA's condensed consolidated statement of income as lib's
# companies::nvda::IncomeStatement, each line as filed: its interest and
# other income stood on lines of their own through fiscal 2025, and are one
# line ("Other income, net") since.
struct  IncomeStatement
fn      income_statements
period  p
flow    quarter
const   ticker: crate::Ticker::new("NVDA")
from    ^Revenue$
to      ^Net (income|loss|income \(loss\))$
has     ^Cost of revenue$
scale   auto

revenue                                  ^Revenue$
cost_of_revenue                          ^Cost of revenue$ + ^Cost of revenue related to stock option exchange$
research_and_development                 ^Research and development$
sales_general_and_administrative         ^Sales, general and administrative$
interest_income?                          ^Interest income$
interest_expense?                         ^Interest expense$ !negative
other_income_net                         ^Other, net$ || ^Other income \(expense\), net$ || ^Other income, net$ || ^Interest and other income, net$ || ^Other (expense|income \(expense\)|expense, net)$
other_non_operating_charges?             ^Convertible debenture redemption expense$
income_tax_expense?                       ^Income tax expense( \(benefit\))?$
acquisition_termination_cost?            ^Acquisition termination cost$
other_operating_charges?                 ^(Restructuring and other charges|Restructuring charges( and other)?|Amortization of goodwill|Acquisition related charges|Discontinued use of property|Settlement costs|Stock option exchange|In-process research and development|Legal settlement)$
cumulative_effect_of_accounting_change?  ^Cumulative effect of change in accounting principle.*$
