# Tesla's consolidated statement of cash flows as lib's
# companies::tsla::CashFlowStatement, read from a 10-Q's or 10-K's text by
# perl/statement.pl and literals.pl: the year to date, each line as filed,
# from its first 10-Q (2010). A line's wordings over the years are one
# field's alternatives; the lines of some years only are Options. Each
# statement's cash at the period's end, as its lines add to it, is its
# balance sheet's (a test): a line left unread breaks it.
struct  CashFlowStatement
define  yes
fn      cash_flow_statements
period  period
flow    ytd
from    ^Cash [Ff]lows [Ff]rom [Oo]perating [Aa]ctivities:?$
to      ^(Cash and cash equivalents( and restricted cash)?,? (at )?end of (the )?(period|year)|Acquisitions of property and equipment included in liabilities|Leased assets obtained in exchange for (finance|operating) lease liabilities)$
scale   auto

net_income                                          ^Net (income|loss|income \(loss\))$

depreciation_amortization_and_impairment            DepreciationAndAmoritization
stock_based_compensation                            StockBasedCompensationExpense
inventory_and_purchase_commitments_write_downs      ^Inventory( and purchase commitments)? (write-downs|adjustments)$
foreign_currency_transaction_net_unrealized_loss?    ^Foreign currency transaction.*$
deferred_income_taxes?                               ^Deferred income taxes$
non_cash_interest_and_other_operating_activities?    ^Non-cash interest and other operating activities$
digital_assets_gain_net?                             ^Digital assets.*(gain|loss).*$

changes_in_accounts_receivable                      ^Accounts receivable$
changes_in_inventory                                ChangeInInventories
changes_in_operating_lease_vehicles?                 ^Operating lease (vehicles|assets)$
changes_in_prepaid_expenses_and_other_assets        ^Prepaid expenses and other (current )?assets$ + ^Other (non-current )?assets$ + ^(MyPower customer notes receivable and other assets|Other assets and MyPower (customer )?notes receivable|MyPower notes receivable)$
changes_in_accounts_payable_accrued_and_other_liabilities  ^Accounts payable(,| and) accrued( and other)? liabilities$ + ^Accounts payable$ + ^Accrued liabilities$
changes_in_deferred_revenue                         ^Deferred revenue$

purchases_of_property_and_equipment_excluding_finance_leases_net_of_sales  PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets
purchases_of_investments?                            ^Purchases? of (investments|(short-term )?marketable securities|short-term investments)$
proceeds_from_maturities_of_investments?             ^(Proceeds from maturities of (investments|marketable securities|short-term investments)|Maturities of short-term marketable securities)$
proceeds_from_sales_of_investments?                  ^Proceeds from sales of investments$

proceeds_from_issuances_of_debt?                     ^Proceeds from (issuances? of (convertible and other |convertible )?debt|convertible debt|1\.50% convertible senior notes|long-term debt( and other long-term liabilities)?)$
repayments_of_debt?                                  ^(Repayments of (convertible and other |other )?debt|Principal payments on (DOE loans|long-term debt)|Repayments of borrowings (under [Ss]olar [Bb]onds )?issued to related parties)$
proceeds_from_exercises_of_stock_options_and_other_stock_issuances  ^Proceeds from exercises? of stock options( and other stock issuances)?(, net.*)?$
principal_payments_on_finance_leases                ^Principal payments on (finance leases|capital leases( and other debt)?)$
proceeds_received_from_directors_in_shareholder_settlement?  ^Proceeds received from directors in shareholder settlement$
payment_of_legal_fees_associated_with_shareholder_settlement?  ^(Payment of|Recovery \(payment\) of) legal fees associated with shareholder settlement$
debt_issuance_costs?                                 ^((Common stock and )?[Dd]ebt issuance costs|Common stock and (convertible debt|loan facility|1\.50% convertible senior notes) issuance costs|Convertible debt issuance costs|Deferred common stock and loan facility issuance costs)$
distributions_paid_to_noncontrolling_interests_in_subsidiaries?  ^Distributions paid to noncontrolling interests in subsidiaries$
payments_for_buy_outs_of_noncontrolling_interests_in_subsidiaries?  ^Payments for buy-outs of noncontrolling interests in subsidiaries$

effect_of_exchange_rate_changes_on_cash_and_cash_equivalents_and_restricted_cash?  ^Effect of exchange rate changes on cash( and cash equivalents)?( and restricted cash)?$

cash_and_cash_equivalents_and_restricted_cash_beginning_of_period  ^Cash and cash equivalents( and restricted cash)?,? (at )?beginning of (the )?(period|year)$

