//! A retail investor's federal income tax, as Form 1040 computes it: the
//! code's arithmetic, pure, with each year's figures as data.
//!
//! What a return built from brokerage records needs, and nothing it doesn't:
//!
//! - **Ordinary income** (§1): wages, interest, ordinary dividends, IRA
//!   distributions, short-term gains, taxed through the year's brackets
//!   after the standard deduction (§63).
//! - **Capital gains** (§1(h), §1211, §1212, §1222): netted with the
//!   carryovers by `capital_gains::net` (Schedule D); a net loss deducted up
//!   to $3,000, the rest carried by character.
//! - **The preferential rates** (§1(h)): long-term gains and qualified
//!   dividends at 0%, 15% or 20%, stacked above ordinary income, as the
//!   Qualified Dividends and Capital Gain Tax Worksheet stacks them.
//! - **The net investment income tax** (§1411): 3.8% of the smaller of net
//!   investment income and modified AGI over a threshold that isn't indexed.
//! - **The early-distribution penalty** (§72(t)): 10% of an IRA's
//!   distributions before 59½, unless an exception applies (the caller says
//!   which are early). Losses don't offset it: it's on the distribution.
//!
//! Elsewhere in this crate: holding periods and tax lots (`lots`), wash
//! sales (§1091, `lots::wash_sales`). Not modelled here: itemized
//! deductions, credits, the alternative minimum tax, state tax, the 28%
//! rate on collectibles (gold funds such as GLD are collectibles), §1250
//! recapture, §1256 contracts' 60/40 split, the qualified dividend holding
//! period (61 days: the caller decides which dividends qualify).
//!
//! The figures: the brackets, standard deduction and capital gains
//! thresholds the IRS publishes each year (Rev. Proc. 2023-34 for 2024;
//! for 2025 as the One Big Beautiful Bill Act of July 2025 set them;
//! Rev. Proc. 2025-32 for 2026). Single and married filing jointly so far.

use crate::capital_gains;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Single,
    MarriedJointly,
}

/// A year's figures for one filing status.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schedule {
    pub year: i32,
    pub status: Status,
    pub standard_deduction: f64,
    /// The ordinary brackets: each rate up to its top (taxable income);
    /// the last's top is infinite.
    pub brackets: [(f64, f64); 7],
    /// Taxable income up to which long-term gains are taxed at 0%, and up
    /// to which at 15% (20% above).
    pub zero_rate_to: f64,
    pub fifteen_rate_to: f64,
    /// §1411's threshold on modified AGI.
    pub niit_threshold: f64,
    /// The capital loss deduction's limit (§1211(b)).
    pub loss_limit: f64,
}

const RATES: [f64; 7] = [0.10, 0.12, 0.22, 0.24, 0.32, 0.35, 0.37];

fn brackets(tops: [f64; 6]) -> [(f64, f64); 7] {
    let mut b = [(f64::INFINITY, 0.37); 7];
    for i in 0..6 {
        b[i] = (tops[i], RATES[i]);
    }
    b
}

/// The year's figures, where this module has them.
pub fn schedule(year: i32, status: Status) -> Option<Schedule> {
    let (standard_deduction, tops, zero_rate_to, fifteen_rate_to, niit_threshold) = match (year, status) {
        // 2024: Rev. Proc. 2023-34, Tables 1 and 3, the standard deduction
        // and §1(h)'s maximum zero and 15% rate amounts (checked against the
        // document, 2026-12-07). 2025: Rev. Proc. 2024-40 likewise, but the
        // standard deduction as the One Big Beautiful Bill Act (P.L. 119-21,
        // §70102) raised it, from $15,000 and $30,000.
        (2024, Status::Single) => (14_600.0, [11_600.0, 47_150.0, 100_525.0, 191_950.0, 243_725.0, 609_350.0], 47_025.0, 518_900.0, 200_000.0),
        (2024, Status::MarriedJointly) => (29_200.0, [23_200.0, 94_300.0, 201_050.0, 383_900.0, 487_450.0, 731_200.0], 94_050.0, 583_750.0, 250_000.0),
        (2025, Status::Single) => (15_750.0, [11_925.0, 48_475.0, 103_350.0, 197_300.0, 250_525.0, 626_350.0], 48_350.0, 533_400.0, 200_000.0),
        (2025, Status::MarriedJointly) => (31_500.0, [23_850.0, 96_950.0, 206_700.0, 394_600.0, 501_050.0, 751_600.0], 96_700.0, 600_050.0, 250_000.0),
        // Rev. Proc. 2025-32, §4.01 Table 3, §4.03, §4.14 (checked against
        // the document, 2026-12-07).
        (2026, Status::Single) => (16_100.0, [12_400.0, 50_400.0, 105_700.0, 201_750.0, 256_200.0, 640_600.0], 49_450.0, 545_500.0, 200_000.0),
        (2026, Status::MarriedJointly) => (32_200.0, [24_800.0, 100_800.0, 211_400.0, 403_550.0, 512_450.0, 768_700.0], 98_900.0, 613_700.0, 250_000.0),
        _ => return None,
    };
    Some(Schedule { year, status, standard_deduction, brackets: brackets(tops), zero_rate_to, fifteen_rate_to, niit_threshold, loss_limit: 3_000.0 })
}

