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
to      ^Net income$
has     ^Cost of revenue$
scale   auto

revenue                                  ^Revenue$
cost_of_revenue                          ^Cost of revenue$
research_and_development                 ^Research and development$
sales_general_and_administrative         ^Sales, general and administrative$
interest_income                          ^Interest income$
interest_expense                         ^Interest expense$
other_income_net                         ^Other, net$ || ^Other income \(expense\), net$ || ^Other income, net$
income_tax_expense                       ^Income tax expense( \(benefit\))?$
acquisition_termination_cost?            ^Acquisition termination cost$
