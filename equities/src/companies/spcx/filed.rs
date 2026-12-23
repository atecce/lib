//! Every 10-Q's and 10-K's statements as filed, oldest first, read by
//! their XBRL elements from the filings' report pages by lib's
//! perl/elemental.pl: each statement's struct (a field per element,
//! named by the item of lib's it is, else by the element; a member's
//! line by the element and the member; an Option where a filing lacks
//! it), its items, and each filing's. Generated: regenerate rather
//! than edit.

use chrono::NaiveDate;

use crate::Period;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomeStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub revenue: f64,
    pub cost_of_revenue: f64,
    pub research_and_development: f64,
    pub sales_general_and_administrative: f64,
    pub restructuring_and_other: f64,
    pub impairment_of_long_lived_assets_held_for_use: f64,
    pub costs_and_expenses: f64,
    pub operating_income: f64,
    pub interest_expense: f64,
    pub interest_income: f64,
    pub other_income_net: f64,
    pub income_before_income_tax: f64,
    pub income_tax_expense: f64,
    pub net_income_loss: f64,
    pub net_income: f64,
    pub net_income_loss_available_to_common_stockholders_diluted: f64,
}

crate::impl_reported! {
    IncomeStatement,
    [
        Revenue => field revenue,
        CostOfRevenue => field cost_of_revenue,
        ResearchAndDevelopment => field research_and_development,
        SalesGeneralAndAdministrative => field sales_general_and_administrative,
        RestructuringAndOther => field restructuring_and_other,
        OperatingIncome => field operating_income,
        InterestExpense => field interest_expense,
        InterestIncome => field interest_income,
        OtherIncomeNet => field other_income_net,
        IncomeBeforeIncomeTax => field income_before_income_tax,
        IncomeTaxExpense => field income_tax_expense,
        NetIncome => field net_income,
    ]
}

impl crate::lines::Lines for IncomeStatement {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<crate::lines::Line> {
        let mut v = Vec::new();
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", None, "Revenue", Option::<f64>::from(self.revenue));
        crate::lines::push(&mut v, "CostOfRevenue", None, "Cost of revenue", Option::<f64>::from(self.cost_of_revenue));
        crate::lines::push(&mut v, "ResearchAndDevelopmentExpense", None, "Research and development", Option::<f64>::from(self.research_and_development));
        crate::lines::push(&mut v, "SellingGeneralAndAdministrativeExpense", None, "Selling, general, and administrative", Option::<f64>::from(self.sales_general_and_administrative));
        crate::lines::push(&mut v, "RestructuringCharges", None, "Restructuring charges (credits)", Option::<f64>::from(self.restructuring_and_other));
        crate::lines::push(&mut v, "ImpairmentOfLongLivedAssetsHeldForUse", None, "Impairment", Option::<f64>::from(self.impairment_of_long_lived_assets_held_for_use));
        crate::lines::push(&mut v, "CostsAndExpenses", None, "Total costs and expenses", Option::<f64>::from(self.costs_and_expenses));
        crate::lines::push(&mut v, "OperatingIncomeLoss", None, "Loss from operations", Option::<f64>::from(self.operating_income));
        crate::lines::push(&mut v, "InterestExpenseNonoperating", None, "Interest expense (related party of $327 and $&#8212; for the three months ended June 30, 2026 and 2025, respectively, and $513 and $&#8212; for the six months ended June 30, 2026 and 2025, respectively)", Option::<f64>::from(self.interest_expense));
        crate::lines::push(&mut v, "InvestmentIncomeInterest", None, "Interest income", Option::<f64>::from(self.interest_income));
        crate::lines::push(&mut v, "OtherNonoperatingIncomeExpense", None, "Other income (expense), net", Option::<f64>::from(self.other_income_net));
        crate::lines::push(&mut v, "IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest", None, "Loss before income taxes", Option::<f64>::from(self.income_before_income_tax));
        crate::lines::push(&mut v, "IncomeTaxExpenseBenefit", None, "Provision for income taxes", Option::<f64>::from(self.income_tax_expense));
        crate::lines::push(&mut v, "NetIncomeLoss", None, "Net loss", Option::<f64>::from(self.net_income_loss));
        crate::lines::push(&mut v, "NetIncomeLossAvailableToCommonStockholdersBasic", None, "Net loss attributable to shareholders - basic", Option::<f64>::from(self.net_income));
        crate::lines::push(&mut v, "NetIncomeLossAvailableToCommonStockholdersDiluted", None, "Net loss attributable to shareholders - diluted", Option::<f64>::from(self.net_income_loss_available_to_common_stockholders_diluted));
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceSheet {
    pub date: NaiveDate,
    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: f64,
    pub accounts_receivable_net: f64,
    pub inventories: f64,
    pub prepaid_expenses_and_other_current_assets: f64,
    pub total_current_assets: f64,
    pub property_and_equipment_net: f64,
    pub finance_lease_right_of_use_asset: f64,
    pub intangible_assets_net: f64,
    pub digital_assets: f64,
    pub goodwill: f64,
    pub deferred_income_tax_assets: f64,
    pub other_assets: f64,
    pub total_assets: f64,
    pub accounts_payable: f64,
    pub deferred_revenue: f64,
    pub long_term_debt_and_capital_lease_obligations_current: f64,
    pub accrued_and_other_current_liabilities: f64,
    pub total_current_liabilities: f64,
    pub deferred_revenue_net_of_current_portion: f64,
    pub long_term_debt_and_capital_lease_obligations: f64,
    pub other_long_term_liabilities: f64,
    pub total_liabilities: f64,
    pub temporary_equity_carrying_amount_attributable_to_parent: f64,
    pub preferred_stock_value: f64,
    pub additional_paid_in_capital: f64,
    pub retained_earnings_accumulated_deficit: f64,
    pub accumulated_other_comprehensive_income_loss_net_of_tax: f64,
    pub stockholders_equity: f64,
    pub liabilities_and_stockholders_equity: f64,
    pub common_stock_value_common_class_a: f64,
    pub common_stock_value_common_class_b: f64,
    pub common_stock_value_common_class_c: f64,
}

crate::impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        MarketableSecurities => field marketable_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        Inventories => field inventories,
        PrepaidExpensesAndOtherCurrentAssets => field prepaid_expenses_and_other_current_assets,
        TotalCurrentAssets => field total_current_assets,
        PropertyAndEquipmentNet => field property_and_equipment_net,
        IntangibleAssetsNet => field intangible_assets_net,
        DigitalAssets => field digital_assets,
        Goodwill => field goodwill,
        DeferredIncomeTaxAssets => field deferred_income_tax_assets,
        OtherAssets => field other_assets,
        TotalAssets => field total_assets,
        AccountsPayable => field accounts_payable,
        DeferredRevenue => field deferred_revenue,
        AccruedAndOtherCurrentLiabilities => field accrued_and_other_current_liabilities,
        TotalCurrentLiabilities => field total_current_liabilities,
        DeferredRevenueNetOfCurrentPortion => field deferred_revenue_net_of_current_portion,
        OtherLongTermLiabilities => field other_long_term_liabilities,
        TotalLiabilities => field total_liabilities,
        TemporaryEquityCarryingAmountAttributableToParent => field temporary_equity_carrying_amount_attributable_to_parent,
        StockholdersEquity => field stockholders_equity,
    ]
}

