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

net_sales                                Revenue || Revenue@1
cost_of_sales                            CostOfRevenue || CostOfRevenue@1
research_and_development                 ResearchAndDevelopment
selling_general_and_administrative       SalesGeneralAndAdministrative
other_income_expense_net                 TotalOtherIncomeNet
provision_for_income_taxes               IncomeTaxExpense
restructuring_costs?                     ^Restructuring costs$
gains_on_non_current_investments?        ^Gains( \(losses\))? on non-current investments, net$
