//! The XBRL elements EDGAR's filings report items with, from the US GAAP
//! taxonomy (FASB's; written without their "us-gaap_" prefix), IFRS's
//! ("ifrs-full_", foreign private issuers' 20-F and 40-F) and SEC's cover
//! page ("dei_"). A company's own elements are its module's (company.rs).

use crate::item::Item;

/// Each element, the item it reports, and its rank among that item's
/// elements: 0 for the first. Elements are listed most inclusive first, so
/// when a statement reports an item twice the total wins over a component
/// (Berkshire tags "Sales and service revenues" with the element other
/// companies use for total revenue, and its total with `Revenues`).
pub const ELEMENTS: &[(&str, Item, usize)] = &[
    ("CashAndCashEquivalentsAtCarryingValue", Item::CashAndCashEquivalents, 0),
    ("ifrs-full_CashAndCashEquivalents", Item::CashAndCashEquivalents, 1),
    ("MarketableSecuritiesCurrent", Item::MarketableSecurities, 0),
    ("AvailableForSaleSecuritiesCurrent", Item::MarketableSecurities, 1),
    ("DebtSecuritiesCurrent", Item::MarketableSecurities, 2),
    ("ShortTermInvestments", Item::MarketableSecurities, 3),
    ("AvailableForSaleSecuritiesDebtSecuritiesCurrent", Item::MarketableSecurities, 4),
    ("DebtSecuritiesAvailableForSaleExcludingAccruedInterestCurrent", Item::MarketableSecurities, 5),
    ("MarketableSecurities", Item::MarketableSecurities, 6),
    ("AccountsReceivableNetCurrent", Item::AccountsReceivableNet, 0),
    ("NontradeReceivablesCurrent", Item::VendorNonTradeReceivables, 0),
    ("InventoryNet", Item::Inventories, 0),
    ("ifrs-full_Inventories", Item::Inventories, 1),
    ("PrepaidExpenseAndOtherAssetsCurrent", Item::PrepaidExpensesAndOtherCurrentAssets, 0),
    ("OtherAssetsCurrent", Item::OtherCurrentAssets, 0),
    ("ifrs-full_OtherCurrentAssets", Item::OtherCurrentAssets, 1),
    ("AssetsCurrent", Item::TotalCurrentAssets, 0),
    ("ifrs-full_CurrentAssets", Item::TotalCurrentAssets, 1),
    ("PropertySubjectToOrAvailableForOperatingLeaseNet", Item::OperatingLeaseVehiclesNet, 0),
    ("DeferredCostsLeasingNetNoncurrent", Item::OperatingLeaseVehiclesNet, 1),
    ("NotesAndLoansReceivableNetCurrent", Item::FinanceReceivablesCurrent, 0),
    ("NotesAndLoansReceivableNetNoncurrent", Item::FinanceReceivablesNonCurrent, 0),
    ("PropertyPlantAndEquipmentNet", Item::PropertyAndEquipmentNet, 0),
    ("PropertyPlantAndEquipmentAndFinanceLeaseRightOfUseAssetAfterAccumulatedDepreciationAndAmortization", Item::PropertyAndEquipmentNet, 1),
    ("ifrs-full_PropertyPlantAndEquipment", Item::PropertyAndEquipmentNet, 2),
    ("OperatingLeaseRightOfUseAsset", Item::OperatingLeaseAssets, 0),
    ("ifrs-full_RightofuseAssets", Item::OperatingLeaseAssets, 1),
    ("Goodwill", Item::Goodwill, 0),
    ("CryptoAssetFairValueNoncurrent", Item::DigitalAssets, 0),
    ("IntangibleAssetsNetExcludingGoodwill", Item::IntangibleAssetsNet, 0),
    ("DeferredIncomeTaxAssetsNet", Item::DeferredIncomeTaxAssets, 0),
    ("DeferredTaxAssetsNetCurrent", Item::DeferredIncomeTaxAssets, 1),
    ("DeferredTaxAssetsLiabilitiesNetCurrent", Item::DeferredIncomeTaxAssets, 2),
    ("DeferredTaxAssetsLiabilitiesNetNoncurrent", Item::DeferredIncomeTaxAssets, 3),
    ("ifrs-full_DeferredTaxAssets", Item::DeferredIncomeTaxAssets, 4),
    ("OtherAssetsNoncurrent", Item::OtherAssets, 0),
    ("OtherAssets", Item::OtherAssets, 1),
    ("ifrs-full_OtherNoncurrentAssets", Item::OtherAssets, 2),
    ("AssetsNoncurrent", Item::TotalNonCurrentAssets, 0),
    ("ifrs-full_NoncurrentAssets", Item::TotalNonCurrentAssets, 1),
    ("Assets", Item::TotalAssets, 0),
    ("ifrs-full_Assets", Item::TotalAssets, 1),
    ("AccountsPayableCurrent", Item::AccountsPayable, 0),
    ("ifrs-full_TradeAndOtherCurrentPayablesToTradeSuppliers", Item::AccountsPayable, 1),
    ("AccruedLiabilitiesCurrent", Item::AccruedAndOtherCurrentLiabilities, 0),
    ("ContractWithCustomerLiabilityCurrent", Item::DeferredRevenue, 0),
    ("DeferredRevenueCurrent", Item::DeferredRevenue, 1),
    ("DebtCurrent", Item::ShortTermDebt, 0),
    ("LongTermDebtCurrent", Item::ShortTermDebt, 1),
    ("CommercialPaper", Item::CommercialPaper, 0),
    ("OtherLiabilitiesCurrent", Item::OtherCurrentLiabilities, 0),
    ("LiabilitiesCurrent", Item::TotalCurrentLiabilities, 0),
    ("ifrs-full_CurrentLiabilities", Item::TotalCurrentLiabilities, 1),
    ("LongTermDebtNoncurrent", Item::LongTermDebt, 0),
    ("LongTermDebt", Item::LongTermDebt, 1),
    ("ContractWithCustomerLiabilityNoncurrent", Item::DeferredRevenueNetOfCurrentPortion, 0),
    ("DeferredRevenueNoncurrent", Item::DeferredRevenueNetOfCurrentPortion, 1),
    ("OperatingLeaseLiabilityNoncurrent", Item::LongTermOperatingLeaseLiabilities, 0),
    ("OtherLiabilitiesNoncurrent", Item::OtherLongTermLiabilities, 0),
    ("LiabilitiesNoncurrent", Item::TotalNonCurrentLiabilities, 0),
    ("ifrs-full_NoncurrentLiabilities", Item::TotalNonCurrentLiabilities, 1),
    ("Liabilities", Item::TotalLiabilities, 0),
    ("ifrs-full_Liabilities", Item::TotalLiabilities, 1),
    ("StockholdersEquity", Item::StockholdersEquity, 0),
    ("StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest", Item::StockholdersEquity, 1),
    ("ifrs-full_EquityAttributableToOwnersOfParent", Item::StockholdersEquity, 2),
    ("ifrs-full_Equity", Item::StockholdersEquity, 3),
    ("Revenues", Item::Revenue, 0),
    ("RevenueFromContractWithCustomerExcludingAssessedTax", Item::Revenue, 1),
    ("SalesRevenueNet", Item::Revenue, 2),
    ("SalesRevenueGoodsNet", Item::Revenue, 3),
    ("ifrs-full_Revenue", Item::Revenue, 4),
    ("ifrs-full_RevenueFromContractsWithCustomers", Item::Revenue, 5),
    ("RevenueNotFromContractWithCustomer", Item::Revenue, 6),
    ("RevenuesNetOfInterestExpense", Item::Revenue, 7),
    ("RevenueFromContractWithCustomerIncludingAssessedTax", Item::Revenue, 8),
    ("RegulatedAndUnregulatedOperatingRevenue", Item::Revenue, 9),
    ("SalesRevenueServicesNet", Item::Revenue, 10),
    ("InterestIncomeExpenseNet", Item::NetInterestIncome, 0),
    ("ifrs-full_InterestRevenueExpense", Item::NetInterestIncome, 1),
    ("NoninterestIncome", Item::NoninterestIncome, 0),
    ("CostOfRevenue", Item::CostOfRevenue, 0),
    ("CostOfGoodsAndServicesSold", Item::CostOfRevenue, 1),
    ("CostOfGoodsSold", Item::CostOfRevenue, 2),
    ("ifrs-full_CostOfSales", Item::CostOfRevenue, 3),
    ("GrossProfit", Item::GrossProfit, 0),
    ("ifrs-full_GrossProfit", Item::GrossProfit, 1),
    ("ResearchAndDevelopmentExpense", Item::ResearchAndDevelopment, 0),
    ("ResearchAndDevelopmentExpenseExcludingAcquiredInProcessCost", Item::ResearchAndDevelopment, 1),
    ("ResearchAndDevelopmentExpenseSoftwareExcludingAcquiredInProcessCost", Item::ResearchAndDevelopment, 2),
    ("ifrs-full_ResearchAndDevelopmentExpense", Item::ResearchAndDevelopment, 3),
    ("SellingGeneralAndAdministrativeExpense", Item::SalesGeneralAndAdministrative, 0),
    ("OperatingExpenses", Item::TotalOperatingExpenses, 0),
    ("ifrs-full_OperatingExpenseExcludingCostOfSales", Item::TotalOperatingExpenses, 1),
    ("OperatingIncomeLoss", Item::OperatingIncome, 0),
    ("ifrs-full_ProfitLossFromOperatingActivities", Item::OperatingIncome, 1),
    ("InvestmentIncomeInterest", Item::InterestIncome, 0),
    ("ifrs-full_RevenueFromInterest", Item::InterestIncome, 1),
    ("InterestExpense", Item::InterestExpense, 0),
    ("InterestExpenseNonoperating", Item::InterestExpense, 1),
    ("OtherNonoperatingIncomeExpense", Item::OtherIncomeNet, 0),
    ("OtherNonoperatingIncome", Item::OtherIncomeNet, 1),
    ("NonoperatingIncomeExpense", Item::TotalOtherIncomeNet, 0),
    ("IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest", Item::IncomeBeforeIncomeTax, 0),
    ("IncomeLossFromContinuingOperationsBeforeIncomeTaxesMinorityInterestAndIncomeLossFromEquityMethodInvestments", Item::IncomeBeforeIncomeTax, 1),
    ("ifrs-full_ProfitLossBeforeTax", Item::IncomeBeforeIncomeTax, 2),
    ("IncomeTaxExpenseBenefit", Item::IncomeTaxExpense, 0),
    ("ifrs-full_IncomeTaxExpenseContinuingOperations", Item::IncomeTaxExpense, 1),
    ("NetIncomeLoss", Item::NetIncome, 0),
    ("ifrs-full_ProfitLossAttributableToOwnersOfParent", Item::NetIncome, 1),
    ("NetIncomeLossAvailableToCommonStockholdersBasic", Item::NetIncome, 2),
    ("ProfitLoss", Item::ProfitLoss, 0),
    ("ifrs-full_ProfitLoss", Item::ProfitLoss, 1),
    ("EarningsPerShareBasic", Item::EarningsPerShareBasic, 0),
    ("EarningsPerShareBasicAndDiluted", Item::EarningsPerShareBasic, 1),
    ("ifrs-full_BasicEarningsLossPerShare", Item::EarningsPerShareBasic, 2),
    ("EarningsPerShareDiluted", Item::EarningsPerShareDiluted, 0),
    ("ifrs-full_DilutedEarningsLossPerShare", Item::EarningsPerShareDiluted, 1),
    ("dei_EntityCommonStockSharesOutstanding", Item::SharesOutstanding, 0),
    ("WeightedAverageNumberOfSharesOutstandingBasic", Item::WeightedAverageSharesBasic, 0),
    ("WeightedAverageNumberOfShareOutstandingBasicAndDiluted", Item::WeightedAverageSharesBasic, 1),
    ("WeightedAverageNumberOfDilutedSharesOutstanding", Item::WeightedAverageSharesDiluted, 0),
    ("ShareBasedCompensation", Item::StockBasedCompensationExpense, 0),
    ("AllocatedShareBasedCompensationExpense", Item::StockBasedCompensationExpense, 1),
    ("ifrs-full_AdjustmentsForSharebasedPayments", Item::StockBasedCompensationExpense, 2),
    ("DepreciationDepletionAndAmortization", Item::DepreciationAndAmoritization, 0),
    ("DepreciationAmortizationAndAccretionNet", Item::DepreciationAndAmoritization, 1),
    ("DepreciationAndAmortization", Item::DepreciationAndAmoritization, 2),
    ("IncreaseDecreaseInInventories", Item::ChangeInInventories, 0),
    ("ifrs-full_AdjustmentsForDecreaseIncreaseInInventories", Item::ChangeInInventories, 1),
    ("IncreaseDecreaseInAccountsPayable", Item::ChangeInAccountsPayable, 0),
    ("NetCashProvidedByUsedInOperatingActivities", Item::NetCashProvidedByOperatingActivities, 0),
    ("NetCashProvidedByUsedInOperatingActivitiesContinuingOperations", Item::NetCashProvidedByOperatingActivities, 1),
    ("ifrs-full_CashFlowsFromUsedInOperatingActivities", Item::NetCashProvidedByOperatingActivities, 2),
    ("PaymentsToAcquirePropertyPlantAndEquipment", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets, 0),
    ("PaymentsToAcquireProductiveAssets", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets, 1),
    ("ifrs-full_PurchaseOfPropertyPlantAndEquipmentClassifiedAsInvestingActivities", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets, 2),
    ("PaymentsToAcquireBusinessesNetOfCashAcquired", Item::AcquisitionsNetOfCashAcquired, 0),
    ("PaymentsToAcquireBusinessesAndInterestInAffiliates", Item::AcquisitionsNetOfCashAcquired, 1),
    ("PaymentsToAcquireBusinessesGross", Item::AcquisitionsNetOfCashAcquired, 2),
    ("NetCashProvidedByUsedInInvestingActivities", Item::NetCashUsedInInvestingActivities, 0),
    ("NetCashProvidedByUsedInInvestingActivitiesContinuingOperations", Item::NetCashUsedInInvestingActivities, 1),
    ("ifrs-full_CashFlowsFromUsedInInvestingActivities", Item::NetCashUsedInInvestingActivities, 2),
    ("NetCashProvidedByUsedInFinancingActivities", Item::NetCashUsedInFinancingActivities, 0),
    ("NetCashProvidedByUsedInFinancingActivitiesContinuingOperations", Item::NetCashUsedInFinancingActivities, 1),
    ("ifrs-full_CashFlowsFromUsedInFinancingActivities", Item::NetCashUsedInFinancingActivities, 2),
    ("PaymentsForRepurchaseOfCommonStock", Item::PaymentsRelatedToRepurchasesOfCommonStock, 0),
    ("ifrs-full_PaymentsToAcquireOrRedeemEntitysShares", Item::PaymentsRelatedToRepurchasesOfCommonStock, 1),
    ("PaymentsOfDividends", Item::DividendsPaid, 0),
    ("PaymentsOfDividendsCommonStock", Item::DividendsPaid, 1),
    ("ifrs-full_DividendsPaidClassifiedAsFinancingActivities", Item::DividendsPaid, 2),
    ("CashAndCashEquivalentsPeriodIncreaseDecrease", Item::ChangeInCashAndCashEquivalents, 0),
    ("CashAndCashEquivalentsPeriodIncreaseDecreaseExcludingExchangeRateEffect", Item::ChangeInCashAndCashEquivalents, 1),
    ("CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsPeriodIncreaseDecreaseIncludingExchangeRateEffect", Item::ChangeInCashAndCashEquivalents, 2),
    ("CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsPeriodIncreaseDecreaseExcludingExchangeRateEffect", Item::ChangeInCashAndCashEquivalents, 3),
    ("NetCashProvidedByUsedInContinuingOperations", Item::ChangeInCashAndCashEquivalents, 4),
    ("ifrs-full_IncreaseDecreaseInCashAndCashEquivalents", Item::ChangeInCashAndCashEquivalents, 5),
    // Named after their elements (us-gaap is the canon).
    ("RestrictedCashCurrent", Item::RestrictedCashCurrent, 0),
    ("RestrictedCashNoncurrent", Item::RestrictedCashNoncurrent, 0),
    ("LongTermAccountsNotesAndLoansReceivableNetNoncurrent", Item::LongTermAccountsNotesAndLoansReceivableNetNoncurrent, 0),
    ("EquitySecuritiesFvNi", Item::EquitySecuritiesFvNi, 0),
    ("EquitySecuritiesFvNiCurrent", Item::EquitySecuritiesFvNi, 1),
    ("MinorityInterest", Item::MinorityInterest, 0),
    ("RedeemableNoncontrollingInterestEquityCarryingAmount", Item::RedeemableNoncontrollingInterestEquityCarryingAmount, 0),
    ("TemporaryEquityCarryingAmountAttributableToParent", Item::TemporaryEquityCarryingAmountAttributableToParent, 0),
];

