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
//!   Keogh balances, which the Fed subtracts from them.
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
    /// Small time deposits less IRA and Keogh balances: M2's beyond M1.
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
            line("M2: small time deposits", self.m2_time()),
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
    let near = |a: f64, b: f64| (a - b).abs() <= 1000.0;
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
        if d.demand > d.transaction + 1000.0 { out.push(format!("{}: demand {} over checking {}", d.date, d.demand, d.transaction)) }
    }
    out
}
