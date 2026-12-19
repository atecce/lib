//! Cloudflare's statements as it presents them (filed.rs), each line as
//! filed, in dollars, from 2020, read by element: each field the item of
//! lib's its element is, or else the element itself (a member's line the
//! element's and the member's); Options where some filing lacks the line.
//! Generated (perl/elemental.pl --struct), with the Statement impls by
//! hand.

use chrono::NaiveDate;

use crate::Period;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomeStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub revenue: f64,
    pub cost_of_revenue: f64,
    pub gross_profit: f64,
    pub selling_and_marketing_expense: f64,
    pub research_and_development: f64,
    pub general_and_administrative_expense: f64,
    pub total_operating_expenses: f64,
    pub operating_income: f64,
    pub investment_income_nonoperating: f64,
    pub interest_expense: f64,
    pub total_other_income_net: f64,
    pub income_before_income_tax: f64,
    pub income_tax_expense: f64,
    pub net_income: f64,
    pub gains_losses_on_extinguishment_of_debt: Option<f64>,
    pub restructuring_charges: Option<f64>,
    pub other_income_net: Option<f64>,
}

crate::impl_reported! {
    IncomeStatement,
    [
        Revenue => field revenue,
        CostOfRevenue => field cost_of_revenue,
        GrossProfit => field gross_profit,
        ResearchAndDevelopment => field research_and_development,
        TotalOperatingExpenses => field total_operating_expenses,
        OperatingIncome => field operating_income,
        InterestExpense => field interest_expense,
        TotalOtherIncomeNet => field total_other_income_net,
        IncomeBeforeIncomeTax => field income_before_income_tax,
        IncomeTaxExpense => field income_tax_expense,
        NetIncome => field net_income,
        OtherIncomeNet => option other_income_net,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceSheet {
    pub date: NaiveDate,
    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: f64,
    pub accounts_receivable_net: f64,
    pub contract_with_customer_asset_net_current: f64,
    pub prepaid_expenses_and_other_current_assets: f64,
    pub total_current_assets: f64,
    pub property_and_equipment_net: f64,
    pub goodwill: f64,
    pub finite_lived_intangible_assets_net: f64,
    pub operating_lease_assets: f64,
    pub capitalized_contract_cost_net_noncurrent: f64,
    pub restricted_cash_noncurrent: f64,
    pub other_assets: f64,
    pub total_assets: f64,
    pub accounts_payable: f64,
    pub accrued_liabilities_and_other_liabilities_current: f64,
    pub operating_lease_liability_current: f64,
    pub deferred_revenue: f64,
    pub total_current_liabilities: f64,
    pub long_term_operating_lease_liabilities: f64,
    pub deferred_revenue_net_of_current_portion: f64,
    pub other_long_term_liabilities: f64,
    pub total_liabilities: f64,
    pub additional_paid_in_capital: f64,
    pub retained_earnings_accumulated_deficit: f64,
    pub accumulated_other_comprehensive_income_loss_net_of_tax: f64,
    pub stockholders_equity: f64,
    pub liabilities_and_stockholders_equity: f64,
    pub common_stock_value_common_class_a: f64,
    pub common_stock_value_common_class_b: f64,
    pub convertible_debt_noncurrent: Option<f64>,
    pub restricted_cash_current: Option<f64>,
    pub employee_related_liabilities_current: Option<f64>,
    pub convertible_debt_current: Option<f64>,
    pub deferred_compensation_share_based_arrangements_liability_current: Option<f64>,
    pub build_to_suit_lease_liability: Option<f64>,
    pub common_stock_shares_authorized_common_class_a: Option<f64>,
    pub common_stock_shares_authorized_common_class_b: Option<f64>,
    pub temporary_equity_carrying_amount_attributable_to_parent: Option<f64>,
}

crate::impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        MarketableSecurities => field marketable_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        PrepaidExpensesAndOtherCurrentAssets => field prepaid_expenses_and_other_current_assets,
        TotalCurrentAssets => field total_current_assets,
        PropertyAndEquipmentNet => field property_and_equipment_net,
        Goodwill => field goodwill,
        OperatingLeaseAssets => field operating_lease_assets,
        RestrictedCashNoncurrent => field restricted_cash_noncurrent,
        OtherAssets => field other_assets,
        TotalAssets => field total_assets,
        AccountsPayable => field accounts_payable,
        DeferredRevenue => field deferred_revenue,
        TotalCurrentLiabilities => field total_current_liabilities,
        LongTermOperatingLeaseLiabilities => field long_term_operating_lease_liabilities,
        DeferredRevenueNetOfCurrentPortion => field deferred_revenue_net_of_current_portion,
        OtherLongTermLiabilities => field other_long_term_liabilities,
        TotalLiabilities => field total_liabilities,
        StockholdersEquity => field stockholders_equity,
        RestrictedCashCurrent => option restricted_cash_current,
        TemporaryEquityCarryingAmountAttributableToParent => option temporary_equity_carrying_amount_attributable_to_parent,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub net_income: f64,
    pub depreciation_and_amoritization: f64,
    pub capitalized_contract_cost_amortization: f64,
    pub stock_based_compensation_expense: f64,
    pub accretion_amortization_of_discounts_and_premiums_investments: f64,
    pub deferred_income_tax_expense_benefit: Option<f64>,
    pub provision_for_doubtful_accounts: f64,
    pub increase_decrease_in_accounts_receivable: f64,
    pub increase_decrease_in_contract_with_customer_asset: f64,
    pub increase_decrease_in_capitalized_contract_cost: f64,
    pub increase_decrease_in_prepaid_deferred_expense_and_other_assets: f64,
    pub increase_decrease_in_other_noncurrent_assets: f64,
    pub change_in_accounts_payable: f64,
    pub increase_decrease_in_accrued_liabilities_and_other_operating_liabilities: f64,
    pub increase_decrease_in_operating_lease_liabilities: f64,
    pub increase_decrease_in_contract_with_customer_liability: f64,
    pub increase_decrease_in_other_noncurrent_liabilities: f64,
    pub net_cash_provided_by_operating_activities: f64,
    pub purchases_related_to_property_and_equipment_and_intangible_assets: f64,
    pub payments_to_acquire_intangible_assets: f64,
    pub payments_to_acquire_available_for_sale_securities_debt: f64,
    pub proceeds_from_maturities_prepayments_and_calls_of_available_for_sale_securities: f64,
    pub payments_for_proceeds_from_other_investing_activities: f64,
    pub net_cash_used_in_investing_activities: f64,
    pub proceeds_from_stock_options_exercised: f64,
    pub net_cash_used_in_financing_activities: f64,
    pub change_in_cash_and_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_end_of_period: f64,
    pub interest_paid_net: f64,
    pub income_taxes_paid_net: f64,
    pub cash_paid_for_operating_lease_liabilities: f64,
    pub employee_service_share_based_compensation_allocation_of_recognized_period_costs_capitalized_amount: f64,
    pub capital_expenditures_incurred_but_not_yet_paid: f64,
    pub right_of_use_asset_obtained_in_exchange_for_operating_lease_liability: f64,
    pub proceeds_from_convertible_debt: Option<f64>,
    pub payments_of_debt_issuance_costs: Option<f64>,
    pub stock_issued1: Option<f64>,
    pub operating_lease_cost_noncash: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation: Option<f64>,
    pub other_operating_activities_cash_flow_statement: Option<f64>,
    pub payment_of_indemnity_holdback: Option<f64>,
    pub payments_for_repurchases_and_conversions_of_convertible_notes: Option<f64>,
    pub proceeds_from_issuance_of_common_stock: Option<f64>,
    pub payments_to_acquire_business_and_assets_net_of_cash_acquired: Option<f64>,
    pub amortization_of_financing_costs: Option<f64>,
    pub increase_decrease_in_employee_related_liabilities: Option<f64>,
    pub proceeds_from_settlement_of_capped_call: Option<f64>,
    pub payments_for_capped_call: Option<f64>,
    pub proceeds_from_payments_for_other_financing_activities: Option<f64>,
    pub operating_lease_cost: Option<f64>,
    pub fair_value_adjustment_of_warrants: Option<f64>,
    pub other_noncash_income_expense: Option<f64>,
    pub acquisitions_net_of_cash_acquired: Option<f64>,
    pub proceeds_from_sale_of_available_for_sale_securities_debt: Option<f64>,
    pub proceeds_from_stock_options_exercised_early: Option<f64>,
    pub payments_related_to_repurchases_of_common_stock: Option<f64>,
    pub repayments_of_long_term_debt: Option<f64>,
    pub proceeds_from_build_to_suit_lease_liability: Option<f64>,
    pub payments_of_stock_issuance_costs: Option<f64>,
    pub share_based_payment_arrangement_vesting_of_early_exercised_stock_options: Option<f64>,
    pub deferred_offering_costs_incurred_but_not_yet_paid: Option<f64>,
    pub conversion_of_stock_amount_converted1: Option<f64>,
    pub warrant_liability_reclassified_to_equity: Option<f64>,
    pub derecognition_of_lease: Option<f64>,
    pub amortization_of_financing_costs_and_discounts: Option<f64>,
    pub payments_for_derivative_instrument_financing_activities: Option<f64>,
    pub proceeds_from_stock_plans: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation_restricted_stock_units_rsu: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation_employee_stock: Option<f64>,
    pub proceeds_from_issuance_initial_public_offering: Option<f64>,
    pub business_combination_indemnity_holdback_consideration: Option<f64>,
    pub deferred_income_taxes_and_tax_credits: Option<f64>,
    pub proceeds_from_issuance_of_redeemable_convertible_preferred_stock: Option<f64>,
    pub repayments_of_secured_debt: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation_restricted_stock: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation_common_stock: Option<f64>,
    pub gains_losses_on_extinguishment_of_debt: Option<f64>,
    pub payment_of_accreted_interest_on_convertible_senior_notes: Option<f64>,
    pub repayments_of_convertible_debt: Option<f64>,
    pub repayments_of_notes_payable: Option<f64>,
    pub debt_issuance_costs_incurred_during_noncash_or_partial_noncash_transaction: Option<f64>,
    pub stock_issued_during_period_value_conversion_of_convertible_securities: Option<f64>,
    pub debt_conversion_converted_instrument_amount1: Option<f64>,
    pub supplemental_noncash_investing_and_financing_items_maturity_of_marketable_securities_in_other_current_assets: Option<f64>,
    pub payments_of_financing_costs: Option<f64>,
    pub business_combination_and_asset_acquisition_indemnity_holdback_consideration: Option<f64>,
    pub reclassifications_of_equity_to_derivative_asset: Option<f64>,
    pub payments_of_revolving_credit_facility_issuance_costs: Option<f64>,
}

crate::impl_reported! {
    CashFlowStatement,
    [
        NetIncome => field net_income,
        DepreciationAndAmoritization => field depreciation_and_amoritization,
        StockBasedCompensationExpense => field stock_based_compensation_expense,
        ChangeInAccountsPayable => field change_in_accounts_payable,
        NetCashProvidedByOperatingActivities => field net_cash_provided_by_operating_activities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field purchases_related_to_property_and_equipment_and_intangible_assets,
        NetCashUsedInInvestingActivities => field net_cash_used_in_investing_activities,
        NetCashUsedInFinancingActivities => field net_cash_used_in_financing_activities,
        ChangeInCashAndCashEquivalents => field change_in_cash_and_cash_equivalents,
        AcquisitionsNetOfCashAcquired => option acquisitions_net_of_cash_acquired,
        PaymentsRelatedToRepurchasesOfCommonStock => option payments_related_to_repurchases_of_common_stock,
    ]
}

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("NET") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("NET") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("NET") }
    fn period(&self) -> Period { self.p }
}

