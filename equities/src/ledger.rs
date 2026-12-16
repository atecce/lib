//! The tax ledger: every taxable event in the owner's brokerage records,
//! in the order it happened, with what it did to its year's taxable income
//! at that moment. Each year is a state: the short- and long-term gains so
//! far and the losses carried in, netted as Schedule D nets them
//! (capital_gains); an event moves it, and the ledger keeps the state after
//! each event and the change the event made: to the short- and long-term
//! gains taxed and to the loss deducted from ordinary income. The year's
//! end carries its losses into the next.
//!
//! An event is a sale, by lot (`lots::book`), its gain as reported after
//! wash sales: a loss washed by a purchase 30 days either side is
//! disallowed then (`lots::wash_sales`) and claimed when the replacement is
//! sold clean (`lots::follow`); an option's expiry; and a dividend, ordinary
//! income (whether qualified the records don't say). Order matters for the
//! state, not the year's total: each event's change is its effect given
//! everything before it that year, and the changes sum to the year.
//!
//! For deciding, not filing: the 1099-B is the record (lots' caveats hold:
//! no substantially identical securities but calls on the stock, no option
//! premiums in stock cost).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate};

use crate::capital_gains::{net, Netted, Year};
use crate::lots::{book, follow, long_term, trades, wash_sales, Row};

/// One taxable event and the year's state after it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Entry {
    pub day: NaiveDate,
    pub account: String,
    pub security: String,
    /// "sale", "expiry", "claim" (a deferred loss claimed with no sale on
    /// record), "dividend".
    pub what: String,
    /// Its own gain or income, as reported: after the loss it had washed
    /// added back, and the deferred losses it claimed taken off.
    pub short_term: f64,
    pub long_term: f64,
    pub ordinary: f64,
    /// Loss disallowed at it (deferred into a replacement), and deferred
    /// loss it claimed.
    pub washed: f64,
    pub claimed: f64,
    /// The year so far, after it: netted with the losses carried in.
    pub taxed_short: f64,
    pub taxed_long: f64,
    pub deduction: f64,
    pub ordinary_so_far: f64,
    /// What it changed.
    pub change_taxed_short: f64,
    pub change_taxed_long: f64,
    pub change_deduction: f64,
}

