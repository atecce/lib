//! A car maker and its lender, apart.
//!
//! Ford, GM, Toyota and Honda each own a captive finance company (Ford
//! Credit, GM Financial, Toyota Financial Services, Honda Financial
//! Services) that lends to their buyers and dealers. Consolidated, the
//! lender's balance sheet, a bank's (nine dollars of debt to each of
//! equity), is added line by line to the maker's. Book value, earnings,
//! leverage and ROE then describe neither business, and none of them
//! compares with Tesla's, which has no lender (`industries/auto/FINANCE.md`).
//!
//! Each lender files its own 10-K. Composed as Berkshire's statements are
//! (`src/companies/brk/mod.rs`), the company is two parts that sum to the whole:
//!
//! - **financial**: the lender, from its own statements;
//! - **automotive**: the rest, the consolidated totals less the lender's.
//!   This is Ford's "Company excluding Ford Credit". It also carries what
//!   consolidation eliminated between the two (the maker's investment in
//!   its lender, intercompany receivables), which the filings don't give
//!   year by year.

use crate::BalanceSheet;

/// What the composition needs of a year's statements: balance sheet totals
/// at the year end, and the year's net income. Dollars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Totals {
    pub assets: f64,
    pub liabilities: f64,
    /// The parent's shareholders' equity (noncontrolling interests aside).
    pub equity: f64,
    /// Borrowings, where reported consistently.
    pub debt: Option<f64>,
    /// Attributable to the parent.
    pub net_income: f64,
}

impl BalanceSheet for Totals {
    fn total_assets(&self) -> f64 {
        self.assets
    }
    fn total_liabilities(&self) -> f64 {
        self.liabilities
    }
}

impl Totals {
    /// Net income over equity at the start of the year.
    pub fn roe(&self, prior: &Totals) -> f64 {
        self.net_income / prior.equity
    }
    /// Assets per dollar of equity.
    pub fn leverage(&self) -> f64 {
        self.assets / self.equity
    }
    /// Debt per dollar of equity.
    pub fn debt_to_equity(&self) -> Option<f64> {
        self.debt.map(|d| d / self.equity)
    }
}

/// A car maker as its two businesses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Composed {
    pub automotive: Totals,
    pub financial: Totals,
}

impl Composed {
    /// The consolidated statements less the lender's own: the automotive
    /// part is what remains. Debt only where both report it and the
    /// lender's is part of the consolidated (a consolidated figure below
    /// the lender's alone was misread).
    pub fn split(consolidated: Totals, lender: Totals) -> Composed {
        let debt = match (consolidated.debt, lender.debt) {
            (Some(c), Some(l)) if c >= l && c <= consolidated.liabilities => Some(c - l),
            _ => None,
        };
        Composed {
            automotive: Totals {
                assets: consolidated.assets - lender.assets,
                liabilities: consolidated.liabilities - lender.liabilities,
                equity: consolidated.equity - lender.equity,
                debt,
                net_income: consolidated.net_income - lender.net_income,
            },
            financial: lender,
        }
    }

    /// The parts summed: the consolidated totals again.
    pub fn consolidated(&self) -> Totals {
        let (a, f) = (&self.automotive, &self.financial);
        Totals {
            assets: a.assets + f.assets,
            liabilities: a.liabilities + f.liabilities,
            equity: a.equity + f.equity,
            debt: a.debt.zip(f.debt).map(|(x, y)| x + y),
            net_income: a.net_income + f.net_income,
        }
    }

    /// The lender's share of the consolidated assets.
    pub fn financial_share_of_assets(&self) -> f64 {
        self.financial.assets / self.consolidated().assets
    }
}

impl BalanceSheet for Composed {
    fn total_assets(&self) -> f64 {
        self.automotive.total_assets() + self.financial.total_assets()
    }
    fn total_liabilities(&self) -> f64 {
        self.automotive.total_liabilities() + self.financial.total_liabilities()
    }
}

