//! The disclosures beside the three statements (the notes to them, as
//! filings title them: "Note 5: Inventories") that companies file alike,
//! typed after the us-gaap elements that report their lines. Each
//! company's spec fills them from its filings (companies/<ticker>/
//! <disclosure>.spec, by perl/literals.pl); what a company files of its
//! own stays its schedules (crate::schedule).

use chrono::NaiveDate;

/// Inventories by stage, at a day, as filed (in dollars).
#[derive(Clone, Debug, PartialEq)]
pub struct Inventories {
    pub date: NaiveDate,
    /// us-gaap's InventoryRawMaterialsNetOfReserves.
    pub raw_materials: f64,
    /// InventoryWorkInProcessNetOfReserves.
    pub work_in_process: f64,
    /// InventoryFinishedGoodsNetOfReserves.
    pub finished_goods: f64,
    /// Parts kept to service what's sold, where a company shows them apart
    /// (Tesla), us-gaap's InventoryPartsAndComponentsNetOfReserves.
    pub service_parts: Option<f64>,
    /// InventoryNet: the total the disclosure prints, which its stages add
    /// to and the balance sheet carries.
    pub total: f64,
}

impl Inventories {
    /// The stages' sum, as the lines add to it.
    pub fn stages(&self) -> f64 {
        self.raw_materials + self.work_in_process + self.finished_goods + self.service_parts.unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each company's inventories: the stages add to the total, and the
    /// total is the balance sheet's inventories that day.
    #[test]
    fn each_companys_inventories_add_up_and_are_the_balance_sheets() {
        let check = |name: &str, all: &[Inventories], sheet: &dyn Fn(NaiveDate) -> Option<f64>| {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for i in all {
                assert!((i.stages() - i.total).abs() <= 2e6, "{name} {}: stages {} against {}", i.date, i.stages(), i.total);
                if let Some(s) = sheet(i.date) {
                    assert!((s - i.total).abs() <= 1.5e6, "{name} {}: balance sheet {s} against {}", i.date, i.total);
                }
            }
        };
        use crate::companies::{nvda, tsla};
        check("TSLA", tsla::inventories::inventories(),
              &|d| tsla::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.inventories));
        check("NVDA", nvda::inventories::inventories(),
              &|d| nvda::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.inventories));
    }
}
