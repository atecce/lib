//! Tax lots from an account's trades: each purchase a lot, kept with its
//! date and cost; each sale consuming the oldest lots first (first in,
//! first out, a broker's default) and realizing a gain, short-term or
//! long-term by how long the lot was held. Pure: the trades come from the
//! caller (a broker's records), the lots and gains go back to it.
//!
//! A sale with no lot to consume opens a short position (a short sale, an
//! option written), and a purchase closes it; splits scale the open lots
//! and keep their cost. What the records can't account for (shares that
//! came in by transfer, without a purchase) is reported, not guessed.
//!
//! Not modelled: wash sales (a loss disallowed when the same security is
//! bought within 30 days), the cost an exercised option adds to its stock,
//! and a spin-off's share of its parent's cost. A broker's 1099-B applies
//! them; these are for deciding, not filing.

use std::collections::{BTreeMap, VecDeque};

use chrono::{Months, NaiveDate};

/// What happened to a position.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Bought `quantity` for `cost` (fees included).
    Buy { quantity: f64, cost: f64 },
    /// Sold `quantity` for `proceeds` (fees taken off).
    Sell { quantity: f64, proceeds: f64 },
    /// Each share became `ratio` shares (2: two-for-one; 0.1: one-for-ten).
    Split { ratio: f64 },
    /// An option expired worthless: whatever is open closes at nothing.
    Expire,
}

/// A trade in an account.
#[derive(Clone, Debug, PartialEq)]
pub struct Trade {
    pub account: String,
    pub security: String,
    pub date: NaiveDate,
    pub event: Event,
}

/// An open lot: `quantity` held since `acquired` for `cost` (negative
/// quantity: short, opened for `cost` received, as a negative number).
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub account: String,
    pub security: String,
    pub acquired: NaiveDate,
    pub quantity: f64,
    pub cost: f64,
}

/// A gain realized: `quantity` of a lot from `acquired`, closed on `closed`.
#[derive(Clone, Debug, PartialEq)]
pub struct Realized {
    pub account: String,
    pub security: String,
    pub acquired: NaiveDate,
    pub closed: NaiveDate,
    pub quantity: f64,
    pub proceeds: f64,
    pub cost: f64,
    pub long_term: bool,
}

impl Realized {
    pub fn gain(&self) -> f64 { self.proceeds - self.cost }
}

/// A sale or purchase the records didn't cover: its part beyond the lots
/// on record, closed at no cost, for a person to supply the basis.
#[derive(Clone, Debug, PartialEq)]
pub struct Unmatched {
    pub account: String,
    pub security: String,
    pub date: NaiveDate,
    pub quantity: f64,
}

#[derive(Debug, Default)]
pub struct Book {
    pub open: Vec<Lot>,
    pub realized: Vec<Realized>,
    pub unmatched: Vec<Unmatched>,
}

/// Held more than a year: closed after the anniversary of the day acquired.
pub fn long_term(acquired: NaiveDate, closed: NaiveDate) -> bool {
    acquired.checked_add_months(Months::new(12)).is_some_and(|a| closed > a)
}

/// Quantities this close are the same (fractional shares, float sums).
const EPSILON: f64 = 1e-9;

