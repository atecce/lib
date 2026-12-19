//! Okta's statements as it presents them (filed.rs), each line as filed,
//! in dollars, from its first 10-Q (2017), read by element: each field the
//! item of lib's its element is, or else the element itself (a member's
//! line the element's and the member's); Options where some filing lacks
//! the line. Its fiscal year ends January 31. Generated (perl/elemental.pl
//! --struct), with the Statement impls by hand.

use chrono::NaiveDate;

use crate::Period;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomeStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub revenue: f64,
    pub gross_profit: f64,
    pub research_and_development: f64,
    pub selling_and_marketing_expense: f64,
    pub general_and_administrative_expense: f64,
    pub total_operating_expenses: f64,
    pub operating_income: f64,
    pub other_income_net: f64,
    pub income_before_income_tax: f64,
    pub income_tax_expense: f64,
    pub net_income: f64,
    pub cost_of_revenue: Option<f64>,
    pub revenue_subscription_and_circulation: Option<f64>,
    pub cost_of_revenue_subscription_and_circulation: Option<f64>,
    pub revenue_technology_service: Option<f64>,
    pub cost_of_revenue_technology_service: Option<f64>,
    pub interest_expense: Option<f64>,
    pub interest_expense_and_other_non_operating_income_expense: Option<f64>,
    pub license_and_services_revenue: Option<f64>,
    pub technology_services_revenue: Option<f64>,
    pub cost_of_services_licenses_and_services: Option<f64>,
    pub technology_services_costs: Option<f64>,
    pub cost_of_services: Option<f64>,
    pub gains_losses_on_extinguishment_of_debt: Option<f64>,
    pub interest_expenseand_other_nonoperating_income_expense: Option<f64>,
    pub interest_expense_and_other_nonoperating_income_expense: Option<f64>,
    pub restructuring_settlement_and_impairment_provisions: Option<f64>,
}

