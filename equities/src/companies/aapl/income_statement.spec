# Apple's consolidated statement of operations as lib's
# companies::aapl::IncomeStatement: its net sales and cost of sales in
# total (the filings split them into products and services).
struct  IncomeStatement
fn      income_statements
period  p
flow    quarter
from    ^(Products|Net sales)$
to      ^Net income$
has     ^(Total net sales|Net sales)$
scale   auto

net_sales                                ^Total net sales$ || ^Net sales$@1
cost_of_sales                            ^Total cost of sales$ || ^Cost of sales.*$@1
research_and_development                 ^Research and development.*$
selling_general_and_administrative       ^Selling, general,? and administrative.*$
other_income_expense_net                 ^Other income/\(expense\), net$ || ^Other income and expense$ || ^Interest and other income, net$
provision_for_income_taxes               ^Provision for income taxes$
restructuring_costs?                     ^Restructuring costs$
gains_on_non_current_investments?        ^Gains( \(losses\))? on non-current investments, net$
