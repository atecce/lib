//! The labels EDGAR's statements print for the items (its rendered pages'
//! row labels, the Financial_Report workbook's), beside the items'
//! canonical names, which statements print too ("Goodwill"). A company's
//! own labels are its module's (company.rs).

use std::str::FromStr;

use crate::item::Item;
use crate::Issuer;

/// Each label and the item it reports, matched ignoring ASCII case.
pub const LABELS: &[(&str, Item)] = &[
    ("Cash and cash equivalents", Item::CashAndCashEquivalents),
    ("Marketable securities", Item::MarketableSecurities),
    ("Short-term investments", Item::MarketableSecurities),
    ("Marketable debt securities", Item::MarketableSecurities),
    ("Short-term marketable securities", Item::MarketableSecurities),
    ("Accounts receivable, net", Item::AccountsReceivableNet),
    ("Vendor non-trade receivables", Item::VendorNonTradeReceivables),
    ("Inventories", Item::Inventories),
    ("Inventory", Item::Inventories),
    ("Prepaid expenses and other current assets", Item::PrepaidExpensesAndOtherCurrentAssets),
    ("Other current assets", Item::OtherCurrentAssets),
    ("Total current assets", Item::TotalCurrentAssets),
    ("Operating lease vehicles, net", Item::OperatingLeaseVehiclesNet),
    ("Operating Lease Vehicles [Member]", Item::OperatingLeaseVehiclesNet),
    ("Equipment on operating leases", Item::OperatingLeaseVehiclesNet),
    ("Solar energy systems, net", Item::SolarEnergySystemsNet),
    ("Solar Energy Systems [Member]", Item::SolarEnergySystemsNet),
    ("Property and equipment, net", Item::PropertyAndEquipmentNet),
    ("Property, plant and equipment, net", Item::PropertyAndEquipmentNet),
    ("Operating lease assets", Item::OperatingLeaseAssets),
    ("Operating lease right-of-use assets", Item::OperatingLeaseAssets),
    ("Goodwill", Item::Goodwill),
    ("Digital assets", Item::DigitalAssets),
    ("Intangible assets, net", Item::IntangibleAssetsNet),
    ("Deferred income tax assets", Item::DeferredIncomeTaxAssets),
    ("Deferred tax assets", Item::DeferredIncomeTaxAssets),
    ("Non-marketable equity securities", Item::NonMarketableEquitySecurities),
    ("Digital assets, net", Item::DigitalAssets),
    ("Other assets", Item::OtherAssets),
    ("Other non-current assets", Item::OtherAssets),
    ("Total non-current assets", Item::TotalNonCurrentAssets),
    ("Total assets", Item::TotalAssets),
    ("Accounts payable", Item::AccountsPayable),
    ("Accrued and other current liabilities", Item::AccruedAndOtherCurrentLiabilities),
    ("Accrued liabilities and other", Item::AccruedAndOtherCurrentLiabilities),
    ("Deferred revenue", Item::DeferredRevenue),
    ("Short-term debt", Item::ShortTermDebt),
    ("Current portion of debt and finance leases", Item::ShortTermDebt),
    ("Commercial paper", Item::CommercialPaper),
    ("Term debt", Item::TermDebt),
    ("Other current liabilities", Item::OtherCurrentLiabilities),
    ("Total current liabilities", Item::TotalCurrentLiabilities),
    ("Long-term debt", Item::LongTermDebt),
    ("Debt and finance leases, net of current portion", Item::DebtAndFinanceLeasesNetOfCurrentPortion),
    ("Deferred revenue, net of current portion", Item::DeferredRevenueNetOfCurrentPortion),
    ("Long-term operating lease liabilities", Item::LongTermOperatingLeaseLiabilities),
    ("Other long-term liabilities", Item::OtherLongTermLiabilities),
    ("Other non-current liabilities", Item::OtherNonCurrentLiabilities),
    ("Total non-current liabilities", Item::TotalNonCurrentLiabilities),
    ("Total liabilities", Item::TotalLiabilities),
    ("Automotive Revenues", Item::AutomotiveRevenue),
    ("Total automotive revenues", Item::AutomotiveRevenue),
    ("Automotive", Item::AutomotiveRevenue),
    ("Financial services", Item::FinancialServicesRevenue),
    ("Automotive regulatory credits", Item::RegulatoryCreditsRevenue),
    ("Revenue", Item::Revenue),
    ("Revenues", Item::Revenue),
    ("Total revenues", Item::Revenue),
    ("Net sales", Item::Revenue),
    ("Total net sales", Item::Revenue),
    ("Net interest income", Item::NetInterestIncome),
    ("Total noninterest income", Item::NoninterestIncome),
    ("Noninterest income", Item::NoninterestIncome),
    ("Total non-interest income", Item::NoninterestIncome),
    ("Total noninterest revenue", Item::NoninterestIncome),
    ("Cost of revenue", Item::CostOfRevenue),
    ("Cost of revenues", Item::CostOfRevenue),
    ("Total cost of revenue", Item::CostOfRevenue),
    ("Total cost of revenues", Item::CostOfRevenue),
    ("Cost of sales", Item::CostOfRevenue),
    ("Total cost of sales", Item::CostOfRevenue),
    ("Gross profit", Item::GrossProfit),
    ("Total gross profit", Item::GrossProfit),
    ("Research and development", Item::ResearchAndDevelopment),
    ("Sales, general and administrative", Item::SalesGeneralAndAdministrative),
    ("Selling, general and administrative", Item::SalesGeneralAndAdministrative),
    ("Restructuring and other", Item::RestructuringAndOther),
    ("Total operating expenses", Item::TotalOperatingExpenses),
    ("Operating income", Item::OperatingIncome),
    ("Income from operations", Item::OperatingIncome),
    ("Income (loss) from operations", Item::OperatingIncome),
    ("Ordinary income", Item::OrdinaryIncome),
    ("Interest income", Item::InterestIncome),
    ("Interest expense", Item::InterestExpense),
    ("Other income, net", Item::OtherIncomeNet),
    ("Other income (expense), net", Item::OtherIncomeNet),
    ("Other (expense) income, net", Item::OtherIncomeNet),
    ("Other expense, net", Item::OtherIncomeNet),
    ("Total other income, net", Item::TotalOtherIncomeNet),
    ("Income before income tax", Item::IncomeBeforeIncomeTax),
    ("Income before income taxes", Item::IncomeBeforeIncomeTax),
    ("Income (loss) before income taxes", Item::IncomeBeforeIncomeTax),
    ("Income tax expense", Item::IncomeTaxExpense),
    ("Provision for income taxes", Item::IncomeTaxExpense),
    ("Provision for (benefit from) income taxes", Item::IncomeTaxExpense),
    ("Net income", Item::NetIncome),
    ("Net income (loss)", Item::NetIncome),
    ("Net (loss) income", Item::NetIncome),
    ("Net loss", Item::NetIncome),
    ("Stock-based compensation expense", Item::StockBasedCompensationExpense),
    ("Depreciation and amortization", Item::DepreciationAndAmoritization),
    ("Deferred income taxes", Item::DeferredIncomeTaxes),
    ("Gains on non-marketable equity securities and publicly-held equity securities, net", Item::GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet),
    ("Accounts receivable", Item::AccountsReceivable),
    ("Prepaid expenses and other assets", Item::PrepaidExpensesAndOtherAssets),
    ("Net cash provided by operating activities", Item::NetCashProvidedByOperatingActivities),
    ("Proceeds from maturities of marketable securities", Item::ProceedsFromMaturitiesOfMarketableSecurities),
    ("Proceeds from sales of marketable securities", Item::ProceedsFromSalesOfMarketableSecurities),
    ("Proceeds from sales of non-marketable equity securities", Item::ProceedsFromSalesOfNonMarketableEquitySecurities),
    ("Purchases of marketable securities", Item::PurchasesOfMarketableSecurities),
    ("Purchases related to property and equipment and intangible assets", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets),
    ("Purchases of non-marketable equity securities", Item::PurchasesOfNonMarketableEquitySecurities),
    ("Acquisitions, net of cash acquired", Item::AcquisitionsNetOfCashAcquired),
    ("Net cash used in investing activities", Item::NetCashUsedInInvestingActivities),
    ("Net cash used in financing activities", Item::NetCashUsedInFinancingActivities),
    ("Proceeds related to employee stock plans", Item::ProceedsRelatedToEmployeeStockPlans),
    ("Payments related to repurchases of common stock", Item::PaymentsRelatedToRepurchasesOfCommonStock),
    ("Payments related to employee stock plan taxes", Item::PaymentsRelatedToEmployeeStockPlanTaxes),
    ("Dividends paid", Item::DividendsPaid),
    ("Principal payments on property and equipment and intangible assets", Item::PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets),
    ("Repayment of debt", Item::RepaymentOfDebt),
    ("Change in cash and cash equivalents", Item::ChangeInCashAndCashEquivalents),
];

/// The item a statement's label reports: a listed label, else an item's
/// canonical name.
pub fn item(label: &str) -> Option<Item> {
    let l = label.trim();
    LABELS.iter().find(|(name, _)| l.eq_ignore_ascii_case(name)).map(|&(_, item)| item)
        .or_else(|| Item::from_str(l).ok())
}

/// The item a label reports in `issuer`'s filings: the company's own
/// names first, then EDGAR's.
pub fn label_item(issuer: Issuer, label: &str) -> Option<Item> {
    crate::company::label(issuer, label).or_else(|| item(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_names() {
        assert_eq!(item("Total net sales"), Some(Item::Revenue));
        assert_eq!(item("  total NET sales "), Some(Item::Revenue));
        assert_eq!(item("Goodwill"), Some(Item::Goodwill));
        assert_eq!(item("Net sales by category"), None);
        let mut seen = std::collections::HashSet::new();
        for (l, _) in LABELS { assert!(seen.insert(l.to_lowercase()), "{} listed twice", l) }
    }
}