/// Tax on `taxable` income at the ordinary brackets.
pub fn ordinary_tax(s: &Schedule, taxable: f64) -> f64 {
    let mut tax = 0.0;
    let mut floor = 0.0;
    for (top, rate) in s.brackets {
        if taxable <= floor {
            break;
        }
        tax += (taxable.min(top) - floor) * rate;
        floor = top;
    }
    tax
}

/// Tax on `taxable` income of which `preferential` (long-term gains and
/// qualified dividends) is taxed at 0/15/20%, stacked on top of the rest
/// (the Qualified Dividends and Capital Gain Tax Worksheet). Never more
/// than the ordinary tax on all of it.
pub fn worksheet_tax(s: &Schedule, taxable: f64, preferential: f64) -> f64 {
    let taxable = taxable.max(0.0);
    let preferential = preferential.clamp(0.0, taxable);
    let ordinary = taxable - preferential;
    // The preferential income sits from `ordinary` to `taxable`.
    let within = |lo: f64, hi: f64| (taxable.min(hi) - ordinary.max(lo)).max(0.0);
    let at_15 = within(s.zero_rate_to, s.fifteen_rate_to);
    let at_20 = within(s.fifteen_rate_to, f64::INFINITY);
    let tax = ordinary_tax(s, ordinary) + 0.15 * at_15 + 0.20 * at_20;
    tax.min(ordinary_tax(s, taxable))
}

/// A year's income as the brokerage and the employer report it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Income {
    pub wages: f64,
    /// Taxable interest (1099-INT).
    pub interest: f64,
    /// Ordinary dividends (1099-DIV box 1a), of which `qualified_dividends`
    /// (box 1b) take the preferential rates.
    pub ordinary_dividends: f64,
    pub qualified_dividends: f64,
    /// Taxable IRA distributions, of which `early_distributions` were
    /// taken before 59½ with no exception.
    pub ira_distributions: f64,
    pub early_distributions: f64,
    /// The year's net short- and long-term gains (negative: losses), and
    /// the losses carried in (positive).
    pub short_term: f64,
    pub long_term: f64,
    pub short_carryover: f64,
    pub long_carryover: f64,
    /// Any other ordinary income.
    pub other: f64,
}

/// The return, line by line where it matters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Return {
    pub adjusted_gross_income: f64,
    pub taxable_income: f64,
    pub capital_loss_deduction: f64,
    /// Long-term gains and qualified dividends taxed at the preferential rates.
    pub preferential: f64,
    pub income_tax: f64,
    pub net_investment_income_tax: f64,
    pub early_distribution_penalty: f64,
    pub total_tax: f64,
    /// Losses carried to next year, by character.
    pub short_carryover: f64,
    pub long_carryover: f64,
    /// The tax on one more dollar of ordinary income, and of long-term gain.
    pub marginal_ordinary: f64,
    pub marginal_long_term: f64,
}

/// The federal return for a year, or None where the year's figures aren't
/// in `schedule`.
pub fn federal(year: i32, status: Status, income: Income) -> Option<Return> {
    let s = schedule(year, status)?;
    Some(compute(&s, income))
}

fn compute(s: &Schedule, i: Income) -> Return {
    let netted = capital_gains::net(capital_gains::Year {
        short_term: i.short_term, long_term: i.long_term,
        short_carryover: i.short_carryover, long_carryover: i.long_carryover, limit: s.loss_limit,
    });
    let gains = netted.short_term_taxed + netted.long_term_taxed - netted.deduction;
    let agi = i.wages + i.interest + i.ordinary_dividends + i.ira_distributions + i.other + gains;
    let taxable = (agi - s.standard_deduction).max(0.0);
    let preferential = (netted.long_term_taxed + i.qualified_dividends).min(taxable);
    let income_tax = worksheet_tax(s, taxable, preferential);
    // §1411: interest, dividends and net gains (not IRA distributions or wages).
    let investment = (i.interest + i.ordinary_dividends + gains.max(0.0)).max(0.0);
    let niit = 0.038 * investment.min((agi - s.niit_threshold).max(0.0));
    let penalty = 0.10 * i.early_distributions.max(0.0);
    let total = income_tax + niit + penalty;
    Return {
        adjusted_gross_income: agi, taxable_income: taxable, capital_loss_deduction: netted.deduction,
        preferential, income_tax, net_investment_income_tax: niit, early_distribution_penalty: penalty, total_tax: total,
        short_carryover: netted.short_carryover, long_carryover: netted.long_carryover,
        marginal_ordinary: marginal(s, i, |i| i.other += 1.0, total),
        marginal_long_term: marginal(s, i, |i| i.long_term += 1.0, total),
    }
}

