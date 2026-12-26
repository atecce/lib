# NVIDIA's condensed consolidated statement of cash flows as lib's
# companies::nvda::CashFlowStatement: the year to date, each line as filed,
# from 2002. A line's wordings over the years are one field's alternatives;
# the lines of some years only are Options. Each statement's lines, from
# its opening cash, come to the cash it prints at its end (a test).
struct  CashFlowStatement
define  yes
fn      cash_flow_statements
period  p
flow    ytd
const   ticker: crate::Ticker::new("NVDA")
from    ^Cash flows from operating activities:?$
to      ^(Cash(,)? (and )?cash equivalents(, and restricted cash)? at end of (the )?(period|year)|Cash paid for income taxes, net)$
scale   auto

net_income                               NetIncome

stock_based_compensation_expense         StockBasedCompensationExpense
depreciation_and_amoritization           DepreciationAndAmoritization
deferred_income_taxes?                    DeferredIncomeTaxes
gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net?  GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet
other?                                    Other@1

accounts_receivable                      AccountsReceivable
inventories                              ChangeInInventories
prepaid_expenses_and_other_assets        ^Prepaid expenses and other (current )?assets$ + ^Deposits and other assets$ + ^Other assets$ + ^Prepaid income taxes$
accounts_payable                         ChangeInAccountsPayable
accrued_and_other_current_liabilities    ^Accrued (and other current liabilities|liabilities( and other( current| long-term)? liabilities)?)$ + ^Deferred revenue$ + ^Microsoft advance / deferred revenue$ + ^Customer advance( / deferred revenue)?$ + ^Accrued payroll taxes related to common stock issued in exchange for.*$
other_long_term_liabilities?              ChangeInOtherLongTermLiabilities

proceeds_from_maturities_of_marketable_securities  ProceedsFromMaturitiesOfMarketableSecurities
proceeds_from_sales_of_marketable_securities?  ProceedsFromSalesOfMarketableSecurities
proceeds_from_sales_of_non_marketable_equity_securities?  ProceedsFromSalesOfNonMarketableEquitySecurities || ^Proceeds from sales of (equity )?securities$
purchases_of_marketable_securities       PurchasesOfMarketableSecurities
purchases_related_to_property_and_equipment_and_intangible_assets  PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets
purchases_of_non_marketable_equity_securities?  PurchasesOfNonMarketableEquitySecurities || ^(Purchases of (equity )?securities|Investments and other, net)$
acquisitions_net_of_cash_acquired?        AcquisitionsNetOfCashAcquired

proceeds_related_to_employee_stock_plans  ProceedsRelatedToEmployeeStockPlans
payments_related_to_repurchases_of_common_stock?  PaymentsRelatedToRepurchasesOfCommonStock
payments_related_to_employee_stock_plan_taxes?  PaymentsRelatedToEmployeeStockPlanTaxes
dividends_paid?                           DividendsPaid
principal_payments_on_property_and_equipment_and_intangible_assets?  PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets
repayment_of_debt?                        RepaymentOfDebt

cash_and_cash_equivalents_at_beginning_of_period  ^Cash(,)? (and )?cash equivalents(, and restricted cash)? at beginning of (the )?(period|year)$

cash_paid_for_income_taxes_net?           ^Cash paid for income taxes, net$
/// Cash at the period's end as the statement prints it.
filed_cash_end_of_period                 ^Cash(,)? (and )?cash equivalents(, and restricted cash)? at end of (the )?(period|year)$

// Lines of some years only, each in its section (None in the others).
// Operating: a year's lesser non-cash lines (bad debts, in-process
// R&D, debt discounts' amortization, gains and losses on disposals
// and investments, impairments, restructuring, the Arm acquisition's
// termination cost...); the tax benefits of stock compensation
// (2002-2016).
other_non_cash_items?                    ^(Bad debt expense( \((benefit|recovery)\))?|Allowance for doubtful accounts|In-process research and development( expenses)?|Amortization of (debt discount|deferred compensation)|Loss on early debt conversions|(Net gain|Gain) on sale (and disposal )?of long-lived assets and investments|Net loss \(gain\) on sale and disposal of long-lived assets and investments|Non-cash realized gain on investment exchange|Impairment charge on investments|Write-off of convertible debenture issuance costs|Cumulative effect of change in accounting principle(, net of tax)?|Losses from derivatives, net|Restructuring and other charges|Acquisition termination cost|Stock-based compensation expense related to stock option purchase|Issuance of common stock in exchange for stock options)$
tax_benefits_from_stock_based_compensation?  ^Tax benefits? (\(deficit\) )?from (stock[- ]based compensation|employee stock plans|stock options)$ + ^Excess tax benefits from stock-based compensation$@1/2
// Investing: restricted cash deposited and released (2002); long-lived
// assets and investments sold (2014-2018); payments under a patent
// licensing arrangement (2008-2011); the headquarters' development
// costs the banks reimbursed (2016).
changes_in_restricted_cash?              ^(Release of restricted cash|Deposit and release of restricted cash)$
proceeds_from_sales_of_long_lived_assets_and_investments?  ^Proceeds from sale of long-lived assets and investments$
payments_under_patent_licensing_arrangement?  ^Payments under patent licensing arrangement$
reimbursement_of_headquarters_building_costs?  ^Reimbursement of headquarters building development costs from banks$
// Financing: debt issued and its costs; stock options bought back
// (2009); warrants sold (2014); common stock sold (2002); lease
// financings (2002-2003); stock compensation's excess tax benefits
// (2006-2013).
proceeds_from_issuance_of_debt?          ^(Issuance of debt, net of issuance costs|Proceeds related to issuance of debt, net of costs|Proceeds from issuance of (convertible )?notes, net|Proceeds from issuance of debt|Convertible debenture-net of issuance costs)$
payments_for_debt_issuance_costs?        ^Payments for debt issuance costs$
payments_related_to_stock_option_purchase?  ^Payments related to stock option purchase$
proceeds_from_sale_of_common_stock_warrants?  ^Proceeds from the sale of common stock warrants$
proceeds_from_sale_of_common_stock?      ^Sale of common stock under public offering, net of issuance costs$
lease_financing?                         ^(Sale lease back financing|Lease financing)$
excess_tax_benefits_from_stock_based_compensation?  ^Excess tax benefits from stock-based compensation$@-1
// And financing's own "Other" line, the second "Other" in a statement
// (the first is operating's); convertible note hedges bought (2014).
other_financing?                         ^Others?$@2/2 || ^Others?$@3/3
/// Investing's own "Other" line, where all three sections have one.
other_investing?                         ^Others?$@2/3
purchases_of_convertible_note_hedges?    ^Purchase of convertible note hedges$
