# Tesla's consolidated statement of operations as lib's
# companies::tsla::IncomeStatement, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl, each line as filed, from its first
# 10-Q (2010). A revenue line and its cost share a label: the first match
# is the revenue, the last the cost. Before 2017 its automotive lines are
# "Automotive sales" (to 2014) or "Automotive" (2015-2016), and its last
# line "Net loss".
struct  IncomeStatement
define  yes
fn      income_statements
period  period
flow    quarter
from    ^Automotive( sales)?$
to      ^Net (income|loss|income \(loss\)|\(loss\) income)( (attributable|used in computing).*common stockholders.*)?$
scale   auto

automotive_sales_revenue                        ^Automotive sales$@1 || ^Automotive$@1
automotive_regulatory_credits?                   ^Automotive regulatory credits$
automotive_leasing_revenue?                      ^Automotive leasing$@1

energy_generation_and_storage_revenue?           ^Energy generation and storage( segment revenue)?$@1
services_and_other_revenue?                      ^Services and other$@1

automotive_sales_cost_of_revenue                ^Automotive sales$@-1 || ^Automotive$@-1
automotive_leasing_cost_of_revenue?              ^Automotive leasing$@-1

energy_generation_and_storage_cost_of_revenue?   ^Energy generation and storage( segment)?$@-1
services_and_other_cost_of_revenue?              ^Services and other$@-1

research_and_development                        ResearchAndDevelopment
selling_general_and_administrative              SalesGeneralAndAdministrative
restructuring_and_other?                         RestructuringAndOther

interest_income                                 InterestIncome
interest_expense                                InterestExpense
other_expense_income_net                        OtherIncomeNet

provision_for_income_taxes?                      IncomeTaxExpense
/// Net income of minority holders in subsidiaries (and redeemable
/// ones), which the parent's net income excludes.
net_income_attributable_to_noncontrolling_interests?  ^Net (income|loss|income \(loss\)) attributable to noncontrolling interests.*$

/// Development services, 2010-2014: the powertrains and battery packs
/// Tesla developed for Daimler and Toyota, their revenue and its cost
/// (None after).
development_services_revenue?                   ^Development services$@1/2
development_services_cost_of_revenue?           ^Development services$@2/2