/// The item an element reports and its rank, e.g. "us-gaap_Revenues" or
/// "ifrs-full_Revenue", as EDGAR's statement pages write them.
pub fn element(tag: &str) -> Option<(Item, usize)> {
    let name = tag.strip_prefix("us-gaap_").unwrap_or(tag);
    ELEMENTS.iter().find(|(t, _, _)| *t == name).map(|&(_, item, rank)| (item, rank))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_element_reports_one_item() {
        let mut seen = std::collections::HashSet::new();
        for (tag, _, _) in ELEMENTS { assert!(seen.insert(tag), "{} listed twice", tag) }
    }

    #[test]
    fn elements() {
        assert_eq!(element("us-gaap_Revenues"), Some((Item::Revenue, 0)));
        assert_eq!(element("us-gaap_RevenuesAbstract"), None);
        assert_eq!(element("nvda_PurchasesOfPropertyAndEquipmentAndIntangibleAssets"), None);
        assert_eq!(element("tsla_Revenues"), None);
        let rank = |t: &str| element(t).unwrap().1;
        assert!(rank("us-gaap_Revenues") < rank("us-gaap_RevenuesNetOfInterestExpense"));
        assert!(rank("us-gaap_RevenueFromContractWithCustomerExcludingAssessedTax")
            < rank("us-gaap_RevenueFromContractWithCustomerIncludingAssessedTax"));
    }
}
