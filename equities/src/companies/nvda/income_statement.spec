# NVIDIA's condensed consolidated statement of income as lib's
# companies::nvda::IncomeStatement, each line as filed: its interest and
# other income stood on lines of their own through fiscal 2025, and are one
# line ("Other income, net") since.
struct  IncomeStatement
define  yes
fn      income_statements
period  p
flow    quarter
const   ticker: crate::Ticker::new("NVDA")
from    ^Revenue$
to      ^Net (income|loss|income \(loss\))$
has     ^Cost of revenue$
scale   auto

revenue                                  Revenue
cost_of_revenue                          ^Cost of revenue$ + ^Cost of revenue related to stock option exchange$

research_and_development                 ResearchAndDevelopment
sales_general_and_administrative         SalesGeneralAndAdministrative

interest_income?                          InterestIncome
interest_expense?                         InterestExpense !negative
other_income_net                         ^Other, net$ || ^Other income \(expense\), net$ || ^Other income, net$ || ^Interest and other income, net$ || ^Other (expense|income \(expense\)|expense, net)$
/// A non-operating charge on a line of its own: the convertible
/// debentures' redemption expense (fiscal 2004).
other_non_operating_charges?             ^Convertible debenture redemption expense$

income_tax_expense?                       IncomeTaxExpense

/// An operating expense of one quarter's (None where a filing has no
/// such line): the Arm acquisition's termination cost, in fiscal 2023.
acquisition_termination_cost?            ^Acquisition termination cost$
/// The other one-off operating lines a filing has, added: restructuring,
/// goodwill's amortization (to fiscal 2004), acquisition charges,
/// settlements, in-process R&D, a stock option exchange.
other_operating_charges?                 ^(Restructuring and other charges|Restructuring charges( and other)?|Amortization of goodwill|Acquisition related charges|Discontinued use of property|Settlement costs|Stock option exchange|In-process research and development|Legal settlement)$
/// The cumulative effect of a change in accounting principle, net of
/// tax (fiscal 2007), after income tax.
cumulative_effect_of_accounting_change?  ^Cumulative effect of change in accounting principle.*$
