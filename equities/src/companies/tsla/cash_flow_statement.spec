# Tesla's consolidated statement of cash flows as lib's
# companies::tsla::CashFlowStatement, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl: the year to date, each line as filed.
# Lines the struct has no field for (the 2019 statement's convertible note
# hedges, warrants, collateralized leases...) aren't read: the statement's
# totals against the fields' sums say where.
struct  CashFlowStatement
fn      cash_flow_statements
period  period
flow    ytd
from    ^Cash Flows from Operating Activities$
to      ^(Cash and cash equivalents and restricted cash, end of period|Acquisitions of property and equipment included in liabilities|Leased assets obtained in exchange for (finance|operating) lease liabilities)$
scale   auto

net_income                                          ^Net (income|loss|income \(loss\))$
depreciation_amortization_and_impairment            ^Depreciation, amortization and impairment$
stock_based_compensation                            ^Stock-based compensation$
inventory_and_purchase_commitments_write_downs      ^Inventory and purchase commitments write-downs$
foreign_currency_transaction_net_unrealized_loss    ^Foreign currency transaction.*$
deferred_income_taxes                               ^Deferred income taxes$
non_cash_interest_and_other_operating_activities    ^Non-cash interest and other operating activities$
digital_assets_gain_net                             ^Digital assets.*(gain|loss).*$
changes_in_accounts_receivable                      ^Accounts receivable$
changes_in_inventory                                ^Inventory$
changes_in_operating_lease_vehicles                 ^Operating lease vehicles$
changes_in_prepaid_expenses_and_other_assets        ^Prepaid expenses and other (current )?assets$ + ^Other non-current assets$
changes_in_accounts_payable_accrued_and_other_liabilities  ^Accounts payable(,| and) accrued( and other)? liabilities$
changes_in_deferred_revenue                         ^Deferred revenue$
purchases_of_property_and_equipment_excluding_finance_leases_net_of_sales  ^Purchases of property and equipment excluding finance leases, net of sales$
purchases_of_investments                            ^Purchases of investments$
proceeds_from_maturities_of_investments             ^Proceeds from maturities of investments$
proceeds_from_sales_of_investments                  ^Proceeds from sales of investments$
proceeds_from_issuances_of_debt                     ^Proceeds from issuances of (convertible and other )?debt$
repayments_of_debt                                  ^Repayments of (convertible and other )?debt$
proceeds_from_exercises_of_stock_options_and_other_stock_issuances  ^Proceeds from exercises of stock options and other stock issuances$
principal_payments_on_finance_leases                ^Principal payments on finance leases$
proceeds_received_from_directors_in_shareholder_settlement  ^Proceeds received from directors in shareholder settlement$
payment_of_legal_fees_associated_with_shareholder_settlement  ^Payment of legal fees associated with shareholder settlement$
debt_issuance_costs                                 ^(Common stock and )?[Dd]ebt issuance costs$
distributions_paid_to_noncontrolling_interests_in_subsidiaries  ^Distributions paid to noncontrolling interests in subsidiaries$
payments_for_buy_outs_of_noncontrolling_interests_in_subsidiaries  ^Payments for buy-outs of noncontrolling interests in subsidiaries$
effect_of_exchange_rate_changes_on_cash_and_cash_equivalents_and_restricted_cash  ^Effect of exchange rate changes on cash and cash equivalents and restricted cash$
cash_and_cash_equivalents_and_restricted_cash_beginning_of_period  ^Cash and cash equivalents and restricted cash, beginning of period$
acquisitions_of_property_and_equipment_included_in_liabilities  ^Acquisitions of property and equipment included in liabilities$
leased_assets_obtained_in_exchange_for_finance_lease_liabilities  ^Leased assets obtained in exchange for finance lease liabilities$
leased_assets_obtained_in_exchange_for_operating_lease_liabilities  ^Leased assets obtained in exchange for operating lease liabilities$
