//! The XBRL elements EDINET's reports carry items with, from the Financial
//! Services Agency's taxonomies: jppfs (Japanese GAAP's statements), jpigp
//! (IFRS as filed in Japan) and jpcrp (the reports' summary of business
//! results), written "prefix_cor:Name" as the CSV files do. A company's own
//! elements are its module's (company.rs).

use crate::item::Item;

/// Each element, the item it reports, and its rank among that item's
/// elements: 1 for the first (a company's own elements rank 0, ahead of
/// these, as its own word on its own statements). Statements before
/// summaries: Toyota's total revenues over the summary of results.
pub const ELEMENTS: &[(&str, Item, usize)] = &[
    ("jpigp_cor:CashAndCashEquivalentsIFRS", Item::CashAndCashEquivalents, 1),
    ("jppfs_cor:CashAndCashEquivalents", Item::CashAndCashEquivalents, 2),
    ("jpigp_cor:TradeAndOtherReceivablesCAIFRS", Item::AccountsReceivableNet, 1),
    ("jppfs_cor:NotesAndAccountsReceivableTrade", Item::AccountsReceivableNet, 2),
    ("jpigp_cor:InventoriesCAIFRS", Item::Inventories, 1),
    ("jpigp_cor:CurrentAssetsIFRS", Item::TotalCurrentAssets, 1),
    ("jppfs_cor:CurrentAssets", Item::TotalCurrentAssets, 2),
    ("jpigp_cor:PropertyPlantAndEquipmentIFRS", Item::PropertyAndEquipmentNet, 1),
    ("jppfs_cor:PropertyPlantAndEquipment", Item::PropertyAndEquipmentNet, 2),
    ("jpigp_cor:GoodwillIFRS", Item::Goodwill, 1),
    ("jppfs_cor:Goodwill", Item::Goodwill, 2),
    ("jpigp_cor:IntangibleAssetsIFRS", Item::IntangibleAssetsNet, 1),
    ("jpigp_cor:DeferredTaxAssetsIFRS", Item::DeferredIncomeTaxAssets, 1),
    ("jppfs_cor:DeferredTaxAssets", Item::DeferredIncomeTaxAssets, 2),
    ("jpigp_cor:NonCurrentAssetsIFRS", Item::TotalNonCurrentAssets, 1),
    ("jppfs_cor:NoncurrentAssets", Item::TotalNonCurrentAssets, 2),
    ("jpigp_cor:AssetsIFRS", Item::TotalAssets, 1),
    ("jppfs_cor:Assets", Item::TotalAssets, 2),
    ("jpigp_cor:TradeAndOtherPayablesCLIFRS", Item::AccountsPayable, 1),
    ("jppfs_cor:NotesAndAccountsPayableTrade", Item::AccountsPayable, 2),
    ("jpigp_cor:TotalCurrentLiabilitiesIFRS", Item::TotalCurrentLiabilities, 1),
    ("jppfs_cor:CurrentLiabilities", Item::TotalCurrentLiabilities, 2),
    ("jpigp_cor:NonCurrentLabilitiesIFRS", Item::TotalNonCurrentLiabilities, 1),
    ("jpigp_cor:NonCurrentLiabilitiesIFRS", Item::TotalNonCurrentLiabilities, 2),
    ("jppfs_cor:NoncurrentLiabilities", Item::TotalNonCurrentLiabilities, 3),
    ("jpigp_cor:LiabilitiesIFRS", Item::TotalLiabilities, 1),
    ("jppfs_cor:Liabilities", Item::TotalLiabilities, 2),
    ("jpigp_cor:EquityAttributableToOwnersOfParentIFRS", Item::StockholdersEquity, 1),
    ("jpigp_cor:EquityIFRS", Item::StockholdersEquity, 2),
    ("jppfs_cor:NetAssets", Item::StockholdersEquity, 3),
    ("jpigp_cor:RevenueIFRS", Item::Revenue, 1),
    ("jpigp_cor:NetSalesIFRS", Item::Revenue, 2),
    ("jppfs_cor:NetSales", Item::Revenue, 3),
    ("jppfs_cor:OperatingRevenue1", Item::Revenue, 4),
    ("jppfs_cor:OperatingRevenue2", Item::Revenue, 5),
    ("jpcrp_cor:RevenueIFRSSummaryOfBusinessResults", Item::Revenue, 6),
    ("jpcrp_cor:NetSalesSummaryOfBusinessResults", Item::Revenue, 7),
    ("jpigp_cor:CostOfSalesIFRS", Item::CostOfRevenue, 1),
    ("jppfs_cor:CostOfSales", Item::CostOfRevenue, 2),
    ("jpigp_cor:GrossProfitIFRS", Item::GrossProfit, 1),
    ("jppfs_cor:GrossProfit", Item::GrossProfit, 2),
    ("jpigp_cor:SellingGeneralAndAdministrativeExpensesIFRS", Item::SalesGeneralAndAdministrative, 1),
    ("jppfs_cor:SellingGeneralAndAdministrativeExpenses", Item::SalesGeneralAndAdministrative, 2),
    ("jpigp_cor:OperatingProfitLossIFRS", Item::OperatingIncome, 1),
    ("jppfs_cor:OperatingIncome", Item::OperatingIncome, 2),
    ("jppfs_cor:OrdinaryIncome", Item::OrdinaryIncome, 1),
    ("jpigp_cor:ProfitLossBeforeTaxIFRS", Item::IncomeBeforeIncomeTax, 1),
    ("jppfs_cor:IncomeBeforeIncomeTaxes", Item::IncomeBeforeIncomeTax, 2),
    ("jpigp_cor:IncomeTaxExpenseIFRS", Item::IncomeTaxExpense, 1),
    ("jppfs_cor:IncomeTaxes", Item::IncomeTaxExpense, 2),
    ("jpigp_cor:ProfitLossAttributableToOwnersOfParentIFRS", Item::NetIncome, 1),
    ("jppfs_cor:ProfitLossAttributableToOwnersOfParent", Item::NetIncome, 2),
    ("jpigp_cor:ProfitLossIFRS", Item::ProfitLoss, 1),
    ("jppfs_cor:ProfitLoss", Item::ProfitLoss, 2),
    ("jpigp_cor:BasicEarningsLossPerShareIFRS", Item::EarningsPerShareBasic, 1),
    ("jpigp_cor:BasicAndDilutedEarningsLossPerShareIFRS", Item::EarningsPerShareBasic, 2),
    ("jpcrp_cor:BasicEarningsLossPerShareIFRSSummaryOfBusinessResults", Item::EarningsPerShareBasic, 3),
    ("jpcrp_cor:BasicEarningsLossPerShareSummaryOfBusinessResults", Item::EarningsPerShareBasic, 4),
    ("jpigp_cor:DilutedEarningsLossPerShareIFRS", Item::EarningsPerShareDiluted, 1),
    ("jpcrp_cor:DilutedEarningsPerShareIFRSSummaryOfBusinessResults", Item::EarningsPerShareDiluted, 2),
    ("jpcrp_cor:DilutedEarningsPerShareSummaryOfBusinessResults", Item::EarningsPerShareDiluted, 3),
    ("jpigp_cor:DepreciationAndAmortizationOpeCFIFRS", Item::DepreciationAndAmoritization, 1),
    ("jppfs_cor:DepreciationAndAmortizationOpeCF", Item::DepreciationAndAmoritization, 2),
    ("jpigp_cor:NetCashProvidedByUsedInOperatingActivitiesIFRS", Item::NetCashProvidedByOperatingActivities, 1),
    ("jppfs_cor:NetCashProvidedByUsedInOperatingActivities", Item::NetCashProvidedByOperatingActivities, 2),
    ("jpigp_cor:PurchaseOfPropertyPlantAndEquipmentInvCFIFRS", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets, 1),
    ("jppfs_cor:PurchaseOfPropertyPlantAndEquipmentInvCF", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets, 2),
    ("jpigp_cor:NetCashProvidedByUsedInInvestingActivitiesIFRS", Item::NetCashUsedInInvestingActivities, 1),
    ("jppfs_cor:NetCashProvidedByUsedInInvestingActivities", Item::NetCashUsedInInvestingActivities, 2),
    ("jpigp_cor:NetCashProvidedByUsedInFinancingActivitiesIFRS", Item::NetCashUsedInFinancingActivities, 1),
    ("jppfs_cor:NetCashProvidedByUsedInFinancingActivities", Item::NetCashUsedInFinancingActivities, 2),
    ("jpigp_cor:PurchaseOfTreasurySharesFinCFIFRS", Item::PaymentsRelatedToRepurchasesOfCommonStock, 1),
    ("jppfs_cor:PurchaseOfTreasuryStockFinCF", Item::PaymentsRelatedToRepurchasesOfCommonStock, 2),
    ("jpigp_cor:DividendsPaidToOwnersOfParentFinCFIFRS", Item::DividendsPaid, 1),
    ("jppfs_cor:CashDividendsPaidFinCF", Item::DividendsPaid, 2),
    ("jpigp_cor:NetIncreaseDecreaseInCashAndCashEquivalentsIFRS", Item::ChangeInCashAndCashEquivalents, 1),
    ("jppfs_cor:NetIncreaseDecreaseInCashAndCashEquivalents", Item::ChangeInCashAndCashEquivalents, 2),
];

/// The item an element reports and its rank.
pub fn element(tag: &str) -> Option<(Item, usize)> {
    ELEMENTS.iter().find(|(t, _, _)| *t == tag).map(|&(_, item, rank)| (item, rank))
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
    fn statements_before_summaries() {
        let rank = |t: &str| element(t).unwrap().1;
        assert_eq!(element("jppfs_cor:NetSales").map(|e| e.0), Some(Item::Revenue));
        assert!(rank("jpigp_cor:RevenueIFRS") < rank("jpcrp_cor:RevenueIFRSSummaryOfBusinessResults"));
    }
}