acquisitions_of_property_and_equipment_included_in_liabilities?  ^Acquisitions of property and equipment included in liabilities$
leased_assets_obtained_in_exchange_for_finance_lease_liabilities?  ^Leased assets obtained in exchange for finance lease liabilities$
leased_assets_obtained_in_exchange_for_operating_lease_liabilities?  ^Leased assets obtained in exchange for operating lease liabilities$
/// Cash at the period's end as the statement prints it: what its lines
/// add to (cash_and_cash_equivalents_and_restricted_cash_end_of_period),
/// held to it in a test.
filed_cash_end_of_period                            ^Cash and cash equivalents( and restricted cash)?,? (at )?end of (the )?(period|year)$

// Lines of some years only, each in its section (None in the others).
// Operating: the warrants' fair value (2010-2013); the amortization of
// debt discounts and issuance costs (2013-2020); fixed assets' losses
// on disposal; the lesser non-cash lines of a year (2010's deferred
// development compensation, the DOE loan costs written off, the loss
// on acquiring SolarCity, a discounted convertible's repaid interest);
// the SpaceX stake's unrealized gain (2026); and the changes in
// customer deposits (once "reservation payments"), resale value
// guarantees and other long-term liabilities.
change_in_fair_value_of_warrant_liabilities?        ^Change in fair value of (convertible preferred stock |DOE )?warrant liabilit(y|ies)$
amortization_of_debt_discounts_and_issuance_costs?  ^Amortization of (discount on (convertible debt|1\.50% convertible senior notes)|debt discounts( and issuance costs)?|Department of Energy \(DOE\) loan origination costs)$
loss_on_disposals_of_fixed_assets?                  ^(Loss on (disposals? of (fixed assets|property and equipment)|abandonment of fixed assets)|Fixed asset disposals?|Disposal of property and equipment)$
other_non_cash_operating_activities?                ^(Other non-cash operating activities|Other|Write-off of Department of Energy \(DOE\) loan origination costs|Discounts and premiums on short-term marketable securities|Deferred development compensation|Operating cash flow related to repayment of discounted convertible notes.*|(Loss|Gain) on the acquisition of SolarCity|Loss \(gain\) related to SolarCity acquisition)$ + ^Excess tax benefits from stock-based compensation$@1/2
spacex_equity_investment_unrealized_gain?           ^SpaceX equity investment unrealized gain$
changes_in_customer_deposits?                       ^(Customer deposits|Reservation payments)$
changes_in_resale_value_guarantees?                 ^Resale value guarantees?$
changes_in_other_long_term_liabilities?             ^Other long-term liabilities$
// Investing: solar energy systems bought (2017-2024); business
// combinations, net of their cash; intangible assets; government
// grants received; digital assets bought and sold (2021-2022); the
// SpaceX stake (2026); the restricted cash and the DOE loan's
// dedicated accounts (2010-2017); the Fremont factory (2010).
purchases_of_solar_energy_systems?                  ^Purchases? of solar energy systems?(, (net of sales|leased (and )?to be leased))?$
business_combinations_net_of_cash_acquired?         ^(Business combinations?, net of cash acquired|Business acquisition|Cash acquired through \(used in\) business combinations)$
purchases_of_intangible_assets?                     ^Purchase of intangible assets$
receipt_of_government_grants?                       ^Receipt of government grants$
purchases_of_digital_assets?                        ^Purchases of digital assets$
proceeds_from_sales_of_digital_assets?              ^Proceeds from sales of digital assets$
purchase_of_spacex_equity_investment?               ^Purchase of SpaceX equity investment$
changes_in_restricted_cash_and_doe_accounts?        ^((\(Increase\) decrease|Decrease \(increase\)|Increase|Increases|Decrease) in (other )?restricted cash.*|Withdrawals out of .*(Department of Energy|DOE).*|Transfer of restricted cash into our dedicated Department of Energy.*)$
payments_for_fremont_factory?                       ^Payments related to acquisition of Fremont manufacturing facility.*$
// Financing: common stock sold in offerings and placements; the
// collateralized lease borrowings (2014-2021); warrants sold and
// settled, convertible note hedges bought and settled (2013-2019);
// noncontrolling interests' investments (2016-2021); stock
// compensation's excess tax benefits (2010).
proceeds_from_issuances_of_common_stock?            ^Proceeds from issuances? of common stock in (public offerings?|(Toyota |Panasonic )?private placements?|initial public offering|a follow-on offering)(, net.*)?$
collateralized_lease_borrowings?                    ^Collateralized lease (borrowings?|repayments|\(repayments\) borrowings)$
proceeds_from_issuances_of_warrants?                ^Proceeds from issuances? of warrants$
payments_for_settlements_of_warrants?               ^Payments? for settlements? of warrants$
purchases_of_convertible_note_hedges?               ^Purchases? of convertible note hedges$
proceeds_from_settlements_of_convertible_note_hedges?  ^Proceeds from settlements? of convertible note hedges$
proceeds_from_investments_by_noncontrolling_interests?  ^Proceeds from investments? by noncontrolling interests in subsidiaries$
excess_tax_benefits_from_stock_based_compensation?  ^Excess tax benefits from stock-based compensation$@2/2