/// The total tax's change for one more dollar, `bump` saying of what.
fn marginal(s: &Schedule, mut i: Income, bump: impl Fn(&mut Income), total: f64) -> f64 {
    bump(&mut i);
    let netted = capital_gains::net(capital_gains::Year {
        short_term: i.short_term, long_term: i.long_term,
        short_carryover: i.short_carryover, long_carryover: i.long_carryover, limit: s.loss_limit,
    });
    let gains = netted.short_term_taxed + netted.long_term_taxed - netted.deduction;
    let agi = i.wages + i.interest + i.ordinary_dividends + i.ira_distributions + i.other + gains;
    let taxable = (agi - s.standard_deduction).max(0.0);
    let preferential = (netted.long_term_taxed + i.qualified_dividends).min(taxable);
    let investment = (i.interest + i.ordinary_dividends + gains.max(0.0)).max(0.0);
    let after = worksheet_tax(s, taxable, preferential) + 0.038 * investment.min((agi - s.niit_threshold).max(0.0)) + 0.10 * i.early_distributions.max(0.0);
    after - total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn ordinary_brackets() {
        let s = schedule(2026, Status::Single).unwrap();
        // 12,400 at 10%, 38,000 at 12%, 9,600 at 22%.
        assert!(close(ordinary_tax(&s, 60_000.0), 1_240.0 + 4_560.0 + 2_112.0));
        let s = schedule(2024, Status::Single).unwrap();
        assert!(close(ordinary_tax(&s, 50_000.0), 1_160.0 + 4_266.0 + 627.0));
        assert_eq!(ordinary_tax(&s, 0.0), 0.0);
    }

    #[test]
    fn gains_stack_on_ordinary_income() {
        let s = schedule(2026, Status::Single).unwrap();
        // 30,000 ordinary, then 30,000 long-term: 19,450 of it fits under the
        // 0% line at 49,450, the other 10,550 at 15%.
        let tax = worksheet_tax(&s, 60_000.0, 30_000.0);
        assert!(close(tax, 1_240.0 + 17_600.0 * 0.12 + 10_550.0 * 0.15), "{}", tax);
        // All gains, under the line: nothing.
        assert_eq!(worksheet_tax(&s, 40_000.0, 40_000.0), 0.0);
    }

    #[test]
    fn a_return_with_a_carried_loss_an_early_withdrawal_and_the_niit() {
        // A 5,000 short-term loss against wages: 3,000 deducted, 2,000 carried.
        let r = federal(2026, Status::Single, Income { wages: 40_000.0, short_term: -5_000.0, ..Default::default() }).unwrap();
        assert!(close(r.capital_loss_deduction, 3_000.0) && close(r.short_carryover, 2_000.0));
        assert!(close(r.adjusted_gross_income, 37_000.0) && close(r.taxable_income, 20_900.0));
        // An early IRA withdrawal: ordinary income, and 10% on top that a loss
        // doesn't reduce.
        let r = federal(2026, Status::Single, Income { ira_distributions: 10_000.0, early_distributions: 10_000.0, short_term: -3_000.0, ..Default::default() }).unwrap();
        assert!(close(r.early_distribution_penalty, 1_000.0));
        assert!(close(r.taxable_income, 0.0) && close(r.total_tax, 1_000.0));
        // NIIT: 3.8% of the smaller of 30,000 of gains and 20,000 over the threshold.
        let r = federal(2026, Status::Single, Income { wages: 190_000.0, long_term: 30_000.0, ..Default::default() }).unwrap();
        assert!(close(r.net_investment_income_tax, 760.0), "{}", r.net_investment_income_tax);
        assert!(close(r.marginal_long_term, 0.15 + 0.038), "{}", r.marginal_long_term);
    }

    #[test]
    fn marginal_rates_at_the_bottom() {
        // Under the standard deduction a dollar costs nothing; just above it, 10%.
        let r = federal(2026, Status::Single, Income { wages: 10_000.0, ..Default::default() }).unwrap();
        assert!(close(r.marginal_ordinary, 0.0) && close(r.marginal_long_term, 0.0));
        let r = federal(2026, Status::Single, Income { wages: 20_000.0, ..Default::default() }).unwrap();
        assert!(close(r.marginal_ordinary, 0.10));
    }
}