/// The lots and gains of `trades`, each account and security apart, in date
/// order (a day's purchases before its sales, so a lot bought and sold the
/// same day is matched).
pub fn book(trades: &[Trade]) -> Book {
    let mut sorted: Vec<&Trade> = trades.iter().collect();
    let order = |e: &Event| match e { Event::Split { .. } => 0, Event::Buy { .. } => 1, Event::Sell { .. } => 2, Event::Expire => 3 };
    sorted.sort_by(|a, b| a.date.cmp(&b.date).then(order(&a.event).cmp(&order(&b.event))));
    let mut positions: BTreeMap<(String, String), VecDeque<Lot>> = BTreeMap::new();
    let mut book = Book::default();
    // Positions ever held long: a sale beyond their lots is a gap in the
    // record, not a short sale.
    let mut held_long: std::collections::BTreeSet<(String, String)> = Default::default();
    for t in sorted {
        let at = (t.account.clone(), t.security.clone());
        let lots = positions.entry(at.clone()).or_default();
        let long_before = held_long.contains(&at);
        match t.event {
            Event::Split { ratio } => for l in lots.iter_mut() { l.quantity *= ratio },
            Event::Buy { quantity, cost } => close_or_open(lots, t, quantity, cost, long_before, &mut book),
            Event::Sell { quantity, proceeds } => close_or_open(lots, t, -quantity, -proceeds, long_before, &mut book),
            Event::Expire => {
                while let Some(l) = lots.pop_front() {
                    // A long option expires at nothing received; a short one,
                    // written, at nothing paid.
                    let (proceeds, cost) = if l.quantity > 0.0 { (0.0, l.cost) } else { (-l.cost, 0.0) };
                    book.realized.push(Realized { account: l.account, security: l.security, acquired: l.acquired, closed: t.date,
                        quantity: l.quantity.abs(), proceeds, cost, long_term: long_term(l.acquired, t.date) });
                }
            }
        }
        if lots.iter().any(|l| l.quantity > 0.0) { held_long.insert(at); }
    }
    book.open = positions.into_values().flatten().filter(|l| l.quantity.abs() > EPSILON).collect();
    book
}