impl crate::lines::Lines for BalanceSheet {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    fn lines(&self) -> Vec<crate::lines::Line> {
        let mut v = Vec::new();
        crate::lines::push(&mut v, "CashAndCashEquivalentsAtCarryingValue", None, "Cash and cash equivalents", Option::<f64>::from(self.cash_and_cash_equivalents));
        crate::lines::push(&mut v, "MarketableSecuritiesCurrent", None, "Marketable Securities, Current", Option::<f64>::from(self.marketable_securities));
        crate::lines::push(&mut v, "AccountsReceivableNetCurrent", None, "Accounts receivable, net of allowance for credit losses of $50 and $39 at June 30, 2026 and December 31, 2025, respectively", Option::<f64>::from(self.accounts_receivable_net));
        crate::lines::push(&mut v, "InventoryNet", None, "Inventory", Option::<f64>::from(self.inventories));
        crate::lines::push(&mut v, "PrepaidExpenseAndOtherAssetsCurrent", None, "Prepaid expenses and other current assets", Option::<f64>::from(self.prepaid_expenses_and_other_current_assets));
        crate::lines::push(&mut v, "AssetsCurrent", None, "Total current assets", Option::<f64>::from(self.total_current_assets));
        crate::lines::push(&mut v, "PropertyPlantAndEquipmentNet", None, "Property, plant, and equipment, net", Option::<f64>::from(self.property_and_equipment_net));
        crate::lines::push(&mut v, "FinanceLeaseRightOfUseAsset", None, "Finance lease right-of-use assets", Option::<f64>::from(self.finance_lease_right_of_use_asset));
        crate::lines::push(&mut v, "IntangibleAssetsNetExcludingGoodwill", None, "Intangible assets, net", Option::<f64>::from(self.intangible_assets_net));
        crate::lines::push(&mut v, "CryptoAssetFairValueNoncurrent", None, "Digital assets", Option::<f64>::from(self.digital_assets));
        crate::lines::push(&mut v, "Goodwill", None, "Goodwill", Option::<f64>::from(self.goodwill));
        crate::lines::push(&mut v, "DeferredIncomeTaxAssetsNet", None, "Deferred tax assets", Option::<f64>::from(self.deferred_income_tax_assets));
        crate::lines::push(&mut v, "OtherAssetsNoncurrent", None, "Other assets", Option::<f64>::from(self.other_assets));
        crate::lines::push(&mut v, "Assets", None, "Total assets", Option::<f64>::from(self.total_assets));
        crate::lines::push(&mut v, "AccountsPayableCurrent", None, "Accounts payable", Option::<f64>::from(self.accounts_payable));
        crate::lines::push(&mut v, "ContractWithCustomerLiabilityCurrent", None, "Deferred revenue, current", Option::<f64>::from(self.deferred_revenue));
        crate::lines::push(&mut v, "LongTermDebtAndCapitalLeaseObligationsCurrent", None, "Debt and finance leases, current (related party of $2,039 and $455 at June 30, 2026 and December 31, 2025, respectively)", Option::<f64>::from(self.long_term_debt_and_capital_lease_obligations_current));
        crate::lines::push(&mut v, "AccruedLiabilitiesCurrent", None, "Accrued expenses and other current liabilities", Option::<f64>::from(self.accrued_and_other_current_liabilities));
        crate::lines::push(&mut v, "LiabilitiesCurrent", None, "Total current liabilities", Option::<f64>::from(self.total_current_liabilities));
        crate::lines::push(&mut v, "ContractWithCustomerLiabilityNoncurrent", None, "Deferred revenue, net of current", Option::<f64>::from(self.deferred_revenue_net_of_current_portion));
        crate::lines::push(&mut v, "LongTermDebtAndCapitalLeaseObligations", None, "Debt and finance leases, net of current (related party of $11,290 and $4,052 at June 30, 2026 and December 31, 2025, respectively)", Option::<f64>::from(self.long_term_debt_and_capital_lease_obligations));
        crate::lines::push(&mut v, "OtherLiabilitiesNoncurrent", None, "Other liabilities", Option::<f64>::from(self.other_long_term_liabilities));
        crate::lines::push(&mut v, "Liabilities", None, "Total liabilities", Option::<f64>::from(self.total_liabilities));
        crate::lines::push(&mut v, "TemporaryEquityCarryingAmountAttributableToParent", None, "Redeemable convertible preferred stock, par value $0.001; - and 2,351 shares issued; - and 2,046 shares outstanding as of June 30, 2026 and December 31, 2025, respectively", Option::<f64>::from(self.temporary_equity_carrying_amount_attributable_to_parent));
        crate::lines::push(&mut v, "PreferredStockValue", None, "Preferred stock, par value $0.001; - shares issued and outstanding as of June 30, 2026 and December 31, 2025, respectively", Option::<f64>::from(self.preferred_stock_value));
        crate::lines::push(&mut v, "AdditionalPaidInCapital", None, "Additional paid-in capital", Option::<f64>::from(self.additional_paid_in_capital));
        crate::lines::push(&mut v, "RetainedEarningsAccumulatedDeficit", None, "Accumulated deficit", Option::<f64>::from(self.retained_earnings_accumulated_deficit));
        crate::lines::push(&mut v, "AccumulatedOtherComprehensiveIncomeLossNetOfTax", None, "Accumulated other comprehensive income", Option::<f64>::from(self.accumulated_other_comprehensive_income_loss_net_of_tax));
        crate::lines::push(&mut v, "StockholdersEquity", None, "Total shareholders' equity", Option::<f64>::from(self.stockholders_equity));
        crate::lines::push(&mut v, "LiabilitiesAndStockholdersEquity", None, "Total liabilities, redeemable convertible preferred stock, and shareholders' equity", Option::<f64>::from(self.liabilities_and_stockholders_equity));
        crate::lines::push(&mut v, "CommonStockValue", Some("CommonClassA"), "Common stock", Option::<f64>::from(self.common_stock_value_common_class_a));
        crate::lines::push(&mut v, "CommonStockValue", Some("CommonClassB"), "Common stock", Option::<f64>::from(self.common_stock_value_common_class_b));
        crate::lines::push(&mut v, "CommonStockValue", Some("CommonClassC"), "Common stock", Option::<f64>::from(self.common_stock_value_common_class_c));
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub net_income: f64,
    pub depreciation_and_amoritization: f64,
    pub stock_based_compensation_expense: f64,
    pub deferred_income_taxes_and_tax_credits: f64,
    pub crypto_asset_unrealized_gain_loss_nonoperating: f64,
    pub gains_losses_on_extinguishment_of_debt: f64,
    pub other_noncash_income_expense: f64,
    pub increase_decrease_in_accounts_receivable: f64,
    pub change_in_inventories: f64,
    pub increase_decrease_in_prepaid_deferred_expense_and_other_assets: f64,
    pub change_in_accounts_payable: f64,
    pub increase_decrease_in_contract_with_customer_liability: f64,
    pub increase_decrease_in_other_operating_liabilities: f64,
    pub net_cash_provided_by_operating_activities: f64,
    pub purchases_related_to_property_and_equipment_and_intangible_assets: f64,
    pub interest_paid_capitalized: f64,
    pub proceeds_from_product_rebates: f64,
    pub payments_to_acquire_marketable_securities: f64,
    pub proceeds_from_maturity_of_marketable_securities: f64,
    pub proceeds_from_sale_of_marketable_securities: f64,
    pub payments_to_acquire_intangible_assets: f64,
    pub payments_for_proceeds_from_other_investing_activities: f64,
    pub net_cash_used_in_investing_activities: f64,
    pub finance_lease_principal_payments: f64,
    pub proceeds_from_issuance_of_long_term_debt: f64,
    pub payments_of_debt_issuance_costs: f64,
    pub repayments_of_long_term_debt: f64,
    pub payments_of_debt_extinguishment_costs: f64,
    pub proceeds_from_issuance_of_capital_stock_net_of_issuance_costs: f64,
    pub proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans_including_stock_options: f64,
    pub payments_for_repurchase_of_equity: f64,
    pub payments_related_to_tax_withholding_for_share_based_compensation: f64,
    pub proceeds_from_issuance_initial_public_offering: f64,
    pub net_cash_used_in_financing_activities: f64,
    pub effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_including_disposal_group_and_discontinued_operations: f64,
    pub change_in_cash_and_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: f64,
    pub cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_and_cash_equivalents_and_restricted_cash_end_of_the_period: f64,
    pub interest_paid_net: f64,
    pub income_taxes_paid_net: f64,
    pub employee_service_share_based_compensation_allocation_of_recognized_period_costs_capitalized_amount: f64,
    pub capital_expenditures_incurred_but_not_yet_paid: f64,
    pub capital_expenditures_incurred_but_not_yet_paid_long_term_debt: f64,
    pub unrealized_gain_loss_on_investments_in_unconsolidated_affiliates: Option<f64>,
    pub cash_acquired_from_acquisition: Option<f64>,
    pub other_significant_noncash_transaction_value_of_consideration_given1: Option<f64>,
    pub gain_loss_on_sales_of_assets_and_asset_impairment_charges: Option<f64>,
    pub payments_to_acquire_equity_method_investments: Option<f64>,
}

crate::impl_reported! {
    CashFlowStatement,
    [
        NetIncome => field net_income,
        DepreciationAndAmoritization => field depreciation_and_amoritization,
        StockBasedCompensationExpense => field stock_based_compensation_expense,
        GainsLossesOnExtinguishmentOfDebt => field gains_losses_on_extinguishment_of_debt,
        ChangeInInventories => field change_in_inventories,
        ChangeInAccountsPayable => field change_in_accounts_payable,
        NetCashProvidedByOperatingActivities => field net_cash_provided_by_operating_activities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field purchases_related_to_property_and_equipment_and_intangible_assets,
        NetCashUsedInInvestingActivities => field net_cash_used_in_investing_activities,
        NetCashUsedInFinancingActivities => field net_cash_used_in_financing_activities,
        ChangeInCashAndCashEquivalents => field change_in_cash_and_cash_equivalents,
    ]
}

impl crate::lines::Lines for CashFlowStatement {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<crate::lines::Line> {
        let mut v = Vec::new();
        crate::lines::push(&mut v, "NetIncomeLoss", None, "Net loss", Option::<f64>::from(self.net_income));
        crate::lines::push(&mut v, "DepreciationDepletionAndAmortization", None, "Depreciation and amortization", Option::<f64>::from(self.depreciation_and_amoritization));
        crate::lines::push(&mut v, "ShareBasedCompensation", None, "Share-based compensation", Option::<f64>::from(self.stock_based_compensation_expense));
        crate::lines::push(&mut v, "DeferredIncomeTaxesAndTaxCredits", None, "Deferred income taxes", Option::<f64>::from(self.deferred_income_taxes_and_tax_credits));
        crate::lines::push(&mut v, "CryptoAssetUnrealizedGainLossNonoperating", None, "Unrealized (gain) loss on digital assets", Option::<f64>::from(self.crypto_asset_unrealized_gain_loss_nonoperating));
        crate::lines::push(&mut v, "GainsLossesOnExtinguishmentOfDebt", None, "Loss on extinguishment", Option::<f64>::from(self.gains_losses_on_extinguishment_of_debt));
        crate::lines::push(&mut v, "OtherNoncashIncomeExpense", None, "Other", Option::<f64>::from(self.other_noncash_income_expense));
        crate::lines::push(&mut v, "IncreaseDecreaseInAccountsReceivable", None, "Accounts receivable", Option::<f64>::from(self.increase_decrease_in_accounts_receivable));
        crate::lines::push(&mut v, "IncreaseDecreaseInInventories", None, "Inventory", Option::<f64>::from(self.change_in_inventories));
        crate::lines::push(&mut v, "IncreaseDecreaseInPrepaidDeferredExpenseAndOtherAssets", None, "Prepaid expenses and other assets", Option::<f64>::from(self.increase_decrease_in_prepaid_deferred_expense_and_other_assets));
        crate::lines::push(&mut v, "IncreaseDecreaseInAccountsPayable", None, "Accounts payable", Option::<f64>::from(self.change_in_accounts_payable));
        crate::lines::push(&mut v, "IncreaseDecreaseInContractWithCustomerLiability", None, "Deferred revenue", Option::<f64>::from(self.increase_decrease_in_contract_with_customer_liability));
        crate::lines::push(&mut v, "IncreaseDecreaseInOtherOperatingLiabilities", None, "Other liabilities", Option::<f64>::from(self.increase_decrease_in_other_operating_liabilities));
        crate::lines::push(&mut v, "NetCashProvidedByUsedInOperatingActivities", None, "Net cash provided by operating activities", Option::<f64>::from(self.net_cash_provided_by_operating_activities));
        crate::lines::push(&mut v, "PaymentsToAcquirePropertyPlantAndEquipment", None, "Purchases of property, plant, and equipment (related party of $329 and $101 for June 30, 2026 and 2025, respectively)", Option::<f64>::from(self.purchases_related_to_property_and_equipment_and_intangible_assets));
        crate::lines::push(&mut v, "InterestPaidCapitalized", None, "Capitalized interest", Option::<f64>::from(self.interest_paid_capitalized));
        crate::lines::push(&mut v, "spcx:ProceedsFromProductRebates", None, "Proceeds from product rebates", Option::<f64>::from(self.proceeds_from_product_rebates));
        crate::lines::push(&mut v, "PaymentsToAcquireMarketableSecurities", None, "Purchases of marketable securities", Option::<f64>::from(self.payments_to_acquire_marketable_securities));
        crate::lines::push(&mut v, "spcx:ProceedsFromMaturityOfMarketableSecurities", None, "Maturities of marketable securities", Option::<f64>::from(self.proceeds_from_maturity_of_marketable_securities));
        crate::lines::push(&mut v, "spcx:ProceedsFromSaleOfMarketableSecurities", None, "Proceeds from sales of marketable securities", Option::<f64>::from(self.proceeds_from_sale_of_marketable_securities));
        crate::lines::push(&mut v, "PaymentsToAcquireIntangibleAssets", None, "Payments for intangible assets", Option::<f64>::from(self.payments_to_acquire_intangible_assets));
        crate::lines::push(&mut v, "PaymentsForProceedsFromOtherInvestingActivities", None, "Other investing activities, net", Option::<f64>::from(self.payments_for_proceeds_from_other_investing_activities));
        crate::lines::push(&mut v, "NetCashProvidedByUsedInInvestingActivities", None, "Net cash used in investing activities", Option::<f64>::from(self.net_cash_used_in_investing_activities));
        crate::lines::push(&mut v, "FinanceLeasePrincipalPayments", None, "Principal repayments on finance leases", Option::<f64>::from(self.finance_lease_principal_payments));
        crate::lines::push(&mut v, "ProceedsFromIssuanceOfLongTermDebt", None, "Proceeds from debt and other financing obligations", Option::<f64>::from(self.proceeds_from_issuance_of_long_term_debt));
        crate::lines::push(&mut v, "PaymentsOfDebtIssuanceCosts", None, "Payment of debt issuance costs", Option::<f64>::from(self.payments_of_debt_issuance_costs));
        crate::lines::push(&mut v, "RepaymentsOfLongTermDebt", None, "Repayments on debt and other financing obligations", Option::<f64>::from(self.repayments_of_long_term_debt));
        crate::lines::push(&mut v, "PaymentsOfDebtExtinguishmentCosts", None, "Payment of debt extinguishment premium", Option::<f64>::from(self.payments_of_debt_extinguishment_costs));
        crate::lines::push(&mut v, "spcx:ProceedsFromIssuanceOfCapitalStockNetOfIssuanceCosts", None, "Proceeds from issuance of capital stock, net of issuance costs", Option::<f64>::from(self.proceeds_from_issuance_of_capital_stock_net_of_issuance_costs));
        crate::lines::push(&mut v, "ProceedsFromIssuanceOfSharesUnderIncentiveAndShareBasedCompensationPlansIncludingStockOptions", None, "Proceeds from employee equity award plans", Option::<f64>::from(self.proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans_including_stock_options));
        crate::lines::push(&mut v, "PaymentsForRepurchaseOfEquity", None, "Payments for repurchase of common and redeemable convertible preferred stock", Option::<f64>::from(self.payments_for_repurchase_of_equity));
        crate::lines::push(&mut v, "PaymentsRelatedToTaxWithholdingForShareBasedCompensation", None, "Taxes paid related to net share settlement of equity awards", Option::<f64>::from(self.payments_related_to_tax_withholding_for_share_based_compensation));
        crate::lines::push(&mut v, "ProceedsFromIssuanceInitialPublicOffering", None, "Proceeds from IPO, net of underwriting commissions and offering costs", Option::<f64>::from(self.proceeds_from_issuance_initial_public_offering));
        crate::lines::push(&mut v, "NetCashProvidedByUsedInFinancingActivities", None, "Net cash provided by financing activities", Option::<f64>::from(self.net_cash_used_in_financing_activities));
        crate::lines::push(&mut v, "EffectOfExchangeRateOnCashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsIncludingDisposalGroupAndDiscontinuedOperations", None, "Effect of exchange rate changes on cash and cash equivalents", Option::<f64>::from(self.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_including_disposal_group_and_discontinued_operations));
        crate::lines::push(&mut v, "CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsPeriodIncreaseDecreaseIncludingExchangeRateEffect", None, "Net change in cash and cash equivalents and restricted cash", Option::<f64>::from(self.change_in_cash_and_cash_equivalents));
        crate::lines::push(&mut v, "CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalents", None, "Cash and cash equivalents and restricted cash, beginning of the period", Option::<f64>::from(self.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents));
        crate::lines::push(&mut v, "CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalents", None, "Cash and cash equivalents and restricted cash, end of the period", Option::<f64>::from(self.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_and_cash_equivalents_and_restricted_cash_end_of_the_period));
        crate::lines::push(&mut v, "InterestPaidNet", None, "Interest, net of interest capitalized", Option::<f64>::from(self.interest_paid_net));
        crate::lines::push(&mut v, "IncomeTaxesPaidNet", None, "Income taxes, net", Option::<f64>::from(self.income_taxes_paid_net));
        crate::lines::push(&mut v, "EmployeeServiceShareBasedCompensationAllocationOfRecognizedPeriodCostsCapitalizedAmount", None, "Share-based compensation capitalized in property, plant, and equipment, net", Option::<f64>::from(self.employee_service_share_based_compensation_allocation_of_recognized_period_costs_capitalized_amount));
        crate::lines::push(&mut v, "CapitalExpendituresIncurredButNotYetPaid", None, "Purchases of property, plant, and equipment included in accrued expenses and accounts payable", Option::<f64>::from(self.capital_expenditures_incurred_but_not_yet_paid));
        crate::lines::push(&mut v, "spcx:CapitalExpendituresIncurredButNotYetPaidLongTermDebt", None, "Purchases of property, plant, and equipment financed by other financings", Option::<f64>::from(self.capital_expenditures_incurred_but_not_yet_paid_long_term_debt));
        crate::lines::push(&mut v, "spcx:UnrealizedGainLossOnInvestmentsInUnconsolidatedAffiliates", None, "Unrealized gain on investments in unconsolidated affiliates, net", Option::<f64>::from(self.unrealized_gain_loss_on_investments_in_unconsolidated_affiliates));
        crate::lines::push(&mut v, "CashAcquiredFromAcquisition", None, "Cash received from acquisition of businesses", Option::<f64>::from(self.cash_acquired_from_acquisition));
        crate::lines::push(&mut v, "OtherSignificantNoncashTransactionValueOfConsiderationGiven1", None, "Acquisition of businesses through issuance of shares", Option::<f64>::from(self.other_significant_noncash_transaction_value_of_consideration_given1));
        crate::lines::push(&mut v, "GainLossOnSalesOfAssetsAndAssetImpairmentCharges", None, "Impairment and loss on disposal of fixed assets, net", Option::<f64>::from(self.gain_loss_on_sales_of_assets_and_asset_impairment_charges));
        crate::lines::push(&mut v, "PaymentsToAcquireEquityMethodInvestments", None, "Investments in unconsolidated affiliates", Option::<f64>::from(self.payments_to_acquire_equity_method_investments));
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenueBySegment {
    pub date: NaiveDate,
    pub p: Period,
    pub revenue: f64,
    pub revenue_space: f64,
    pub revenue_connectivity: f64,
    pub revenue_product: f64,
    pub revenue_service: f64,
    pub revenue_launch_services: f64,
    pub revenue_launch_and_development: f64,
    pub revenue_consumer: f64,
    pub revenue_enterprise_and_government: f64,
    pub revenue_advertising: f64,
    pub revenue_si: Option<f64>,
    pub revenue_si_solutions_and_infrastructure: Option<f64>,
    pub revenue_ai: Option<f64>,
    pub revenue_ai_solutions_and_infrastructure: Option<f64>,
}

crate::impl_reported! {
    RevenueBySegment,
    [
        Revenue => field revenue,
    ]
}

impl crate::lines::Lines for RevenueBySegment {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<crate::lines::Line> {
        let mut v = Vec::new();
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", None, "Total revenues", Option::<f64>::from(self.revenue));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Space"), "Total revenues", Option::<f64>::from(self.revenue_space));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Connectivity"), "Total revenues", Option::<f64>::from(self.revenue_connectivity));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Product"), "Total revenues", Option::<f64>::from(self.revenue_product));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Service"), "Total revenues", Option::<f64>::from(self.revenue_service));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("LaunchServices"), "Total revenues", Option::<f64>::from(self.revenue_launch_services));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("LaunchAndDevelopment"), "Total revenues", Option::<f64>::from(self.revenue_launch_and_development));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Consumer"), "Total revenues", Option::<f64>::from(self.revenue_consumer));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("EnterpriseAndGovernment"), "Total revenues", Option::<f64>::from(self.revenue_enterprise_and_government));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("Advertising"), "Total revenues", Option::<f64>::from(self.revenue_advertising));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("SI"), "Total revenues", Option::<f64>::from(self.revenue_si));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("SISolutionsAndInfrastructure"), "Total revenues", Option::<f64>::from(self.revenue_si_solutions_and_infrastructure));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("AI"), "Total revenues", Option::<f64>::from(self.revenue_ai));
        crate::lines::push(&mut v, "RevenueFromContractWithCustomerExcludingAssessedTax", Some("AISolutionsAndInfrastructure"), "Total revenues", Option::<f64>::from(self.revenue_ai_solutions_and_infrastructure));
        v
    }
}

