# NVIDIA's condensed consolidated statement of cash flows as lib's
# companies::nvda::CashFlowStatement: the year to date, each line as filed.
struct  CashFlowStatement
fn      cash_flow_statements
period  p
flow    ytd
const   ticker: crate::Ticker::new("NVDA")
from    ^Cash flows from operating activities:?$
to      ^(Cash and cash equivalents at end of period|Cash paid for income taxes, net)$
scale   auto

net_income                               ^Net (income|loss|income \(loss\))$
stock_based_compensation_expense         ^Stock-based compensation expense$
depreciation_and_amoritization           ^Depreciation and amortization$
deferred_income_taxes                    ^Deferred income taxes$
gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net  ^(\(Gains\) losses|Gains|Losses) (on|from) (non-marketable equity securities and publicly-held )?equity securities, net$
other                                    ^Other$@1
accounts_receivable                      ^Accounts receivable$
inventories                              ^Inventories$
prepaid_expenses_and_other_assets        ^Prepaid expenses and other assets$
accounts_payable                         ^Accounts payable$
accrued_and_other_current_liabilities    ^Accrued and other current liabilities$
other_long_term_liabilities              ^Other long-term liabilities$
proceeds_from_maturities_of_marketable_securities  ^Proceeds from (sales and )?maturities of (marketable|debt) securities$
proceeds_from_sales_of_marketable_securities  ^Proceeds from sales of marketable securities$
proceeds_from_sales_of_non_marketable_equity_securities  ^Proceeds from sales of (non-marketable )?equity securities$
purchases_of_marketable_securities       ^Purchases of (marketable|debt) securities$
purchases_related_to_property_and_equipment_and_intangible_assets  ^Purchases related to property and equipment and intangible assets$
purchases_of_non_marketable_equity_securities  ^Purchases of (non-marketable )?equity securities$
acquisitions_net_of_cash_acquired        ^Acquisitions, net of cash acquired( and other)?$
proceeds_related_to_employee_stock_plans  ^Proceeds related to employee stock plans$
payments_related_to_repurchases_of_common_stock  ^Payments related to repurchases of common stock$
payments_related_to_employee_stock_plan_taxes  ^Payments related to (employee stock plan|tax on restricted stock units)( taxes)?$
dividends_paid                           ^Dividends paid$
principal_payments_on_property_and_equipment_and_intangible_assets  ^Principal payments on property and equipment and intangible assets$
repayment_of_debt                        ^Repayment of debt$
cash_and_cash_equivalents_at_beginning_of_period  ^Cash and cash equivalents at beginning of period$
cash_paid_for_income_taxes_net           ^Cash paid for income taxes, net$