/// A signed trade (`quantity` > 0 bought, < 0 sold; `cash` > 0 paid, < 0
/// received): it closes open lots of the other sign first, oldest first,
/// and opens a lot with what's left. A sale beyond the lots, of a security
/// held long here before, is shares that came in some other way (a
/// transfer): reported, not opened as a short.
fn close_or_open(lots: &mut VecDeque<Lot>, t: &Trade, quantity: f64, cash: f64, held_long: bool, book: &mut Book) {
    let price = cash / quantity;
    let mut left = quantity;
    while left.abs() > EPSILON {
        let Some(front) = lots.front_mut() else { break };
        if front.quantity.signum() == left.signum() { break }
        let n = left.abs().min(front.quantity.abs());
        let share = front.cost * n / front.quantity.abs();
        let (proceeds, cost, long) = if front.quantity > 0.0 {
            // A long lot sold: n at the price, against its cost.
            (n * price, share, long_term(front.acquired, t.date))
        } else {
            // A short lot covered: what it brought in (its cost, negative),
            // against n bought back at the price.
            (-share, n * price, false)
        };
        book.realized.push(Realized { account: t.account.clone(), security: t.security.clone(), acquired: front.acquired,
            closed: t.date, quantity: n, proceeds, cost, long_term: long });
        front.cost -= share;
        front.quantity -= n * front.quantity.signum();
        left -= n * left.signum();
        if front.quantity.abs() <= EPSILON { lots.pop_front(); }
    }
    if left.abs() <= EPSILON { return }
    if left < 0.0 && held_long {
        book.unmatched.push(Unmatched { account: t.account.clone(), security: t.security.clone(), date: t.date, quantity: -left });
        return;
    }
    lots.push_back(Lot { account: t.account.clone(), security: t.security.clone(), acquired: t.date, quantity: left, cost: price * left });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn trade(date: NaiveDate, security: &str, event: Event) -> Trade {
        Trade { account: "a".into(), security: security.into(), date, event }
    }

    #[test]
    fn first_in_first_out_short_and_long_term() {
        let b = book(&[
            trade(day(2024, 1, 10), "X", Event::Buy { quantity: 10.0, cost: 100.0 }),
            trade(day(2025, 6, 1), "X", Event::Buy { quantity: 10.0, cost: 300.0 }),
            // 15 sold: the 2024 lot whole (long-term), half the 2025 one (short).
            trade(day(2025, 8, 1), "X", Event::Sell { quantity: 15.0, proceeds: 375.0 }),
        ]);
        assert_eq!(b.realized.len(), 2);
        assert_eq!((b.realized[0].quantity, b.realized[0].proceeds, b.realized[0].cost, b.realized[0].long_term), (10.0, 250.0, 100.0, true));
        assert_eq!((b.realized[1].quantity, b.realized[1].proceeds, b.realized[1].cost, b.realized[1].long_term), (5.0, 125.0, 150.0, false));
        assert_eq!(b.open, vec![Lot { account: "a".into(), security: "X".into(), acquired: day(2025, 6, 1), quantity: 5.0, cost: 150.0 }]);
    }

    #[test]
    fn a_year_and_a_day_is_long_term() {
        assert!(!long_term(day(2025, 3, 15), day(2026, 3, 15)));
        assert!(long_term(day(2025, 3, 15), day(2026, 3, 16)));
        assert!(long_term(day(2024, 2, 29), day(2025, 3, 1)));
    }

    #[test]
    fn splits_scale_lots_and_keep_their_cost() {
        let b = book(&[
            trade(day(2025, 1, 2), "X", Event::Buy { quantity: 3.0, cost: 300.0 }),
            trade(day(2025, 7, 2), "X", Event::Split { ratio: 4.0 }),
            trade(day(2025, 9, 1), "X", Event::Sell { quantity: 6.0, proceeds: 180.0 }),
        ]);
        assert_eq!((b.realized[0].quantity, b.realized[0].cost, b.realized[0].proceeds), (6.0, 150.0, 180.0));
        assert_eq!((b.open[0].quantity, b.open[0].cost), (6.0, 150.0));
    }

    #[test]
    fn options_written_close_bought_back_or_expired() {
        let b = book(&[
            // A put written for 120, bought back for 20: 100 gained.
            trade(day(2026, 1, 5), "P1", Event::Sell { quantity: 1.0, proceeds: 120.0 }),
            trade(day(2026, 2, 5), "P1", Event::Buy { quantity: 1.0, cost: 20.0 }),
            // A call written for 50, expired: 50 gained. One bought for 30, expired: 30 lost.
            trade(day(2026, 1, 5), "C1", Event::Sell { quantity: 1.0, proceeds: 50.0 }),
            trade(day(2026, 3, 20), "C1", Event::Expire),
            trade(day(2026, 1, 5), "C2", Event::Buy { quantity: 1.0, cost: 30.0 }),
            trade(day(2026, 3, 20), "C2", Event::Expire),
        ]);
        let gain = |s: &str| b.realized.iter().filter(|r| r.security == s).map(Realized::gain).sum::<f64>();
        assert_eq!((gain("P1"), gain("C1"), gain("C2")), (100.0, 50.0, -30.0));
        assert!(b.open.is_empty() && b.unmatched.is_empty());
    }

    #[test]
    fn shares_sold_beyond_the_record_are_reported() {
        let b = book(&[
            trade(day(2025, 1, 2), "X", Event::Buy { quantity: 2.0, cost: 20.0 }),
            trade(day(2025, 3, 2), "X", Event::Sell { quantity: 5.0, proceeds: 75.0 }),
        ]);
        assert_eq!(b.realized.len(), 1);
        assert_eq!(b.unmatched, vec![Unmatched { account: "a".into(), security: "X".into(), date: day(2025, 3, 2), quantity: 3.0 }]);
        assert!(b.open.is_empty());
    }
}

/// A loss disallowed, in part or whole, by a purchase of the same security
/// within 30 days before or after the sale (in any account, an IRA's too:
/// there the loss is lost, not deferred, since an IRA's basis isn't
/// adjusted).
#[derive(Clone, Debug, PartialEq)]
pub struct Wash {
    pub account: String,
    pub security: String,
    pub sold: NaiveDate,
    /// The loss disallowed (positive), for the shares the purchases replace.
    pub disallowed: f64,
    /// The replacing purchase: its account and day.
    pub by_account: String,
    pub bought: NaiveDate,
}

