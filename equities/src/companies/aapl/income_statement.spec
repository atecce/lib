# Apple's consolidated statement of operations as lib's
# companies::aapl::IncomeStatement: its net sales and cost of sales in
# total (the filings split them into products and services), from 2001.
# Late 2005's labels note their stock-based compensation in parentheses;
# 2001-02's have special charges (purchased in-process R&D, restructuring,
# an executive's bonus), "Interest and other income (expense), net" beside
# investment gains under a total of them (the total not read: the gains
# are their own line), taxes "Provision for (benefit from)", and an
# accounting change's cumulative effect before net income (loss); the
# provision for taxes, "(benefit from)" or "(benefit)", as its sign was.
struct  IncomeStatement
fn      income_statements
period  p
flow    quarter
from    ^(Products|Net sales)$
to      ^Net (income|loss|income \(loss\))$
has     ^(Total net sales|Net sales)$
# The statement, not a 10-K's selected financial data, which runs from net
# sales to net income too.
has     ^Research and development\b
has     ^Provision (\(benefit\) )?for (\(benefit from\) )?income taxes$
# Not a 10-K's quarterly data, nor a restatement's as-reported columns.
noheader \bQuarter\b
noheader \bAdjustments\b
scale   auto

net_sales                                Revenue || Revenue@1
cost_of_sales                            CostOfRevenue || CostOfRevenue@1 || ^Cost of sales\b.*$
research_and_development                 ResearchAndDevelopment || ^Research and development\b.*$
selling_general_and_administrative       SalesGeneralAndAdministrative || ^Selling, general,? and administrative\b.*$
other_income_expense_net                 ^Interest and other income( \(expense\))?, net$ || TotalOtherIncomeNet || ^Other income and expense$
provision_for_income_taxes               IncomeTaxExpense || ^Provision (\(benefit\) )?for (\(benefit from\) )?income taxes$
restructuring_costs?                     ^Restructuring costs$
gains_on_non_current_investments?        ^Gains?( \(losses\))? on (sales of )?non-current investments(, net)?$
# Net income as printed: what gives an accounting change's effect its sign
# (fiscal 2003's loss is printed "2").
filed_net_income?                        ^Net (income|loss|income \(loss\))$
purchased_in_process_research_and_development?  ^(Purchased )?[Ii]n-process research and development$
executive_bonus?                         ^Executive bonus$
unrealized_loss_on_convertible_securities?  ^Un?r?ealized loss on convertible securities$
cumulative_effect_of_accounting_change?  ^Cumulative effects? of accounting changes?\b.*$