/// One year end of a car maker that presents its own split (Toyota's
/// "non-financial services businesses" and "financial services business",
/// Honda's and its "finance subsidiaries"), totals only, in millions of
/// its currency: assets, liabilities and debt at the year end, and
/// earnings for the year ending then (net income to the parent for
/// Toyota; profit before income taxes for Honda, which splits nothing
/// below it). The eliminations between the two are given apart.
pub struct YearByBusiness {
    pub year_end: chrono::NaiveDate,
    /// (assets, liabilities, debt, earnings)
    pub non_financial_services: (f64, f64, f64, f64),
    pub financial_services: (f64, f64, f64, f64),
    /// (assets, liabilities, earnings)
    pub elimination: (f64, f64, f64),
}

/// A year ending March 31st (the Japanese fiscal year).
pub(crate) const fn year_by_business_march(y: i32, nfs: (f64, f64, f64, f64), fs: (f64, f64, f64, f64), elimination: (f64, f64, f64)) -> YearByBusiness {
    let year_end = match chrono::NaiveDate::from_ymd_opt(y, 3, 31) { Some(d) => d, None => panic!("no such day") };
    YearByBusiness { year_end, non_financial_services: nfs, financial_services: fs, elimination }
}

impl YearByBusiness {
    /// As `Composed`: the eliminations with the automotive part (as Ford's
    /// and GM's residual carries them), each business's equity its net
    /// assets.
    pub fn composed(&self) -> Composed {
        let ((na, nl, nd, nn), (fa, fl, fd, fn_), (ea, el, en)) = (self.non_financial_services, self.financial_services, self.elimination);
        let m = 1e6;
        Composed {
            automotive: Totals { assets: m * (na + ea), liabilities: m * (nl + el), equity: m * (na + ea - nl - el), debt: Some(m * nd), net_income: m * (nn + en) },
            financial: Totals { assets: m * fa, liabilities: m * fl, equity: m * (fa - fl), debt: Some(m * fd), net_income: m * fn_ },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: f64 = 1e9;

    /// Ford, 2025 (10-K 0000037996-26-000015), and Ford Credit
    /// (0000038009-26-*): the parts sum to the whole, and the debt splits
    /// as Ford's balance sheet splits it ("Company excluding Ford Credit":
    /// $5,550M within a year and $16,369M long term).
    #[test]
    fn ford_2025_splits_and_sums() {
        let ford = Totals { assets: 289.160 * B, liabilities: 253.180 * B, equity: 35.952 * B,
                            debt: Some(163.336 * B), net_income: -8.162 * B };
        let credit = Totals { assets: 162.453 * B, liabilities: 147.649 * B, equity: 14.804 * B,
                              debt: Some(141.417 * B), net_income: 2.175 * B };
        let c = Composed::split(ford, credit);
        let whole = c.consolidated();
        for (part, total) in [(whole.assets, ford.assets), (whole.liabilities, ford.liabilities),
                              (whole.equity, ford.equity), (whole.net_income, ford.net_income),
                              (whole.debt.unwrap(), ford.debt.unwrap()), (c.total_assets(), ford.assets)] {
            assert!((part - total).abs() < 1.0, "{} against {}", part, total);
        }
        let auto_debt = c.automotive.debt.unwrap();
        assert!((auto_debt - (5.550 + 16.369) * B).abs() < 1e6, "{}", auto_debt);
        // The lender: 56% of the assets, 10 dollars of debt to each of equity.
        assert!((c.financial_share_of_assets() - 0.562).abs() < 0.001);
        assert!((c.financial.debt_to_equity().unwrap() - 9.55).abs() < 0.01);
        // The maker alone: about a dollar of debt to each of equity.
        assert!((c.automotive.debt_to_equity().unwrap() - 1.03).abs() < 0.01);
    }

    #[test]
    fn misread_debt_is_left_out() {
        let t = |assets, debt| Totals { assets, liabilities: assets * 0.9, equity: assets * 0.1, debt: Some(debt), net_income: 0.0 };
        assert_eq!(Composed::split(t(100.0, 1.0), t(50.0, 40.0)).automotive.debt, None);
    }
}
