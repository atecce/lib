# Goldman Sachs's consolidated statement of cash flows as lib's
# companies::gs::CashFlowStatement: the year to date, each line as filed.
# "Purchases" and the proceeds lines repeat under each kind of investment:
# by their order (available-for-sale, held-to-maturity, other).
/// The consolidated statement of cash flows. A dealer's operating cash flow
/// is mostly the change in its trading book and is not a measure of
/// earnings: in 2025 it was −$45 billion on net earnings of $17 billion.
struct  CashFlowStatement
define  yes
fn      cash_flow_statements
period  p
flow    ytd
from    ^Cash flows from operating activities$
to      ^(Effect of exchange rate changes on cash and cash equivalents|Net (increase|decrease) in cash and cash equivalents)$
scale   auto

net_earnings                                   ^Net earnings$
depreciation_and_amortization                  DepreciationAndAmoritization
deferred_income_taxes?                          ^Deferred income taxes$
share_based_compensation                       StockBasedCompensationExpense
provision_for_credit_losses                    ^Provision for credit losses$
customer_and_other_receivables_and_payables_net  ^Customer and other receivables and payables, net$
collateralized_transactions_net                ^Collateralized transactions.*net$
trading_assets                                 ^Trading assets$
trading_liabilities                            ^Trading liabilities$
loans_held_for_sale_net                        ^Loans held for sale, net$
other_operating_net                            ^Other, net$

purchase_of_property_leasehold_improvements_and_equipment  ^Purchase of property, leasehold improvements and equipment$
proceeds_from_sales_of_property_leasehold_improvements_and_equipment  ^Proceeds from sales of property, leasehold improvements and equipment$
net_cash_received_from_business_dispositions?   ^Net cash .*business (acquisitions or )?dispositions$
available_for_sale_purchases?                   ^Purchases$@1
available_for_sale_proceeds_from_sales?         ^Proceeds from sales$@1
available_for_sale_proceeds_from_paydowns_and_maturities?  ^Proceeds from paydowns and maturities$@1
held_to_maturity_purchases?                     ^Purchases$@2
held_to_maturity_proceeds_from_paydowns_and_maturities?  ^Proceeds from paydowns and maturities$@2
other_investments_purchases?                    ^Purchases$@3
other_investments_proceeds?                     ^Proceeds from sales, paydowns and maturities$
loans_net                                      ^Loans \(excluding loans held for sale\), net$

unsecured_short_term_borrowings_net            ^Unsecured short-term borrowings, net$
other_secured_financings_short_term_net        ^Other secured financings \(short-term\), net$
proceeds_from_other_secured_financings_long_term  ^Proceeds from issuance of other secured financings \(long-term\)$
repayment_of_other_secured_financings_long_term  ^Repayment of other secured financings \(long-term\).*$
proceeds_from_unsecured_long_term_borrowings   ^Proceeds from issuance of unsecured long-term borrowings$
repayment_of_unsecured_long_term_borrowings    ^Repayment of unsecured long-term borrowings.*$
derivative_contracts_with_a_financing_element_net  ^Derivative contracts with a financing element, net$
deposits_net                                   ^Deposits, net$
preferred_stock_redemption?                     ^Preferred stock redemption$
common_stock_repurchased                       PaymentsRelatedToRepurchasesOfCommonStock
settlement_of_share_based_awards_for_withholding_tax  ^Settlement of share-based awards in satisfaction of withholding tax requirements$
dividends_paid                                 ^Dividends and dividend equivalents paid.*$
proceeds_from_issuance_of_preferred_stock?      ^Proceeds from issuance of preferred stock.*$
other_financing_net                            ^Other financing, net$

/// From 2023 (before, no line).
effect_of_exchange_rate_changes?               ^Effect of exchange rate changes on cash and cash equivalents$
