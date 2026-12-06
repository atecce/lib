//! The labels EDINET's reports carry for the items (項目名, kōmoku-mei, the
//! CSV files' item names, in Japanese), for facts whose element isn't one
//! the items know (sources::edinet::elements), beside the items' canonical
//! names. A company's own labels are its module's (company.rs).

use std::str::FromStr;

use crate::item::Item;
use crate::Issuer;

/// Each label and the item it reports.
pub const LABELS: &[(&str, Item)] = &[
    ("現金及び現金同等物", Item::CashAndCashEquivalents),
    ("営業債権及びその他の債権", Item::AccountsReceivableNet),
    ("受取手形及び売掛金", Item::AccountsReceivableNet),
    ("棚卸資産", Item::Inventories),
    ("流動資産", Item::TotalCurrentAssets),
    ("流動資産合計", Item::TotalCurrentAssets),
    ("有形固定資産", Item::PropertyAndEquipmentNet),
    ("のれん", Item::Goodwill),
    ("無形資産", Item::IntangibleAssetsNet),
    ("繰延税金資産", Item::DeferredIncomeTaxAssets),
    ("非流動資産", Item::TotalNonCurrentAssets),
    ("固定資産", Item::TotalNonCurrentAssets),
    ("資産合計", Item::TotalAssets),
    ("総資産", Item::TotalAssets),
    ("営業債務及びその他の債務", Item::AccountsPayable),
    ("支払手形及び買掛金", Item::AccountsPayable),
    ("流動負債", Item::TotalCurrentLiabilities),
    ("流動負債合計", Item::TotalCurrentLiabilities),
    ("非流動負債", Item::TotalNonCurrentLiabilities),
    ("固定負債", Item::TotalNonCurrentLiabilities),
    ("負債合計", Item::TotalLiabilities),
    ("親会社の所有者に帰属する持分", Item::StockholdersEquity),
    ("純資産合計", Item::StockholdersEquity),
    ("金融事業", Item::FinancialServicesRevenue),
    ("売上高", Item::Revenue),
    ("売上収益", Item::Revenue),
    ("営業収益", Item::Revenue),
    ("売上原価", Item::CostOfRevenue),
    ("売上総利益", Item::GrossProfit),
    ("販売費及び一般管理費", Item::SalesGeneralAndAdministrative),
    ("営業利益", Item::OperatingIncome),
    ("経常利益", Item::OrdinaryIncome),
    ("税引前利益", Item::IncomeBeforeIncomeTax),
    ("税金等調整前当期純利益", Item::IncomeBeforeIncomeTax),
    ("法人所得税費用", Item::IncomeTaxExpense),
    ("法人税等合計", Item::IncomeTaxExpense),
    ("親会社株主に帰属する当期純利益", Item::NetIncome),
    ("当期利益", Item::ProfitLoss),
    ("当期純利益", Item::ProfitLoss),
    ("基本的１株当たり当期利益", Item::EarningsPerShareBasic),
    ("１株当たり当期純利益", Item::EarningsPerShareBasic),
    ("希薄化後１株当たり当期利益", Item::EarningsPerShareDiluted),
    ("減価償却費及び償却費", Item::DepreciationAndAmoritization),
    ("減価償却費", Item::DepreciationAndAmoritization),
    ("営業活動によるキャッシュ・フロー", Item::NetCashProvidedByOperatingActivities),
    ("有形固定資産の取得による支出", Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets),
    ("投資活動によるキャッシュ・フロー", Item::NetCashUsedInInvestingActivities),
    ("財務活動によるキャッシュ・フロー", Item::NetCashUsedInFinancingActivities),
    ("自己株式の取得による支出", Item::PaymentsRelatedToRepurchasesOfCommonStock),
    ("配当金の支払額", Item::DividendsPaid),
    ("親会社の所有者への配当金の支払額", Item::DividendsPaid),
    ("現金及び現金同等物の増減額", Item::ChangeInCashAndCashEquivalents),
];

/// The item a report's label reports: a listed label, else an item's
/// canonical name.
pub fn item(label: &str) -> Option<Item> {
    let l = label.trim();
    LABELS.iter().find(|(name, _)| l.eq_ignore_ascii_case(name)).map(|&(_, item)| item)
        .or_else(|| Item::from_str(l).ok())
}

/// The item a label reports in `issuer`'s reports: the company's own names
/// first, then EDINET's.
pub fn label_item(issuer: Issuer, label: &str) -> Option<Item> {
    crate::company::label(issuer, label).or_else(|| item(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(item("売上収益"), Some(Item::Revenue));
        assert_eq!(item("のれん"), Some(Item::Goodwill));
    }
}
