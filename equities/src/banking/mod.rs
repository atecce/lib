//! A commercial bank's deposits as the money stock counts them: its Call
//! Report's deposits (FFIEC 031/041, Schedule RC-E, as the FDIC publishes
//! them: perl/call_reports.pl) sorted into what the Federal Reserve's M1
//! and M2 include (its H.6 release's definitions, since May 2020) and what
//! they leave out.
//!
//! For a bank's domestic offices:
//!
//! - M1: the public's checking (transaction accounts, but the U.S.
//!   government's, banks' and other depository institutions', and foreign
//!   banks' and governments'; less checks in process of collection, which
//!   the Fed nets out so a check in transit isn't counted twice), and
//!   savings deposits, money market deposit accounts among them.
//! - M2: M1, and small time deposits (less than $100,000), less IRA and
//!   Keogh balances, which the Fed subtracts from them: all of them, for
//!   all banks together, wherever they're held. At one bank whose
//!   retirement accounts are mostly savings (Bank of America's, 2014), they
//!   exceed its small time deposits, and its M2 beyond M1 is negative: M1
//!   counts its retirement savings, M2 takes them back. Literal, as the Fed
//!   defines it; no allocation it doesn't make.
//! - Outside M2: larger time deposits, the excluded depositors' checking,
//!   the netted checks, retirement balances, and deposits in foreign offices.
//!
//! These add to the bank's total deposits, every quarter. Where they can't
//! be the Fed's own: the Call Report's balances are the quarter's end (the
//! H.6's, the month's average); its savings aren't split by depositor, so
//! they count whole; and the Fed's float has no bank's figure.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

pub mod cert_628;
pub mod cert_3510;
pub mod cert_7213;
pub mod cert_3511;
pub mod cert_33124;
pub mod cert_6548;
pub mod cert_4297;
pub mod cert_6384;
pub mod cert_9846;
pub mod cert_32992;

/// A bank whose Call Reports the library reads (perl/call_reports.pl).
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    /// As its charter names it.
    pub name: &'static str,
    /// Its holding company's ticker.
    pub holding_company: &'static str,
    /// Its FDIC certificate.
    pub certificate: u32,
    /// Its deposits each quarter, oldest first.
    pub deposits: fn() -> &'static [Deposits],
}

/// The ten largest U.S. commercial banks by assets at the end of 2026's
/// third quarter, largest first: what of their deposits M1 and M2 count,
/// beside M1 and M2 themselves, is how much of the money stock a few banks
/// hold. Their histories run from 1984 (Morgan Stanley's from 1990,
/// Goldman Sachs's from 2008, when they became bank holding companies'),
/// each under its certificate however its name changed (Chase Manhattan
/// Bank's is JPMorgan Chase Bank's; Branch Banking and Trust's, Truist's).
pub const BANKS: &[Bank] = &[
    Bank { name: "JPMorgan Chase Bank", holding_company: "JPM", certificate: 628, deposits: cert_628::deposits },
    Bank { name: "Bank of America", holding_company: "BAC", certificate: 3510, deposits: cert_3510::deposits },
    Bank { name: "Citibank", holding_company: "C", certificate: 7213, deposits: cert_7213::deposits },
    Bank { name: "Wells Fargo Bank", holding_company: "WFC", certificate: 3511, deposits: cert_3511::deposits },
    Bank { name: "Goldman Sachs Bank USA", holding_company: "GS", certificate: 33124, deposits: cert_33124::deposits },
    Bank { name: "U.S. Bank", holding_company: "USB", certificate: 6548, deposits: cert_6548::deposits },
    Bank { name: "Capital One", holding_company: "COF", certificate: 4297, deposits: cert_4297::deposits },
    Bank { name: "PNC Bank", holding_company: "PNC", certificate: 6384, deposits: cert_6384::deposits },
    Bank { name: "Truist Bank", holding_company: "TFC", certificate: 9846, deposits: cert_9846::deposits },
    Bank { name: "Morgan Stanley Bank", holding_company: "MS", certificate: 32992, deposits: cert_32992::deposits },
];