/// Each filing's IncomeStatement, oldest first, by element (perl/elemental.pl).
pub fn income_statements() -> &'static [IncomeStatement] {
    static ALL: &[IncomeStatement] = &[
        IncomeStatement {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            p: crate::Period::ThreeMonths,
            revenue: 7_814_000_000.0,
            cost_of_revenue: 3_495_000_000.0,
            research_and_development: 3_548_000_000.0,
            sales_general_and_administrative: 912_000_000.0,
            restructuring_and_other: 2_000_000.0,
            impairment_of_long_lived_assets_held_for_use: 0.0,
            costs_and_expenses: 7_957_000_000.0,
            operating_income: -143_000_000.0,
            interest_expense: -629_000_000.0,
            interest_income: 340_000_000.0,
            other_income_net: -86_000_000.0,
            income_before_income_tax: -518_000_000.0,
            income_tax_expense: 23_000_000.0,
            net_income_loss: -541_000_000.0,
            net_income: -541_000_000.0,
            net_income_loss_available_to_common_stockholders_diluted: -541_000_000.0,
        },
        IncomeStatement {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(),
            p: crate::Period::ThreeMonths,
            revenue: 14_575_000_000.0,
            cost_of_revenue: 5_478_000_000.0,
            research_and_development: 4_596_000_000.0,
            sales_general_and_administrative: 1_707_000_000.0,
            restructuring_and_other: 3_000_000.0,
            impairment_of_long_lived_assets_held_for_use: 0.0,
            costs_and_expenses: 11_784_000_000.0,
            operating_income: 2_791_000_000.0,
            interest_expense: -675_000_000.0,
            interest_income: 873_000_000.0,
            other_income_net: 1_025_000_000.0,
            income_before_income_tax: 4_014_000_000.0,
            income_tax_expense: -390_000_000.0,
            net_income_loss: 4_404_000_000.0,
            net_income: 4_404_000_000.0,
            net_income_loss_available_to_common_stockholders_diluted: 4_404_000_000.0,
        },
    ];
    ALL
}