/// The ledger of `rows` (every account's, the IRAs' trades counting only
/// for washes), from the losses carried into the first year (`limit`: the
/// deduction's, 3,000 or 1,500 married filing separately).
#[uniffi::export]
pub fn ledger(rows: Vec<Row>, short_carryover: f64, long_carryover: f64, limit: f64) -> Vec<Entry> {
    let iras: BTreeSet<&str> = rows.iter().filter(|r| r.ira).map(|r| r.account.as_str()).collect();
    let (taxable, everywhere) = trades(&rows);
    let b = book(&taxable);
    let washes = wash_sales(&b.realized, &everywhere);
    let deferred = follow(&washes, &b.realized, &everywhere, |a| iras.contains(a));
    type Lot = (String, String, NaiveDate, NaiveDate);
    let mut disallowed: BTreeMap<Lot, f64> = BTreeMap::new();
    for w in &washes {
        *disallowed.entry((w.account.clone(), w.security.clone(), w.acquired, w.sold)).or_default() += w.disallowed;
    }
    let mut claimed: BTreeMap<Lot, f64> = BTreeMap::new();
    let mut unsold = Vec::new();
    for c in &deferred.claims {
        if c.long_term.is_some() {
            *claimed.entry((c.account.clone(), c.security.clone(), c.acquired, c.on)).or_default() += c.amount;
        } else {
            unsold.push(c);
        }
    }
    // The sales, a lot's records on one day together.
    let mut sales: BTreeMap<(NaiveDate, String, String, NaiveDate, bool), (f64, bool)> = BTreeMap::new();
    for r in &b.realized {
        let e = sales.entry((r.closed, r.account.clone(), r.security.clone(), r.acquired, r.long_term)).or_insert((0.0, false));
        e.0 += r.gain();
        // An expiry: proceeds or cost of nothing.
        e.1 |= crate::lots::occ(&r.security).is_some() && (r.proceeds == 0.0 || r.cost == 0.0);
    }
    let mut events: Vec<Entry> = Vec::new();
    let blank = |day, account: &str, security: &str, what: &str| Entry {
        day, account: account.into(), security: security.into(), what: what.into(), short_term: 0.0, long_term: 0.0, ordinary: 0.0,
        washed: 0.0, claimed: 0.0, taxed_short: 0.0, taxed_long: 0.0, deduction: 0.0, ordinary_so_far: 0.0,
        change_taxed_short: 0.0, change_taxed_long: 0.0, change_deduction: 0.0 };
    for ((day, account, security, acquired, lt), (gain, expiry)) in sales {
        let key = (account.clone(), security.clone(), acquired, day);
        let washed = disallowed.get(&key).copied().unwrap_or(0.0);
        let claim = claimed.get(&key).copied().unwrap_or(0.0);
        let mut e = blank(day, &account, &security, if expiry { "expiry" } else { "sale" });
        let reported = gain + washed - claim;
        if lt { e.long_term = reported } else { e.short_term = reported }
        (e.washed, e.claimed) = (washed, claim);
        events.push(e);
    }
    for c in unsold {
        let mut e = blank(c.on, &c.account, &c.security, "claim");
        if long_term(c.acquired, c.on) { e.long_term = -c.amount } else { e.short_term = -c.amount }
        e.claimed = c.amount;
        events.push(e);
    }
    for r in rows.iter().filter(|r| !r.ira && r.ty == "dividend") {
        let mut e = blank(r.date, &r.account, &r.security, "dividend");
        e.ordinary = r.amount;
        events.push(e);
    }
    events.sort_by(|a, b| (a.day, &a.account, &a.security, &a.what).cmp(&(b.day, &b.account, &b.security, &b.what)));

    // The state machine: each year from the losses carried in.
    let (mut carry_short, mut carry_long) = (short_carryover, long_carryover);
    let mut year = events.first().map(|e| e.day.year());
    let (mut st, mut lt, mut ordinary) = (0.0, 0.0, 0.0);
    let state = |st: f64, lt: f64, cs: f64, cl: f64| net(Year { short_term: st, long_term: lt, short_carryover: cs, long_carryover: cl, limit });
    let mut before: Netted = state(0.0, 0.0, carry_short, carry_long);
    for e in events.iter_mut() {
        if Some(e.day.year()) != year {
            // The year ends: its losses carry into the next (a year with no
            // events between passes them on as they were).
            let end = state(st, lt, carry_short, carry_long);
            (carry_short, carry_long) = (end.short_carryover, end.long_carryover);
            (st, lt, ordinary) = (0.0, 0.0, 0.0);
            year = Some(e.day.year());
            before = state(0.0, 0.0, carry_short, carry_long);
        }
        st += e.short_term;
        lt += e.long_term;
        ordinary += e.ordinary;
        let after = state(st, lt, carry_short, carry_long);
        (e.taxed_short, e.taxed_long, e.deduction, e.ordinary_so_far) = (after.short_term_taxed, after.long_term_taxed, after.deduction, ordinary);
        e.change_taxed_short = after.short_term_taxed - before.short_term_taxed;
        e.change_taxed_long = after.long_term_taxed - before.long_term_taxed;
        e.change_deduction = after.deduction - before.deduction;
        before = after;
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn row(security: &str, date: NaiveDate, ty: &str, q: f64, amount: f64) -> Row {
        Row { account: "a".into(), security: security.into(), kind: "equity".into(), date, ty: ty.into(), quantity: q, amount, ira: false }
    }

    #[test]
    fn each_event_moves_its_year() {
        let rows = vec![
            row("X", day(2020, 1, 2), "buy", 10.0, 1000.0),
            row("Y", day(2020, 1, 2), "buy", 10.0, 6000.0),
            // A 5,000 short-term gain, then a 6,000 loss: the second takes the
            // gain away and deducts 1,000.
            row("X", day(2020, 3, 2), "sell", -10.0, -6000.0),
            row("Y", day(2020, 6, 1), "sell", -10.0, 0.0),
        ];
        let l = ledger(rows, 0.0, 0.0, 3000.0);
        assert_eq!(l.len(), 2);
        assert!((l[0].change_taxed_short - 5000.0).abs() < 1e-9);
        assert!((l[1].change_taxed_short + 5000.0).abs() < 1e-9);
        assert!((l[1].taxed_short).abs() < 1e-9);
        // 6,000 loss against 5,000 gain: 1,000 deducted.
        assert!((l[1].deduction - 1000.0).abs() < 1e-9);
    }

    #[test]
    fn a_washed_loss_waits_for_its_replacement() {
        let rows = vec![
            row("X", day(2020, 1, 2), "buy", 10.0, 1000.0),
            row("X", day(2020, 3, 2), "sell", -10.0, -600.0),
            // Bought back within 30 days: the 400 loss is disallowed.
            row("X", day(2020, 3, 20), "buy", 10.0, 600.0),
            // Sold clean in 2021 for what it cost, held over a year: the 400
            // is claimed then, long-term.
            row("X", day(2021, 6, 1), "sell", -10.0, -600.0),
        ];
        let l = ledger(rows, 0.0, 0.0, 3000.0);
        assert_eq!(l.len(), 2);
        assert!((l[0].short_term).abs() < 1e-9 && (l[0].washed - 400.0).abs() < 1e-9);
        assert!((l[0].change_deduction).abs() < 1e-9);
        assert!((l[1].long_term + 400.0).abs() < 1e-9 && (l[1].claimed - 400.0).abs() < 1e-9);
        assert!((l[1].change_deduction - 400.0).abs() < 1e-9);
    }

    #[test]
    fn a_years_losses_carry_into_the_next() {
        let rows = vec![
            row("X", day(2020, 1, 2), "buy", 10.0, 10_000.0),
            row("X", day(2020, 3, 2), "sell", -10.0, -2_000.0),
            row("Y", day(2021, 1, 2), "buy", 10.0, 1_000.0),
            row("Y", day(2021, 3, 2), "sell", -10.0, -4_000.0),
        ];
        let l = ledger(rows, 0.0, 0.0, 3000.0);
        // 2020: 8,000 lost, 3,000 deducted, 5,000 carried. 2021: a 3,000
        // gain against it: none taxed, 2,000 still carried.
        assert!((l[0].deduction - 3000.0).abs() < 1e-9);
        assert!((l[1].taxed_short).abs() < 1e-9 && (l[1].change_taxed_short).abs() < 1e-9);
    }
}