/// What M1 and M2 count of the banks' deposits together, each quarter's
/// end that every bank then reporting filed: (date, M1's, M2's, how many
/// banks).
pub fn money_counted() -> Vec<(NaiveDate, f64, f64, usize)> {
    let mut by_day: std::collections::BTreeMap<NaiveDate, (f64, f64, usize)> = Default::default();
    for b in BANKS {
        for d in (b.deposits)() {
            let (Some(m1), Some(m2)) = (d.m1(), d.m2()) else { continue };
            let e = by_day.entry(d.date).or_default();
            e.0 += m1;
            e.1 += m2;
            e.2 += 1;
        }
    }
    by_day.into_iter().map(|(d, (m1, m2, n))| (d, m1, m2, n)).collect()
}

/// A bank's deposits at a quarter's end, from its Call Report (in dollars):
/// each field the FDIC's name for its item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deposits {
    pub date: NaiveDate,
    /// DEP: all its offices'.
    pub total: f64,
    /// DEPDOM: its domestic offices'.
    pub domestic: f64,
    /// DEPFOR: its foreign offices'.
    pub foreign_offices: f64,
    /// TRN: transaction accounts (checking), domestic.
    pub transaction: f64,
    /// TRNUSGOV, TRNCBO, TRNFCFG: the U.S. government's; banks' and other
    /// depository institutions' in the U.S.; foreign banks' and
    /// governments'.
    pub transaction_us_government: f64,
    pub transaction_depository_institutions: f64,
    pub transaction_foreign_banks_and_governments: f64,
    /// DDT: demand deposits, the transaction accounts that pay no interest.
    pub demand: f64,
    /// CHCIC: cash items in process of collection.
    pub cash_items_in_collection: f64,
    /// NTR: nontransaction accounts (savings and time), domestic; not filed
    /// one quarter (June 1984).
    pub nontransaction: Option<f64>,
    /// NTRSMMDA, NTRSOTH: money market deposit accounts and other savings
    /// (not filed apart before 1987).
    pub money_market: Option<f64>,
    pub other_savings: Option<f64>,
    /// NTRTIME: time deposits.
    pub time: f64,
    /// NTRCDSM: time deposits of $100,000 or less.
    pub time_small: f64,
    /// NTRTMMED: of more than $100,000 to $250,000 (filed from 2010, when
    /// the insurance limit rose to it; before, NTRTMLGJ held them).
    pub time_to_insurance_limit: Option<f64>,
    /// NTRTMLGJ: of more than the insurance limit.
    pub time_large: f64,
    /// IRAKEOGH: IRA and Keogh plan deposits.
    pub ira_and_keogh: f64,
}

impl Deposits {
    /// Its savings deposits: money market and other, or, before they were
    /// filed apart, its nontransaction accounts but time deposits.
    pub fn savings(&self) -> Option<f64> {
        match (self.money_market, self.other_savings) {
            (Some(m), Some(o)) => Some(m + o),
            _ => self.nontransaction.map(|n| n - self.time),
        }
    }
    /// The depositors whose checking the money stock leaves out.
    pub fn excluded_checking(&self) -> f64 {
        self.transaction_us_government + self.transaction_depository_institutions + self.transaction_foreign_banks_and_governments
    }
    /// The public's checking, net of checks in collection: M1's.
    pub fn m1_checking(&self) -> f64 {
        self.transaction - self.excluded_checking() - self.cash_items_in_collection
    }
    /// Small time deposits less IRA and Keogh balances: M2's beyond M1
    /// (negative where its retirement balances exceed them).
    pub fn m2_time(&self) -> f64 {
        self.time_small - self.ira_and_keogh
    }
    /// What of its deposits M1 counts.
    pub fn m1(&self) -> Option<f64> {
        self.savings().map(|s| self.m1_checking() + s)
    }
    /// What of its deposits M2 counts.
    pub fn m2(&self) -> Option<f64> {
        self.m1().map(|m1| m1 + self.m2_time())
    }
}