crate::impl_reported! {
    IncomeStatement,
    [
        Revenue => field revenue,
        GrossProfit => field gross_profit,
        ResearchAndDevelopment => field research_and_development,
        TotalOperatingExpenses => field total_operating_expenses,
        OperatingIncome => field operating_income,
        OtherIncomeNet => field other_income_net,
        IncomeBeforeIncomeTax => field income_before_income_tax,
        IncomeTaxExpense => field income_tax_expense,
        NetIncome => field net_income,
        CostOfRevenue => option cost_of_revenue,
        InterestExpense => option interest_expense,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceSheet {
    pub date: NaiveDate,
    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: Option<f64>,
    pub accounts_receivable_net: f64,
    pub prepaid_expenses_and_other_current_assets: f64,
    pub total_current_assets: f64,
    pub property_and_equipment_net: f64,
    pub intangible_assets_net: f64,
    pub goodwill: f64,
    pub other_assets: f64,
    pub total_assets: f64,
    pub accounts_payable: f64,
    pub other_current_liabilities: f64,
    pub employee_related_liabilities_current: f64,
    pub deferred_revenue: f64,
    pub total_current_liabilities: f64,
    pub deferred_revenue_net_of_current_portion: f64,
    pub other_long_term_liabilities: f64,
    pub total_liabilities: f64,
    pub preferred_stock_value: f64,
    pub additional_paid_in_capital: f64,
    pub accumulated_other_comprehensive_income_loss_net_of_tax: f64,
    pub retained_earnings_accumulated_deficit: f64,
    pub stockholders_equity: f64,
    pub liabilities_and_stockholders_equity: f64,
    pub common_stock_value_common_class_a: f64,
    pub common_stock_value_common_class_b: f64,
    pub capitalized_contract_cost_net_current: Option<f64>,
    pub capitalized_contract_cost_net_noncurrent: Option<f64>,
    pub convertible_debt_current: Option<f64>,
    pub operating_lease_assets: Option<f64>,
    pub long_term_operating_lease_liabilities: Option<f64>,
    pub deferred_sales_commissions_current: Option<f64>,
    pub deferred_sales_commission: Option<f64>,
    pub temporary_equity_carrying_amount_attributable_to_parent: Option<f64>,
    pub convertible_debt_noncurrent: Option<f64>,
    pub debt_securities_available_for_sale_excluding_accrued_interest: Option<f64>,
    pub common_stock_shares_issued_common_class_a: Option<f64>,
    pub common_stock_shares_issued_common_class_b: Option<f64>,
}

crate::impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        MarketableSecurities => option marketable_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        PrepaidExpensesAndOtherCurrentAssets => field prepaid_expenses_and_other_current_assets,
        TotalCurrentAssets => field total_current_assets,
        PropertyAndEquipmentNet => field property_and_equipment_net,
        IntangibleAssetsNet => field intangible_assets_net,
        Goodwill => field goodwill,
        OtherAssets => field other_assets,
        TotalAssets => field total_assets,
        AccountsPayable => field accounts_payable,
        OtherCurrentLiabilities => field other_current_liabilities,
        DeferredRevenue => field deferred_revenue,
        TotalCurrentLiabilities => field total_current_liabilities,
        DeferredRevenueNetOfCurrentPortion => field deferred_revenue_net_of_current_portion,
        OtherLongTermLiabilities => field other_long_term_liabilities,
        TotalLiabilities => field total_liabilities,
        StockholdersEquity => field stockholders_equity,
        OperatingLeaseAssets => option operating_lease_assets,
        LongTermOperatingLeaseLiabilities => option long_term_operating_lease_liabilities,
        TemporaryEquityCarryingAmountAttributableToParent => option temporary_equity_carrying_amount_attributable_to_parent,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub net_income: f64,
    pub stock_based_compensation_expense: f64,
    pub amortization_of_deferred_sales_commissions: f64,
    pub other_noncash_income_expense: f64,
    pub increase_decrease_in_accounts_receivable: f64,
    pub increase_decrease_in_deferred_compensation: f64,
    pub increase_decrease_in_prepaid_deferred_expense_and_other_assets: f64,
    pub change_in_accounts_payable: f64,
    pub increase_decrease_in_employee_related_liabilities: f64,
    pub increase_decrease_in_accrued_liabilities_and_other_operating_liabilities: f64,
    pub net_cash_provided_by_operating_activities: f64,
    pub payments_to_acquire_intangible_assets: Option<f64>,
    pub purchases_related_to_property_and_equipment_and_intangible_assets: f64,
    pub proceeds_from_maturities_prepayments_and_calls_of_available_for_sale_securities: f64,
    pub net_cash_used_in_investing_activities: f64,
    pub proceeds_from_stock_options_exercised: f64,
    pub net_cash_used_in_financing_activities: f64,
    pub effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: f64,
    pub change_in_cash_and_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_total_cash_cash_equivalents_and_restricted_cash: f64,
    pub deferred_income_taxes_and_tax_credits: Option<f64>,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_at_end_of_period: Option<f64>,
    pub proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans: Option<f64>,
    pub acquisitions_net_of_cash_acquired: Option<f64>,
    pub increase_decrease_in_contract_with_customer_liability: Option<f64>,
    pub payments_to_acquire_available_for_sale_securities_debt: Option<f64>,
    pub proceeds_from_sale_of_available_for_sale_securities_debt: Option<f64>,
    pub increase_decrease_in_operating_lease_right_of_use_assets: Option<f64>,
    pub increase_decrease_in_operating_lease_liability: Option<f64>,
    pub right_of_use_asset_obtained_in_exchange_for_operating_lease_liability: Option<f64>,
    pub payments_for_software: Option<f64>,
    pub repayments_of_convertible_debt: Option<f64>,
    pub cash_and_cash_equivalents: Option<f64>,
    pub restricted_cash_and_cash_equivalents_at_carrying_value: Option<f64>,
    pub restricted_cash_and_cash_equivalents_noncurrent: Option<f64>,
    pub operating_lease_payments: Option<f64>,
    pub payments_related_to_tax_withholding_for_share_based_compensation: Option<f64>,
    pub other_depreciation_and_amortization: Option<f64>,
    pub proceeds_from_capped_call_settlement_convertible_debt: Option<f64>,
    pub payments_related_to_repurchases_of_common_stock: Option<f64>,
    pub depreciation_amortizationand_accretion_excluding_amortizationof_deferred_sales_commissions: Option<f64>,
    pub increase_decrease_in_deferred_revenue: Option<f64>,
    pub proceeds_from_sale_of_available_for_sale_securities: Option<f64>,
    pub proceeds_from_issuance_initial_public_offering: Option<f64>,
    pub payments_of_stock_issuance_costs: Option<f64>,
    pub repayments_of_long_term_debt: Option<f64>,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_and_cash_equivalents_and_restricted_cash_at_end_of_year: Option<f64>,
    pub vesting_of_early_exercised_common_stock_options: Option<f64>,
    pub stock_issued_for_warrants_exercised: Option<f64>,
    pub deferred_stock_issuance_costs_incurred_but_not_yet_paid: Option<f64>,
    pub capital_expenditures_incurred_but_not_yet_paid: Option<f64>,
    pub business_combination_consideration_transferred_equity_interests_issued_and_issuable: Option<f64>,
    pub conversion_of_stock_amount_converted1: Option<f64>,
    pub payments_to_acquire_available_for_sale_securities: Option<f64>,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_at_end_of_year: Option<f64>,
    pub noncash_contribution_expense: Option<f64>,
    pub stock_issued_as_charitable_contribution: Option<f64>,
    pub income_taxes_paid: Option<f64>,
    pub impairment_of_intangible_assets_finitelived: Option<f64>,
    pub proceeds_from_issuance_of_redeemable_convertible_preferred_stock: Option<f64>,
    pub proceeds_from_payments_for_other_financing_activities: Option<f64>,
    pub stock_issued_early_vesting_of_exercised_options: Option<f64>,
    pub stock_issued_warrants_exercised: Option<f64>,
    pub stock_issued_during_period_value_new_issues_charitable_contribution: Option<f64>,
    pub fair_value_of_assets_acquired: Option<f64>,
    pub property_and_equipment_acquired_through_tenant_improvement_allowances: Option<f64>,
    pub stock_issued1: Option<f64>,
    pub amortization_of_financing_costs_and_discounts: Option<f64>,
    pub proceeds_from_convertible_debt: Option<f64>,
    pub payments_for_proceeds_from_hedge_financing_activities: Option<f64>,
    pub proceeds_from_issuance_of_warrants: Option<f64>,
    pub proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans_including_stock_options: Option<f64>,
    pub proceeds_from_sale_of_property_plant_and_equipment: Option<f64>,
    pub stock_issued_executive_bonus_settlement: Option<f64>,
    pub interest_paid_net: Option<f64>,
    pub gains_losses_on_extinguishment_of_debt: Option<f64>,
    pub payments_for_hedge_financing_activities: Option<f64>,
    pub proceeds_from_hedge_financing_activities: Option<f64>,
    pub payments_for_repurchase_of_warrants: Option<f64>,
    pub paymentfor_capped_call_convertible_debt: Option<f64>,
    pub stock_issued_repurchaseof_convertible_debt: Option<f64>,
    pub debt_issuance_costs_accruedbut_not_paid: Option<f64>,
    pub operating_lease_impairment_loss: Option<f64>,
    pub stock_redeemed_value_exercise_of_hedges_related_to_convertible_senior_notes: Option<f64>,
    pub stock_issued_business_combination: Option<f64>,
    pub gain_loss_on_investments: Option<f64>,
    pub debt_conversion_converted_instrument_amount1: Option<f64>,
    pub lease_impairment_charges: Option<f64>,
    pub depreciation_amortization_and_accretion_excluding_amortization_of_deferred_sales_commissions: Option<f64>,
    pub amortization_of_financing_costs: Option<f64>,
    pub stock_issued_repurchase_of_convertible_debt: Option<f64>,
    pub proceeds_from_capped_call_settlement: Option<f64>,
    pub unsettled_common_stock_repurchases: Option<f64>,
    pub unsettled_maturities_of_securities_available_for_sale: Option<f64>,
}

crate::impl_reported! {
    CashFlowStatement,
    [
        NetIncome => field net_income,
        StockBasedCompensationExpense => field stock_based_compensation_expense,
        ChangeInAccountsPayable => field change_in_accounts_payable,
        NetCashProvidedByOperatingActivities => field net_cash_provided_by_operating_activities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field purchases_related_to_property_and_equipment_and_intangible_assets,
        NetCashUsedInInvestingActivities => field net_cash_used_in_investing_activities,
        NetCashUsedInFinancingActivities => field net_cash_used_in_financing_activities,
        ChangeInCashAndCashEquivalents => field change_in_cash_and_cash_equivalents,
        AcquisitionsNetOfCashAcquired => option acquisitions_net_of_cash_acquired,
        CashAndCashEquivalents => option cash_and_cash_equivalents,
        PaymentsRelatedToRepurchasesOfCommonStock => option payments_related_to_repurchases_of_common_stock,
    ]
}

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("OKTA") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("OKTA") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("OKTA") }
    fn period(&self) -> Period { self.p }
}

