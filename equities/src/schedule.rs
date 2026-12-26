//! The tables a company files beside its three statements: its notes'
//! schedules (inventories by stage, accrued liabilities, the warranty's
//! changes, revenue by market or region, each note it owes), and whatever
//! particulars it chooses to report. Their lines differ by company and by
//! year, so a schedule is its lines as filed: each row's label and figure,
//! in the order filed. Companies' schedules are synthesized from their
//! filings' text (perl/literals.pl and a company's schedules.spec).
//!
//! A schedule is a step on the way to a type: once a company's table is
//! read by a struct spec into its own struct (a crate::disclosures, a
//! crate::breakdown::Breakdown, a company module's), its schedule goes.
//! Apple's, NVIDIA's and Tesla's are all typed; JPMorgan's and
//! Berkshire's statements are schedules still.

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

/// A label without its footnote mark: "Greater China (a)" → "Greater
/// China", "iPhone (1)" → "iPhone".
pub fn unmarked(label: &str) -> &str {
    let t = label.trim_end();
    match t.rfind(" (") {
        Some(i) if t.ends_with(')') && t[i + 2..t.len() - 1].chars().all(|c| c.is_ascii_alphanumeric()) && t.len() - i <= 5 => &t[..i],
        _ => t,
    }
}

/// The quarters of the schedules named `name` (a flow's: each filing's
/// own quarter, a 10-K's year), by line (its label unmarked): each line's
/// figure each quarter, oldest first, a fourth quarter being its year less
/// the three quarters before it (where all three were filed).
pub fn quarterly(schedules: &[Schedule], name: &str) -> std::collections::BTreeMap<String, Vec<(NaiveDate, f64)>> {
    use std::collections::BTreeMap;
    let mut quarters: BTreeMap<String, BTreeMap<NaiveDate, f64>> = BTreeMap::new();
    let mut years: Vec<(String, NaiveDate, f64)> = Vec::new();
    for s in schedules.iter().filter(|s| s.name == name) {
        for &(label, v) in s.lines {
            let label = unmarked(label).to_string();
            match s.period {
                Some(Period::ThreeMonths) => { quarters.entry(label).or_default().entry(s.date).or_insert(v); }
                Some(Period::TwelveMonths) => years.push((label, s.date, v)),
                _ => {}
            }
        }
    }
    for (label, end, year) in years {
        let q = quarters.entry(label).or_default();
        let before: Vec<f64> = q.range(end - chrono::Duration::days(350)..end).map(|(_, v)| *v).collect();
        if before.len() == 3 {
            q.entry(end).or_insert(year - before.iter().sum::<f64>());
        }
    }
    quarters.into_iter().map(|(l, q)| (l, q.into_iter().collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fourth_quarter_is_the_year_less_three() {
        let d = |m, dd| NaiveDate::from_ymd_opt(2025, m, dd).unwrap();
        let s = |date, period, lines| Schedule { name: "net sales", date, period: Some(period), lines };
        let filed = [
            s(d(3, 29), Period::ThreeMonths, &[("iPhone (a)", 4.0)][..]),
            s(d(6, 28), Period::ThreeMonths, &[("iPhone (a)", 3.0)][..]),
            s(d(9, 27), Period::TwelveMonths, &[("iPhone (a)", 20.0)][..]),
            s(d(12, 27), Period::ThreeMonths, &[("iPhone (a)", 5.0)][..]),
        ];
        // The year's fourth quarter needs three before it: only two here.
        assert_eq!(quarterly(&filed, "net sales")["iPhone"], [(d(3, 29), 4.0), (d(6, 28), 3.0), (d(12, 27), 5.0)]);
        let with_first = [&[s(NaiveDate::from_ymd_opt(2024, 12, 28).unwrap(), Period::ThreeMonths, &[("iPhone", 6.0)][..])][..], &filed[..]].concat();
        assert_eq!(quarterly(&with_first, "net sales")["iPhone"][3], (d(9, 27), 7.0));
        assert_eq!(unmarked("Greater China (a)"), "Greater China");
        assert_eq!(unmarked("Wearables, Home and Accessories"), "Wearables, Home and Accessories");
    }
}
