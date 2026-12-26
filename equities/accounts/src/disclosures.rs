//! The disclosures the generated filings fill (sources' and companies'
//! *_filed.rs): a deferred revenue roll-forward, a company's notes, a
//! maturity table. The rest of the disclosures, and what's computed from
//! these, are equities' (equities::disclosures, which re-exports these).

use chrono::NaiveDate;

/// Deferred revenue's roll-forward over a period (the year to date), as
/// filed: us-gaap's ContractWithCustomerLiability at its start and end,
/// what was deferred and what was recognized (negative) between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeferredRevenue {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub beginning: f64,
    /// Deferred in the period: ContractWithCustomerLiabilityAdditions (in
    /// us-gaap's extension taxonomies; the base has no element).
    pub additions: f64,
    /// ContractWithCustomerLiabilityRevenueRecognized, negative.
    pub recognized: f64,
    pub ending: f64,
}

impl DeferredRevenue {
    /// The balance at the period's end, as the lines add to it.
    pub fn rolled_forward(&self) -> f64 {
        self.beginning + self.additions + self.recognized
    }
}

/// A company's notes outstanding at a day, as filed: each note's label
/// ("3.20% Notes Due 2026") and carrying amount, and their net carrying
/// amount (the debt the balance sheet carries, its discounts and issuance
/// costs netted).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebtNotes {
    pub date: NaiveDate,
    pub notes: &'static [(&'static str, f64)],
    /// Unamortized discounts and issuance costs, where shown (negative).
    pub unamortized_discount_and_issuance_costs: Option<f64>,
    pub net_carrying_amount: Option<f64>,
}

/// One note: its coupon (percent a year) and the year it's due.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub rate: f64,
    pub due: i32,
    pub carrying_amount: f64,
}

impl DebtNotes {
    /// Each note, its label read: "3.20% Notes Due 2026" is 3.20 percent
    /// due 2026, "1.00% Convertible Senior Notes Due 2018" 1.00 due 2018 (a
    /// label that isn't so, left out).
    pub fn each(&self) -> Vec<Note> {
        self.notes.iter().filter_map(|&(label, carrying_amount)| {
            let (rate, rest) = label.split_once('%')?;
            let due = rest.rsplit_once("Due")?.1.trim().parse().ok()?;
            Some(Note { rate: rate.trim().parse().ok()?, due, carrying_amount })
        }).collect()
    }
    /// The notes' carrying amounts and the discounts and costs netted, as
    /// they add to the net carrying amount.
    pub fn netted(&self) -> f64 {
        self.notes.iter().map(|(_, v)| v).sum::<f64>() + self.unamortized_discount_and_issuance_costs.unwrap_or(0.0)
    }
}

/// What comes due, year by year, at a day, as a maturity table prints it:
/// a lease's payments (us-gaap's LesseeOperatingLeaseLiabilityPaymentsDue
/// ...), a debt's principal, an intangible's amortization to come. Each
/// row's label as filed ("Remainder of 2027", "2028", "2032 and
/// thereafter") and amount, then their total; a lease's table goes on to
/// the interest its payments include and their present value (the
/// liability the balance sheet carries).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaturityLadder {
    pub date: NaiveDate,
    pub years: &'static [(&'static str, f64)],
    pub total: f64,
    /// The interest in the payments ("Less imputed interest"), as printed:
    /// positive, or negative where in parentheses (Apple's).
    pub imputed_interest: Option<f64>,
    /// Their present value ("Present value of net future minimum lease
    /// payments").
    pub present_value: Option<f64>,
}

/// A row of a ladder, its label read: the fiscal year it's in, whether
/// it's a part year ("Remainder of 2027") or the rest ("2032 and
/// thereafter", "Thereafter").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rung {
    pub year: Option<i32>,
    pub remainder: bool,
    pub thereafter: bool,
    pub amount: f64,
}

impl MaturityLadder {
    /// Its rows' sum, as they add to its total.
    pub fn sum(&self) -> f64 { self.years.iter().map(|(_, v)| v).sum() }
    /// Whether its rows add to its total, to the rounding of a table
    /// printed in millions (a million a row).
    pub fn adds_up(&self) -> bool { (self.sum() - self.total).abs() <= 1e6 * self.years.len().max(1) as f64 }
    /// Each row, its label read.
    pub fn rungs(&self) -> Vec<Rung> {
        self.years.iter().map(|&(label, amount)| {
            let l = label.to_lowercase();
            let year = l.split(|c: char| !c.is_ascii_digit()).find(|w| w.len() == 4).and_then(|w| w.parse().ok());
            // A part year: "Remainder of 2027", "2020 (excluding first half
            // of fiscal year 2020)", "2027 (the second half of fiscal year
            // 2027)".
            // "Nine months ending December 31, 2019" (Tesla's).
            Rung { year, remainder: l.contains("remainder") || l.contains('(') || l.contains("months end"), thereafter: l.contains("thereafter"), amount }
        }).collect()
    }
    /// The total less its imputed interest: what the present value should
    /// be, where both are printed.
    pub fn discounted(&self) -> Option<f64> { Some(self.total - self.imputed_interest?.abs()) }
}