/// Each filing's BalanceSheet, oldest first, by element (perl/elemental.pl).
pub fn balance_sheets() -> &'static [BalanceSheet] {
    static ALL: &[BalanceSheet] = &[
        BalanceSheet {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            cash_and_cash_equivalents: 93_522_000_000.0,
            marketable_securities: 6_487_000_000.0,
            accounts_receivable_net: 3_596_000_000.0,
            inventories: 2_718_000_000.0,
            prepaid_expenses_and_other_current_assets: 1_724_000_000.0,
            total_current_assets: 108_047_000_000.0,
            property_and_equipment_net: 65_736_000_000.0,
            finance_lease_right_of_use_asset: 1_118_000_000.0,
            intangible_assets_net: 1_318_000_000.0,
            digital_assets: 1_098_000_000.0,
            goodwill: 11_645_000_000.0,
            deferred_income_tax_assets: 354_000_000.0,
            other_assets: 3_454_000_000.0,
            total_assets: 192_770_000_000.0,
            accounts_payable: 8_243_000_000.0,
            deferred_revenue: 7_977_000_000.0,
            long_term_debt_and_capital_lease_obligations_current: 2_525_000_000.0,
            accrued_and_other_current_liabilities: 2_377_000_000.0,
            total_current_liabilities: 21_122_000_000.0,
            deferred_revenue_net_of_current_portion: 6_309_000_000.0,
            long_term_debt_and_capital_lease_obligations: 36_839_000_000.0,
            other_long_term_liabilities: 1_276_000_000.0,
            total_liabilities: 65_546_000_000.0,
            temporary_equity_carrying_amount_attributable_to_parent: 0.0,
            preferred_stock_value: 0.0,
            additional_paid_in_capital: 167_344_000_000.0,
            retained_earnings_accumulated_deficit: -41_852_000_000.0,
            accumulated_other_comprehensive_income_loss_net_of_tax: 1_719_000_000.0,
            stockholders_equity: 127_224_000_000.0,
            liabilities_and_stockholders_equity: 192_770_000_000.0,
            common_stock_value_common_class_a: 7_000_000.0,
            common_stock_value_common_class_b: 6_000_000.0,
            common_stock_value_common_class_c: 0.0,
        },
        BalanceSheet {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(),
            cash_and_cash_equivalents: 51_294_000_000.0,
            marketable_securities: 38_561_000_000.0,
            accounts_receivable_net: 4_772_000_000.0,
            inventories: 2_891_000_000.0,
            prepaid_expenses_and_other_current_assets: 3_457_000_000.0,
            total_current_assets: 100_975_000_000.0,
            property_and_equipment_net: 89_483_000_000.0,
            finance_lease_right_of_use_asset: 1_040_000_000.0,
            intangible_assets_net: 6_354_000_000.0,
            digital_assets: 1_573_000_000.0,
            goodwill: 48_423_000_000.0,
            deferred_income_tax_assets: 388_000_000.0,
            other_assets: 5_809_000_000.0,
            total_assets: 254_045_000_000.0,
            accounts_payable: 13_259_000_000.0,
            deferred_revenue: 10_784_000_000.0,
            long_term_debt_and_capital_lease_obligations_current: 2_698_000_000.0,
            accrued_and_other_current_liabilities: 5_997_000_000.0,
            total_current_liabilities: 32_738_000_000.0,
            deferred_revenue_net_of_current_portion: 6_736_000_000.0,
            long_term_debt_and_capital_lease_obligations: 36_146_000_000.0,
            other_long_term_liabilities: 1_657_000_000.0,
            total_liabilities: 77_277_000_000.0,
            temporary_equity_carrying_amount_attributable_to_parent: 0.0,
            preferred_stock_value: 0.0,
            additional_paid_in_capital: 212_539_000_000.0,
            retained_earnings_accumulated_deficit: -37_448_000_000.0,
            accumulated_other_comprehensive_income_loss_net_of_tax: 1_664_000_000.0,
            stockholders_equity: 176_768_000_000.0,
            liabilities_and_stockholders_equity: 254_045_000_000.0,
            common_stock_value_common_class_a: 8_000_000.0,
            common_stock_value_common_class_b: 5_000_000.0,
            common_stock_value_common_class_c: 0.0,
        },
    ];
    ALL
}