impl Breakdown for Deposits {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    /// Its deposits by what the money stock makes of them; they add to its
    /// total.
    fn lines(&self) -> Vec<Line> {
        let Some(savings) = self.savings() else { return Vec::new() };
        let line = |name, v| Line::new(Measure::Deposits, Axis::Kind, name, v);
        vec![
            line("M1: the public's checking", self.m1_checking()),
            line("M1: savings and money market", savings),
            line("M2: small time deposits, less retirement accounts", self.m2_time()),
            line("Outside M2: larger time deposits", self.time - self.time_small),
            line("Outside M2: foreign offices", self.foreign_offices),
            line("Outside M2: governments', banks' and foreign checking", self.excluded_checking()),
            line("Outside M2: checks in collection", self.cash_items_in_collection),
            line("Outside M2: retirement accounts (IRA, Keogh)", self.ira_and_keogh),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Deposits && axis == Axis::Kind && self.savings().is_some()).then_some(self.total)
    }
}

/// Each quarter's deposits' identities, where any fails: the domestic and
/// foreign offices' to the total; checking and savings and time to the
/// domestic; the time deposits' sizes to their total; demand deposits
/// within checking.
pub fn gaps(all: &[Deposits]) -> Vec<String> {
    // The FDIC files each item in thousands: a sum of them, a few off.
    let near = |a: f64, b: f64| (a - b).abs() <= 5000.0;
    let mut out = Vec::new();
    for d in all {
        if !near(d.domestic + d.foreign_offices, d.total) { out.push(format!("{}: offices {} against {}", d.date, d.domestic + d.foreign_offices, d.total)) }
        if let Some(n) = d.nontransaction {
            if !near(d.transaction + n, d.domestic) { out.push(format!("{}: checking and savings {} against {}", d.date, d.transaction + n, d.domestic)) }
            if let (Some(m), Some(o)) = (d.money_market, d.other_savings) {
                if !near(m + o + d.time, n) { out.push(format!("{}: savings and time {} against {n}", d.date, m + o + d.time)) }
            }
        }
        let sizes = d.time_small + d.time_to_insurance_limit.unwrap_or(0.0) + d.time_large;
        if !near(sizes, d.time) { out.push(format!("{}: time by size {sizes} against {}", d.date, d.time)) }
        if d.demand > d.transaction + 5000.0 { out.push(format!("{}: demand {} over checking {}", d.date, d.demand, d.transaction)) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bank's deposits, every quarter it filed: the Call Report's
    /// identities hold; what the money stock counts and leaves out adds to
    /// its total; M1 and M2 count some of its deposits (M2 can count less
    /// than M1: crate::banking's note on retirement accounts); no
    /// quarter missing.
    #[test]
    fn every_banks_deposits_add_up() {
        for b in BANKS {
            let all = (b.deposits)();
            assert!(all.len() >= 70, "{}: {}", b.name, all.len());
            let found = gaps(all);
            assert!(found.is_empty(), "{}: {}", b.name, found.join("\n"));
            let found = crate::breakdown::gaps(all, 5000.0);
            assert!(found.is_empty(), "{}: {}", b.name, found.join("\n"));
            for d in all {
                let (Some(m1), Some(m2)) = (d.m1(), d.m2()) else { continue };
                assert!(0.0 < m1 && 0.0 < m2 && m1 <= d.total && m2 <= d.total, "{} {}: M1 {m1}, M2 {m2}, of {}", b.name, d.date, d.total);
            }
            for w in all.windows(2) {
                let days = (w[1].date - w[0].date).num_days();
                assert!((89..=92).contains(&days), "{}: {} then {}", b.name, w[0].date, w[1].date);
            }
        }
        let together = money_counted();
        assert_eq!(together.last().map(|t| t.3), Some(BANKS.len()));
    }
}
