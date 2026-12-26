# Goldman Sachs's consolidated statement of earnings as lib's
# companies::gs::IncomeStatement, each line as filed: the quarter's.
/// The consolidated statement of earnings: revenues by business, then net
/// interest income, then expenses by kind.
struct  IncomeStatement
define  yes
fn      income_statements
period  p
flow    quarter
from    ^(Revenues )?Investment banking$
to      ^Diluted$
has     ^Market making$
scale   auto

investment_banking                ^(Revenues )?Investment banking$
investment_management             ^Investment management$
commissions_and_fees              ^Commissions and fees$
market_making                     ^Market making$
other_principal_transactions      ^Other principal transactions$
interest_income                   InterestIncome
interest_expense                  InterestExpense
provision_for_credit_losses       ^Provision for credit losses$

compensation_and_benefits         ^Compensation and benefits$
/// The U.K. bank payroll tax on 2009 bonuses (2010 alone).
uk_bank_payroll_tax?              ^U\.K\. bank payroll tax$
transaction_based                 ^(Transaction based|Brokerage, clearing, exchange and distribution fees)$
market_development                ^Market development$
communications_and_technology     ^Communications and technology$
depreciation_and_amortization     ^Depreciation and amortization$
occupancy                         ^Occupancy$
professional_fees                 ^Professional fees$
other_expenses                    ^Other expenses$
/// Its reinsurance business's reserves (to 2013).
insurance_reserves?               ^Insurance reserves$

provision_for_taxes               IncomeTaxExpense
preferred_stock_dividends         ^Preferred stock dividends$
diluted_average_common_shares     ^Diluted$@-1