/// Each filing's CashFlowStatement, oldest first, by element (perl/elemental.pl).
pub fn cash_flow_statements() -> &'static [CashFlowStatement] {
    static ALL: &[CashFlowStatement] = &[
        CashFlowStatement {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            p: crate::Period::SixMonths,
            net_income: -4_817_000_000.0,
            depreciation_and_amoritization: 5_290_000_000.0,
            stock_based_compensation_expense: 1_470_000_000.0,
            deferred_income_taxes_and_tax_credits: -9_000_000.0,
            crypto_asset_unrealized_gain_loss_nonoperating: 539_000_000.0,
            gains_losses_on_extinguishment_of_debt: 1_545_000_000.0,
            other_noncash_income_expense: -72_000_000.0,
            increase_decrease_in_accounts_receivable: -2_003_000_000.0,
            change_in_inventories: -827_000_000.0,
            increase_decrease_in_prepaid_deferred_expense_and_other_assets: 102_000_000.0,
            change_in_accounts_payable: -88_000_000.0,
            increase_decrease_in_contract_with_customer_liability: 2_169_000_000.0,
            increase_decrease_in_other_operating_liabilities: 127_000_000.0,
            net_cash_provided_by_operating_activities: 3_466_000_000.0,
            purchases_related_to_property_and_equipment_and_intangible_assets: -28_476_000_000.0,
            interest_paid_capitalized: -20_000_000.0,
            proceeds_from_product_rebates: 1_195_000_000.0,
            payments_to_acquire_marketable_securities: -13_630_000_000.0,
            proceeds_from_maturity_of_marketable_securities: 7_248_000_000.0,
            proceeds_from_sale_of_marketable_securities: 0.0,
            payments_to_acquire_intangible_assets: -856_000_000.0,
            payments_for_proceeds_from_other_investing_activities: 52_000_000.0,
            net_cash_used_in_investing_activities: -34_487_000_000.0,
            finance_lease_principal_payments: -173_000_000.0,
            proceeds_from_issuance_of_long_term_debt: 51_812_000_000.0,
            payments_of_debt_issuance_costs: -124_000_000.0,
            repayments_of_long_term_debt: -39_396_000_000.0,
            payments_of_debt_extinguishment_costs: -1_153_000_000.0,
            proceeds_from_issuance_of_capital_stock_net_of_issuance_costs: 8_319_000_000.0,
            proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans_including_stock_options: 316_000_000.0,
            payments_for_repurchase_of_equity: -4_426_000_000.0,
            payments_related_to_tax_withholding_for_share_based_compensation: -559_000_000.0,
            proceeds_from_issuance_initial_public_offering: 85_675_000_000.0,
            net_cash_used_in_financing_activities: 100_291_000_000.0,
            effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_including_disposal_group_and_discontinued_operations: -42_000_000.0,
            change_in_cash_and_cash_equivalents: 69_228_000_000.0,
            cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: 25_124_000_000.0,
            cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_and_cash_equivalents_and_restricted_cash_end_of_the_period: 94_352_000_000.0,
            interest_paid_net: 1_667_000_000.0,
            income_taxes_paid_net: 35_000_000.0,
            employee_service_share_based_compensation_allocation_of_recognized_period_costs_capitalized_amount: 110_000_000.0,
            capital_expenditures_incurred_but_not_yet_paid: 5_513_000_000.0,
            capital_expenditures_incurred_but_not_yet_paid_long_term_debt: 3_921_000_000.0,
            unrealized_gain_loss_on_investments_in_unconsolidated_affiliates: None,
            cash_acquired_from_acquisition: None,
            other_significant_noncash_transaction_value_of_consideration_given1: None,
            gain_loss_on_sales_of_assets_and_asset_impairment_charges: Some(40_000_000.0),
            payments_to_acquire_equity_method_investments: Some(0.0),
        },
        CashFlowStatement {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(),
            p: crate::Period::NineMonths,
            net_income: -413_000_000.0,
            depreciation_and_amoritization: 8_934_000_000.0,
            stock_based_compensation_expense: 3_833_000_000.0,
            deferred_income_taxes_and_tax_credits: -455_000_000.0,
            crypto_asset_unrealized_gain_loss_nonoperating: 64_000_000.0,
            gains_losses_on_extinguishment_of_debt: 1_545_000_000.0,
            other_noncash_income_expense: -254_000_000.0,
            increase_decrease_in_accounts_receivable: -2_882_000_000.0,
            change_in_inventories: -1_381_000_000.0,
            increase_decrease_in_prepaid_deferred_expense_and_other_assets: -1_305_000_000.0,
            change_in_accounts_payable: -970_000_000.0,
            increase_decrease_in_contract_with_customer_liability: 4_922_000_000.0,
            increase_decrease_in_other_operating_liabilities: 1_991_000_000.0,
            net_cash_provided_by_operating_activities: 13_097_000_000.0,
            purchases_related_to_property_and_equipment_and_intangible_assets: -48_069_000_000.0,
            interest_paid_capitalized: -20_000_000.0,
            proceeds_from_product_rebates: 1_372_000_000.0,
            payments_to_acquire_marketable_securities: -46_834_000_000.0,
            proceeds_from_maturity_of_marketable_securities: 9_158_000_000.0,
            proceeds_from_sale_of_marketable_securities: 77_000_000.0,
            payments_to_acquire_intangible_assets: -866_000_000.0,
            payments_for_proceeds_from_other_investing_activities: 57_000_000.0,
            net_cash_used_in_investing_activities: -84_611_000_000.0,
            finance_lease_principal_payments: -270_000_000.0,
            proceeds_from_issuance_of_long_term_debt: 51_834_000_000.0,
            payments_of_debt_issuance_costs: -124_000_000.0,
            repayments_of_long_term_debt: -39_845_000_000.0,
            payments_of_debt_extinguishment_costs: -1_153_000_000.0,
            proceeds_from_issuance_of_capital_stock_net_of_issuance_costs: 8_319_000_000.0,
            proceeds_from_issuance_of_shares_under_incentive_and_share_based_compensation_plans_including_stock_options: 368_000_000.0,
            payments_for_repurchase_of_equity: -4_426_000_000.0,
            payments_related_to_tax_withholding_for_share_based_compensation: -559_000_000.0,
            proceeds_from_issuance_initial_public_offering: 85_675_000_000.0,
            net_cash_used_in_financing_activities: 99_819_000_000.0,
            effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_including_disposal_group_and_discontinued_operations: -43_000_000.0,
            change_in_cash_and_cash_equivalents: 28_262_000_000.0,
            cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents: 25_124_000_000.0,
            cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_and_cash_equivalents_and_restricted_cash_end_of_the_period: 53_386_000_000.0,
            interest_paid_net: 2_078_000_000.0,
            income_taxes_paid_net: 66_000_000.0,
            employee_service_share_based_compensation_allocation_of_recognized_period_costs_capitalized_amount: 160_000_000.0,
            capital_expenditures_incurred_but_not_yet_paid: 11_827_000_000.0,
            capital_expenditures_incurred_but_not_yet_paid_long_term_debt: 3_921_000_000.0,
            unrealized_gain_loss_on_investments_in_unconsolidated_affiliates: Some(-532_000_000.0),
            cash_acquired_from_acquisition: Some(514_000_000.0),
            other_significant_noncash_transaction_value_of_consideration_given1: Some(42_723_000_000.0),
            gain_loss_on_sales_of_assets_and_asset_impairment_charges: None,
            payments_to_acquire_equity_method_investments: None,
        },
    ];
    ALL
}

