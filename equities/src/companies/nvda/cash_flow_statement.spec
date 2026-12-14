# NVIDIA's condensed consolidated statement of cash flows as lib's
# companies::nvda::CashFlowStatement: the year to date, each line as filed,
# from 2002. A line's wordings over the years are one field's alternatives;
# the lines of some years only are Options. Each statement's lines, from
# its opening cash, come to the cash it prints at its end (a test).
struct  CashFlowStatement
fn      cash_flow_statements
period  p
flow    ytd
const   ticker: crate::Ticker::new("NVDA")
from    ^Cash flows from operating activities:?$
to      ^(Cash(,)? (and )?cash equivalents(, and restricted cash)? at end of (the )?(period|year)|Cash paid for income taxes, net)$
scale   auto

net_income                               ^Net ([Ii]ncome|[Ll]oss|income \(loss\))$
stock_based_compensation_expense         ^Stock[- ]based compensation( expense)?( related to employees)?$
depreciation_and_amoritization           ^Depreciation and amortization$
deferred_income_taxes?                    ^Deferred income taxes$
gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net?  ^((\(Gains\) losses|Losses \(gains\)|Gains|Losses) (on|from) (non-marketable equity securities and publicly-held )?equity securities, net|(\(Gains\) losses|Losses \(gains\)|Losses) on investments in non-affiliat.*|Realized and unrealized \(gains\) losses on investments in non-affiliat.*|Gains on investments in non-affiliated entities and publicly-held equity.*)$
other?                                    ^Others?$@1
accounts_receivable                      ^Accounts receivable$
inventories                              ^Inventor(y|ies)$
prepaid_expenses_and_other_assets        ^Prepaid expenses and other (current )?assets$ + ^Deposits and other assets$ + ^Other assets$ + ^Prepaid income taxes$
accounts_payable                         ^Accounts payable$
accrued_and_other_current_liabilities    ^Accrued (and other current liabilities|liabilities( and other( current| long-term)? liabilities)?)$ + ^Deferred revenue$ + ^Microsoft advance / deferred revenue$ + ^Customer advance( / deferred revenue)?$ + ^Accrued payroll taxes related to common stock issued in exchange for.*$
other_long_term_liabilities?              ^Other long-term liabilities$
proceeds_from_maturities_of_marketable_securities  ^(Proceeds from (sales and )?maturities of (marketable( debt)?|debt) securities|Sales and maturities of marketable securities|Maturities of marketable securities)$
proceeds_from_sales_of_marketable_securities?  ^Proceeds from (the )?sales? of marketable( debt)? securities$
proceeds_from_sales_of_non_marketable_equity_securities?  ^Proceeds from (sales of (non-marketable )?(equity )?securities|sales of investments in non-affiliated entities|sale of investment in non-affiliates)$
purchases_of_marketable_securities       ^Purchases? of (marketable( debt( and equity)?)?|debt) securities$
purchases_related_to_property_and_equipment_and_intangible_assets  ^(Purchases related to property and equipment and intangible assets|Purchases? of property(,| and) equipment( and (intangible assets|intellectual property))?)$
purchases_of_non_marketable_equity_securities?  ^(Purchases of (non-marketable )?(equity )?securities|Purchases of investments? in non-affiliat(es|ed entities)|Investments? in non\s*-?\s*affiliat(es|ed entities)( and other, net)?|Investments and other, net)$
acquisitions_net_of_cash_acquired?        ^(Acquisitions?(, net of cash acquired( and other)?| of business(es)?(, net of cash( and cash equivalents| acquired)?)?)|Business acquisition|Purchase of certain assets from various businesses|Groq, Inc\.)$
proceeds_related_to_employee_stock_plans  ^(Proceeds related to employee stock plans|Proceeds from issuance of common stock under employee stock plans|Common stock issued under employee stock plans|Net proceeds \(payments\) related to employee stock plans)$
payments_related_to_repurchases_of_common_stock?  ^(Payments related to repurchases of common stock|Payments for (stock )?repurchases( of common stock)?|Stock repurchases?|Repurchase of common stock|Retirement of common stock)$
payments_related_to_employee_stock_plan_taxes?  ^Payments related to (employee stock plan|tax on restricted stock units)( taxes)?$
dividends_paid?                           ^Dividends? paid$
principal_payments_on_property_and_equipment_and_intangible_assets?  ^(Principal payments on property and equipment( and intangible assets?)?|Payments under capital lease(s| obligations)|Principal payments on capital leases)$
repayment_of_debt?                        ^(Repayment of (debt|[Cc]onvertible [Nn]otes|convertible debt)|Redemption of convertible debenture|Payment of notes payable assumed from acquisition)$
cash_and_cash_equivalents_at_beginning_of_period  ^Cash(,)? (and )?cash equivalents(, and restricted cash)? at beginning of (the )?(period|year)$
cash_paid_for_income_taxes_net?           ^Cash paid for income taxes, net$
filed_cash_end_of_period                 ^Cash(,)? (and )?cash equivalents(, and restricted cash)? at end of (the )?(period|year)$
other_non_cash_items?                    ^(Bad debt expense( \((benefit|recovery)\))?|Allowance for doubtful accounts|In-process research and development( expenses)?|Amortization of (debt discount|deferred compensation)|Loss on early debt conversions|(Net gain|Gain) on sale (and disposal )?of long-lived assets and investments|Net loss \(gain\) on sale and disposal of long-lived assets and investments|Non-cash realized gain on investment exchange|Impairment charge on investments|Write-off of convertible debenture issuance costs|Cumulative effect of change in accounting principle(, net of tax)?|Losses from derivatives, net|Restructuring and other charges|Acquisition termination cost|Stock-based compensation expense related to stock option purchase|Issuance of common stock in exchange for stock options)$
tax_benefits_from_stock_based_compensation?  ^Tax benefits? (\(deficit\) )?from (stock[- ]based compensation|employee stock plans|stock options)$ + ^Excess tax benefits from stock-based compensation$@1/2
changes_in_restricted_cash?              ^(Release of restricted cash|Deposit and release of restricted cash)$
proceeds_from_sales_of_long_lived_assets_and_investments?  ^Proceeds from sale of long-lived assets and investments$
payments_under_patent_licensing_arrangement?  ^Payments under patent licensing arrangement$
reimbursement_of_headquarters_building_costs?  ^Reimbursement of headquarters building development costs from banks$
proceeds_from_issuance_of_debt?          ^(Issuance of debt, net of issuance costs|Proceeds related to issuance of debt, net of costs|Proceeds from issuance of (convertible )?notes, net|Proceeds from issuance of debt|Convertible debenture-net of issuance costs)$
payments_for_debt_issuance_costs?        ^Payments for debt issuance costs$
payments_related_to_stock_option_purchase?  ^Payments related to stock option purchase$
proceeds_from_sale_of_common_stock_warrants?  ^Proceeds from the sale of common stock warrants$
proceeds_from_sale_of_common_stock?      ^Sale of common stock under public offering, net of issuance costs$
lease_financing?                         ^(Sale lease back financing|Lease financing)$
excess_tax_benefits_from_stock_based_compensation?  ^Excess tax benefits from stock-based compensation$@-1
other_financing?                         ^Others?$@2/2 || ^Others?$@3/3
other_investing?                         ^Others?$@2/3
purchases_of_convertible_note_hedges?    ^Purchase of convertible note hedges$
