//! What each company owes, year by year, as its XBRL facts tag it
//! (perl/maturities_rs.pl into maturities_filed.rs): at each balance sheet
//! day, a crate::disclosures::MaturityLadder for its debt's principal, its
//! operating leases' payments and its finance leases', each row named by
//! its fiscal year. The facts-tagged counterpart to the ladders lib types
//! from a filing's text (aapl, nvda, tsla::maturities).
//!
//! Regenerated with:
//!
//! ```text
//! EDGAR_CONTACT='Name email' perl/facts_universe.sh   # every company in src/universe.txt
//! ```
//!
//! Gaps, as tagged:
//! - Debt's total isn't tagged uniformly (principal, not the carrying
//!   amount), so a debt ladder's total is its rows' sum: its adds_up says
//!   nothing; a lease's total is tagged and is checked.
//! - DLR tagged debt maturities to its 2023 10-K, then stopped (its debt
//!   table since is dimensioned by instrument): leases only after.
//! - A 10-Q with no remainder row tags the twelve months from its day
//!   (rolling): those rows are named "Twelve months to 2027-03", not by
//!   fiscal year. 10-Qs often tag fewer rows (no fifth year, no "after five"):
//!   `complete` false. The latest complete ladder is the 10-K's.
//! - Oracle's leases not yet commenced are companies::orcl::commitments.

use chrono::NaiveDate;

use crate::disclosures::MaturityLadder;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stated {
    pub ticker: &'static str,
    /// "debt", "operating lease" or "finance lease".
    pub kind: &'static str,
    pub filed: NaiveDate,
    /// Years one to five and after five all tagged.
    pub complete: bool,
    pub ladder: MaturityLadder,
}

pub use super::maturities_filed::STATED;

/// A company's ladders of a kind, oldest first.
pub fn by(ticker: &str, kind: &str) -> Vec<Stated> {
    STATED.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker) && s.kind == kind).copied().collect()
}

/// Its latest complete ladder of a kind.
pub fn latest(ticker: &str, kind: &str) -> Option<Stated> { by(ticker, kind).into_iter().filter(|s| s.complete).last() }