/// Each filing's RevenueBySegment, oldest first, by element (perl/elemental.pl).
pub fn revenue_by_segment() -> &'static [RevenueBySegment] {
    static ALL: &[RevenueBySegment] = &[
        RevenueBySegment {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            p: crate::Period::ThreeMonths,
            revenue: 7_814_000_000.0,
            revenue_space: 962_000_000.0,
            revenue_connectivity: 4_291_000_000.0,
            revenue_product: 461_000_000.0,
            revenue_service: 7_353_000_000.0,
            revenue_launch_services: 648_000_000.0,
            revenue_launch_and_development: 314_000_000.0,
            revenue_consumer: 2_485_000_000.0,
            revenue_enterprise_and_government: 1_806_000_000.0,
            revenue_advertising: 367_000_000.0,
            revenue_si: None,
            revenue_si_solutions_and_infrastructure: None,
            revenue_ai: Some(2_561_000_000.0),
            revenue_ai_solutions_and_infrastructure: Some(2_194_000_000.0),
        },
        RevenueBySegment {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(),
            p: crate::Period::ThreeMonths,
            revenue: 14_575_000_000.0,
            revenue_space: 1_767_000_000.0,
            revenue_connectivity: 5_248_000_000.0,
            revenue_product: 771_000_000.0,
            revenue_service: 13_804_000_000.0,
            revenue_launch_services: 1_130_000_000.0,
            revenue_launch_and_development: 637_000_000.0,
            revenue_consumer: 3_121_000_000.0,
            revenue_enterprise_and_government: 2_127_000_000.0,
            revenue_advertising: 538_000_000.0,
            revenue_si: Some(7_560_000_000.0),
            revenue_si_solutions_and_infrastructure: Some(7_022_000_000.0),
            revenue_ai: None,
            revenue_ai_solutions_and_infrastructure: None,
        },
    ];
    ALL
}
