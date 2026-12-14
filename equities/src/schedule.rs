//! The tables a company files beside its three statements: its notes'
//! schedules (inventories by stage, accrued liabilities, the warranty's
//! changes, revenue by market or region, each note it owes), and whatever
//! particulars it chooses to report. Their lines differ by company and by
//! year, so a schedule is its lines as filed: each row's label and figure,
//! in the order filed. Companies' schedules are synthesized from their
//! filings' text (perl/literals.pl and a company's schedules.spec).

use chrono::NaiveDate;

use crate::Period;

/// One schedule of one filing.
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    /// What it is, by the company's spec: "inventories", "product warranty".
    pub name: &'static str,
    pub date: NaiveDate,
    /// A flow's period; None for a point in time.
    pub period: Option<Period>,
    /// Each row's label and figure, as filed (rows without a figure, the
    /// headings, left out): static, as what's filed is.
    pub lines: &'static [(&'static str, f64)],
}

impl Schedule {
    /// A line's figure by its label as filed.
    pub fn line(&self, label: &str) -> Option<f64> {
        self.lines.iter().find(|(l, _)| *l == label).map(|(_, v)| *v)
    }
}