/// What comes due within `years` fiscal years of a ladder's day (the
/// remainder of the current year counting toward the first): the rows
/// whose fiscal year is at most the day's fiscal year plus `years`.
pub fn due_within(s: &Stated, years: i32) -> f64 {
    let rungs = s.ladder.rungs();
    // The day's fiscal year: a remainder's year, else year one's less one.
    let base = rungs.iter().find(|r| r.remainder).and_then(|r| r.year)
        .or_else(|| rungs.iter().filter(|r| !r.thereafter).filter_map(|r| r.year).min().map(|y| y - 1));
    let Some(base) = base else { return 0.0 };
    rungs.iter().filter(|r| !r.thereafter && r.year.is_some_and(|y| y <= base + years)).map(|r| r.amount).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ticker: &str, kind: &str, y: i32, m: u32, d: u32) -> Stated {
        by(ticker, kind).into_iter().find(|s| s.ladder.date == NaiveDate::from_ymd_opt(y, m, d).unwrap())
            .unwrap_or_else(|| panic!("{ticker} {kind} {y}-{m}-{d}: {:?}", by(ticker, kind).iter().map(|s| s.ladder.date).collect::<Vec<_>>()))
    }

    /// Every lease ladder that's complete adds up to its tagged total, and
    /// its total less its interest is its present value.
    #[test]
    fn leases_add_up() {
        let complete: Vec<&Stated> = STATED.iter().filter(|s| s.kind != "debt" && s.complete).collect();
        assert!(complete.len() >= 20, "{}", complete.len());
        let bad: Vec<_> = complete.iter().filter(|s| !s.ladder.adds_up()).map(|s| (s.ticker, s.kind, s.ladder.date)).collect();
        assert!(bad.len() * 20 <= complete.len(), "most complete lease ladders add up: {bad:?}");
        // Total less imputed interest is the present value, but for the odd
        // filer's tagging (CleanSpark's 2021 operating leases: an imputed
        // interest larger than the payments): most, not every one; the
        // large filers every one.
        let off_at = |s: &&Stated| match (s.ladder.present_value, s.ladder.discounted()) {
            (Some(pv), Some(disc)) => (pv - disc).abs() > 0.02 * pv.max(1.0),
            _ => false,
        };
        let off: Vec<_> = complete.iter().filter(|s| off_at(s)).map(|s| (s.ticker, s.kind, s.ladder.date)).collect();
        assert!(off.len() * 20 <= complete.len(), "present values: {off:?}");
        assert!(complete.iter().filter(|s| ["ORCL", "MSFT", "META", "GOOGL", "AMZN"].contains(&s.ticker)).all(|s| !off_at(s)));
    }

    /// Every company has a complete ladder of some kind; ORCL, CRWV, MSFT,
    /// META, GOOGL, AMZN, EQIX, IREN a complete debt ladder.
    #[test]
    fn coverage() {
        for t in ["ORCL", "CRWV", "MSFT", "META", "GOOGL", "AMZN", "EQIX", "DLR", "IREN", "CIFR"] {
            assert!(["debt", "operating lease", "finance lease"].iter().any(|k| latest(t, k).is_some()), "{t}");
        }
        for t in ["ORCL", "CRWV", "MSFT", "META", "GOOGL", "AMZN", "EQIX", "IREN"] {
            assert!(latest(t, "debt").is_some(), "{t} debt");
        }
        // DLR's last debt ladder is its 2023 10-K's.
        assert_eq!(latest("DLR", "debt").map(|s| s.ladder.date), NaiveDate::from_ymd_opt(2023, 12, 31));
    }

    /// Oracle's fiscal 2026 10-K, "Future principal payments for all
    /// borrowings" (R57 of accession 0001193125-26-277521), row by row as
    /// printed, in millions: 7,210, 10,145, 5,500, 7,250, 9,750, 90,250;
    /// total 130,105.
    #[test]
    fn oracle_fiscal_2026() {
        let o = at("ORCL", "debt", 2026, 5, 31);
        let want = [("Fiscal 2027", 7_210.0), ("Fiscal 2028", 10_145.0), ("Fiscal 2029", 5_500.0), ("Fiscal 2030", 7_250.0),
                    ("Fiscal 2031", 9_750.0), ("Fiscal 2032 and thereafter", 90_250.0)];
        let got: Vec<(&str, f64)> = o.ladder.years.iter().map(|(l, v)| (*l, v / 1e6)).collect();
        assert_eq!(got, want);
        assert_eq!(o.ladder.total / 1e6, 130_105.0);
        assert_eq!(due_within(&o, 2) / 1e6, 17_355.0);
    }

    /// A 10-Q with no remainder row: rolling twelve months, named by the
    /// month they end (DLR's March 2023 ladder).
    #[test]
    fn rolling() {
        let s = at("DLR", "debt", 2023, 3, 31);
        assert_eq!(s.ladder.years[0].0, "Twelve months to 2024-03");
        assert!(due_within(&s, 1) > 0.0);
    }

    /// Rows named by fiscal year: Oracle's fiscal year ends May 31, so at
    /// May 31, 2026 year one is fiscal 2027; Microsoft's (June 30) likewise.
    #[test]
    fn fiscal_years() {
        let o = at("ORCL", "debt", 2026, 5, 31);
        assert_eq!(o.ladder.years[0].0, "Fiscal 2027", "{:?}", o.ladder.years);
        assert!(o.complete);
        let m = latest("MSFT", "debt").unwrap();
        assert!(m.ladder.years.iter().any(|(l, _)| l.ends_with("and thereafter")));
        assert!(due_within(&o, 1) > 0.0 && due_within(&o, 5) >= due_within(&o, 2));
    }
}