/// The wash sales among `realized` losses: each loss's shares matched,
/// earliest purchase first, with purchases in `trades` of the same security
/// within 30 days of the sale (not the lot sold itself, bought on its own
/// day), each purchase replacing shares once. Simplified from the rule
/// (no substantially identical securities, no options on the stock).
pub fn wash_sales(realized: &[Realized], trades: &[Trade]) -> Vec<Wash> {
    let mut buys: Vec<(&Trade, f64)> = trades.iter().filter_map(|t| match t.event {
        Event::Buy { quantity, .. } => Some((t, quantity)),
        _ => None,
    }).collect();
    buys.sort_by_key(|(t, _)| t.date);
    let mut losses: Vec<&Realized> = realized.iter().filter(|r| r.gain() < 0.0 && r.proceeds >= 0.0 && r.cost > 0.0).collect();
    losses.sort_by_key(|r| r.closed);
    let mut washes = Vec::new();
    for r in losses {
        let mut left = r.quantity;
        for (t, remaining) in buys.iter_mut() {
            if left <= EPSILON { break }
            if t.security != r.security || *remaining <= EPSILON { continue }
            let days = (t.date - r.closed).num_days();
            if !(-30..=30).contains(&days) { continue }
            // The lot sold isn't its own replacement.
            if t.account == r.account && t.date == r.acquired { continue }
            let n = left.min(*remaining);
            *remaining -= n;
            left -= n;
            washes.push(Wash { account: r.account.clone(), security: r.security.clone(), sold: r.closed,
                disallowed: -r.gain() * n / r.quantity, by_account: t.account.clone(), bought: t.date });
        }
    }
    washes
}

#[cfg(test)]
mod wash_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn t(account: &str, date: NaiveDate, event: Event) -> Trade {
        Trade { account: account.into(), security: "X".into(), date, event }
    }

    #[test]
    fn a_loss_rebought_within_thirty_days_is_washed_in_part() {
        let trades = vec![
            t("taxable", day(2026, 1, 5), Event::Buy { quantity: 10.0, cost: 1000.0 }),
            t("taxable", day(2026, 11, 20), Event::Sell { quantity: 10.0, proceeds: 600.0 }),
            // 4 bought back 10 days later in the IRA: 40% of the 400 loss.
            t("ira", day(2026, 11, 30), Event::Buy { quantity: 4.0, cost: 240.0 }),
            // Too late to matter.
            t("taxable", day(2027, 1, 5), Event::Buy { quantity: 10.0, cost: 600.0 }),
        ];
        let b = book(&trades.iter().filter(|t| t.account == "taxable").cloned().collect::<Vec<_>>());
        let w = wash_sales(&b.realized, &trades);
        assert_eq!(w.len(), 1);
        assert_eq!((w[0].by_account.as_str(), w[0].bought, (w[0].disallowed * 100.0).round() / 100.0), ("ira", day(2026, 11, 30), 160.0));
    }

    #[test]
    fn gains_and_the_lot_itself_wash_nothing() {
        let trades = vec![
            t("taxable", day(2026, 11, 1), Event::Buy { quantity: 1.0, cost: 100.0 }),
            t("taxable", day(2026, 11, 10), Event::Sell { quantity: 1.0, proceeds: 80.0 }),
            t("taxable", day(2026, 11, 12), Event::Buy { quantity: 1.0, cost: 90.0 }),
            t("taxable", day(2026, 11, 20), Event::Sell { quantity: 1.0, proceeds: 120.0 }),
        ];
        let b = book(&trades);
        let w = wash_sales(&b.realized, &trades);
        // The first sale's loss (20) washed by the purchase two days later;
        // the second sale is a gain.
        assert_eq!(w.len(), 1);
        assert_eq!((w[0].sold, w[0].disallowed), (day(2026, 11, 10), 20.0));
    }
}
