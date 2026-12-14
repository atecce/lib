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

/// The product warranty reserve's roll-forward over a period, as filed
/// (in dollars; what reduces it, negative).
#[derive(Clone, Debug, PartialEq)]
pub struct ProductWarranty {
    pub date: NaiveDate,
    pub period: crate::Period,
    /// us-gaap's StandardProductWarrantyAccrual, at the period's start.
    pub beginning: f64,
    /// StandardProductWarrantyAccrualIncreaseForWarrantiesIssued: the
    /// provision for warranties sold in the period.
    pub accruals: f64,
    /// StandardProductWarrantyAccrualDecreaseForPayments: costs incurred.
    pub payments: f64,
    /// StandardProductWarrantyAccrualPreexistingIncreaseDecrease: changes
    /// in the estimates for earlier warranties, where shown apart.
    pub changes_in_estimates: Option<f64>,
    /// Other changes, where shown: a reserve assumed in an acquisition
    /// (StandardProductWarrantyAccrualAdditionsFromBusinessAcquisition), a
    /// new accounting standard's adoption.
    pub other_changes: Option<f64>,
    /// StandardProductWarrantyAccrual, at the period's end.
    pub ending: f64,
}

impl ProductWarranty {
    /// The reserve at the period's end, as the lines add to it.
    pub fn rolled_forward(&self) -> f64 {
        self.beginning + self.accruals + self.payments + self.changes_in_estimates.unwrap_or(0.0) + self.other_changes.unwrap_or(0.0)
    }
}

/// Stock-based compensation over a period by the function it's charged
/// to, as filed (in dollars): us-gaap's AllocatedShareBasedCompensationExpense
/// on the IncomeStatementLocationAxis.
#[derive(Clone, Debug, PartialEq)]
pub struct StockBasedCompensation {
    pub date: NaiveDate,
    pub period: crate::Period,
    /// In cost of revenue (CostOfSalesMember).
    pub cost_of_revenue: f64,
    /// In research and development (ResearchAndDevelopmentExpenseMember).
    pub research_and_development: f64,
    /// In selling, general and administrative
    /// (SellingGeneralAndAdministrativeExpenseMember).
    pub selling_general_and_administrative: f64,
    /// In restructuring and other charges, where shown apart.
    pub restructuring_and_other: Option<f64>,
    /// ShareBasedCompensation: the total the disclosure prints.
    pub total: f64,
}

impl StockBasedCompensation {
    /// The functions' sum, as the lines add to it.
    pub fn by_function(&self) -> f64 {
        self.cost_of_revenue + self.research_and_development + self.selling_general_and_administrative + self.restructuring_and_other.unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each company's stock-based compensation: the functions add to the
    /// total.
    #[test]
    fn each_companys_stock_compensation_adds_up() {
        use crate::companies::{nvda, tsla};
        for (name, all) in [("TSLA", tsla::stock_compensation::stock_compensation()), ("NVDA", nvda::stock_compensation::stock_compensation())] {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for s in all {
                assert!((s.by_function() - s.total).abs() <= 2e6, "{name} {} {:?}: {} against {}", s.date, s.period, s.by_function(), s.total);
            }
        }
        // Where Tesla's disclosure and cash flows cover one period (a first
        // quarter, a 10-K's year), its total is the cash flows' line, but
        // in its 2013 10-K, which files three figures for the year: $86.9M
        // (the equity statement), $83.7M (the disclosure), $80.7M (the cash
        // flows), its text not saying why (amounts capitalized, likely).
        let flows = tsla::filed::cash_flow_statements();
        let mut compared = 0;
        for s in tsla::stock_compensation::stock_compensation() {
            if s.date == NaiveDate::from_ymd_opt(2013, 12, 31).unwrap() { continue }
            let Some(c) = flows.iter().find(|c| c.date == s.date && c.period == s.period) else { continue };
            assert!((c.stock_based_compensation - s.total).abs() <= 2e6, "TSLA {}: cash flows {} against {}", s.date, c.stock_based_compensation, s.total);
            compared += 1;
        }
        assert!(compared >= 30, "{compared}");
    }

    /// Each company's warranty reserve rolls forward: from its beginning,
    /// its lines come to its end.
    #[test]
    fn each_companys_warranty_rolls_forward() {
        use crate::companies::{nvda, tsla};
        for (name, all) in [("TSLA", tsla::warranty::warranties()), ("NVDA", nvda::warranty::warranties())] {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for w in all {
                assert!((w.rolled_forward() - w.ending).abs() <= 2e6, "{name} {} {:?}: {} against {}", w.date, w.period, w.rolled_forward(), w.ending);
            }
        }
    }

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
