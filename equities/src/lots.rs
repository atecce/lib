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

use chrono::{Datelike, Months, NaiveDate};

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

/// What a fractional position can leave behind when it's sold: a position
/// holding no more than this is flat.
const DUST: f64 = 0.01;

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
    // record (shares that came in unrecorded), not a short sale; unless
    // the position has been flat (no more than dust: fractional remnants)
    // for over a month, when a sale opens a short.
    let mut held_long: std::collections::BTreeSet<(String, String)> = Default::default();
    let mut flat_since: BTreeMap<(String, String), NaiveDate> = BTreeMap::new();
    for t in sorted {
        let at = (t.account.clone(), t.security.clone());
        let lots = positions.entry(at.clone()).or_default();
        let flat_a_while = flat_since.get(&at).is_some_and(|d| (t.date - *d).num_days() > 30);
        let long_before = held_long.contains(&at) && !flat_a_while;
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
        if lots.iter().any(|l| l.quantity > 0.0) { held_long.insert(at.clone()); }
        if lots.iter().map(|l| l.quantity).sum::<f64>().abs() <= DUST {
            flat_since.entry(at).or_insert(t.date);
        } else {
            flat_since.remove(&at);
        }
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
    /// The lot sold: the day it was bought.
    pub acquired: NaiveDate,
    /// The loss disallowed (positive), for the shares the purchases replace.
    pub disallowed: f64,
    /// The shares replaced.
    pub quantity: f64,
    /// The replacing purchase: its account and day, and what it bought (the
    /// security sold, or a call on it).
    pub by_account: String,
    pub bought: NaiveDate,
    pub by_security: String,
}

/// The wash sales among `realized` losses: each loss's shares matched,
/// earliest purchase first, with purchases in `trades` within 30 days of
/// the sale (not the lot sold itself, bought on its own day) of the same
/// security or, for a stock, of a call on it (an option to acquire it,
/// §1091(a); its quantity the shares it covers, as the brokers record
/// it), each purchase replacing shares once. Simplified from the rule: no
/// other substantially identical securities, and an option sold at a loss
/// is washed only by the same contract.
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
            let replaces = t.security == r.security
                || (occ(&r.security).is_none() && occ(&t.security).is_some_and(|(root, _, call, _)| call && root == r.security));
            if !replaces || *remaining <= EPSILON { continue }
            let days = (t.date - r.closed).num_days();
            if !(-30..=30).contains(&days) { continue }
            // The lot sold isn't its own replacement.
            if t.account == r.account && t.date == r.acquired { continue }
            let n = left.min(*remaining);
            *remaining -= n;
            left -= n;
            washes.push(Wash { account: r.account.clone(), security: r.security.clone(), sold: r.closed, acquired: r.acquired,
                disallowed: -r.gain() * n / r.quantity, quantity: n, by_account: t.account.clone(), bought: t.date,
                by_security: t.security.clone() });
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

/// Where washed losses went. A wash doesn't lose a loss: §1091(d) adds it to
/// the replacement shares' basis, so it's claimed when they're sold, unless
/// that sale is washed in turn and it moves on again. Replaced in an IRA, it
/// is lost: an IRA's basis isn't adjusted (Rev. Rul. 2008-5).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deferred {
    /// Claimed, by the year the replacement was sold without a wash.
    pub claimed: BTreeMap<i32, f64>,
    /// The same claims one by one: the lot whose sale (or expiry, or
    /// disappearance from the records) claimed each, and on what day.
    pub claims: Vec<Claim>,
    /// Lost to purchases in an IRA.
    pub lost: f64,
    /// Still in the basis of shares held: claimable when they're sold.
    pub held: Vec<Held>,
}

/// A deferred loss claimed: on the day `on`, with the lot of `security`
/// bought on `acquired` in `account`; `long_term` as that lot's sale was
/// (None where no sale is on record: an expiry, or shares gone).
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub account: String,
    pub security: String,
    pub acquired: NaiveDate,
    pub on: NaiveDate,
    pub amount: f64,
    pub long_term: Option<bool>,
}

/// A deferred loss riding in a lot still held.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub account: String,
    pub security: String,
    pub acquired: NaiveDate,
    pub shares: f64,
    pub loss: f64,
}

/// Follows each wash's disallowed loss through its replacement lot (the
/// purchase on `bought` in `by_account`): released in proportion to the
/// lot's shares as `realized` closes them, claimed in the year of a sale
/// that isn't washed, passed to that sale's own replacements when it is,
/// and lost when the replacement is in an account `is_ira` names. What's
/// left is held. The lots are the purchases, by account, security and day.
pub fn follow(washes: &[Wash], realized: &[Realized], trades: &[Trade], is_ira: impl Fn(&str) -> bool) -> Deferred {
    type Key = (String, String, NaiveDate);
    let mut shares: BTreeMap<Key, f64> = BTreeMap::new();
    for t in trades {
        if let Event::Buy { quantity, .. } = t.event {
            *shares.entry((t.account.clone(), t.security.clone(), t.date)).or_default() += quantity;
        }
    }
    // Each sale's washes, by the lot and day it closed.
    let mut washes_of: BTreeMap<(String, String, NaiveDate, NaiveDate), Vec<&Wash>> = BTreeMap::new();
    for w in washes {
        washes_of.entry((w.account.clone(), w.security.clone(), w.acquired, w.sold)).or_default().push(w);
    }
    let mut attached: BTreeMap<Key, f64> = BTreeMap::new();
    let mut out = Deferred::default();
    // A loss attached to a replacement lot, or lost to an IRA.
    let attach = |out: &mut Deferred, attached: &mut BTreeMap<Key, f64>, w: &Wash, amount: f64| {
        if is_ira(&w.by_account) {
            out.lost += amount;
        } else {
            *attached.entry((w.by_account.clone(), w.by_security.clone(), w.bought)).or_default() += amount;
        }
    };
    // The sales in the order they happened; a sale's own washes attach
    // first, then what rode in the lot it closed moves on or is claimed.
    // Each sale's shares, over the records it closed: a sale can close a
    // lot in several records on one day, and its washes count once.
    let mut sold: BTreeMap<(String, String, NaiveDate, NaiveDate), f64> = BTreeMap::new();
    for r in realized {
        *sold.entry((r.account.clone(), r.security.clone(), r.acquired, r.closed)).or_default() += r.quantity;
    }
    let mut done = std::collections::BTreeSet::new();
    let mut sales: Vec<&Realized> = realized.iter().collect();
    sales.sort_by_key(|r| r.closed);
    for r in sales {
        let key: Key = (r.account.clone(), r.security.clone(), r.acquired);
        let sale = (r.account.clone(), r.security.clone(), r.acquired, r.closed);
        let its = washes_of.get(&sale).cloned().unwrap_or_default();
        let all_sold = sold.get(&sale).copied().unwrap_or(r.quantity).max(EPSILON);
        if done.insert(sale) {
            for w in &its {
                attach(&mut out, &mut attached, w, w.disallowed);
            }
        }
        let Some(amount) = attached.get(&key).copied().filter(|a| *a > EPSILON) else { continue };
        let total = shares.get(&key).copied().unwrap_or(r.quantity).max(EPSILON);
        let released = amount * (r.quantity / total).min(1.0);
        attached.insert(key.clone(), amount - released);
        if let Some(s) = shares.get_mut(&key) { *s = (*s - r.quantity).max(0.0) }
        // Washed: what rode in it moves to the replacements, in proportion
        // to the shares each replaced; the rest of the sale is claimed.
        let replaced: f64 = (its.iter().map(|w| w.quantity).sum::<f64>() / all_sold).min(1.0);
        for w in &its {
            attach(&mut out, &mut attached, w, released * (w.quantity / all_sold).min(1.0));
        }
        let claimed = released * (1.0 - replaced);
        if claimed > EPSILON {
            *out.claimed.entry(r.closed.year()).or_default() += claimed;
            out.claims.push(Claim { account: r.account.clone(), security: r.security.clone(), acquired: r.acquired, on: r.closed,
                                    amount: claimed, long_term: Some(r.long_term) });
        }
    }
    // The records' last day: an option that expired before it isn't held,
    // whether or not its expiry was recorded.
    let as_of = trades.iter().map(|t| t.date).max();
    for ((account, security, acquired), loss) in attached {
        let left = shares.get(&(account.clone(), security.clone(), acquired)).copied().unwrap_or(0.0);
        let expired = occ(&security).and_then(|(_, expires, _, _)| as_of.filter(|d| expires < *d).map(|_| expires));
        if let Some(expires) = expired {
            // Expired: the loss riding in it is claimed in the year it expired.
            if loss > EPSILON {
                *out.claimed.entry(expires.year()).or_default() += loss;
                out.claims.push(Claim { account, security, acquired, on: expires, amount: loss, long_term: None });
            }
        } else if loss > 0.005 && left > EPSILON {
            out.held.push(Held { account, security, acquired, shares: left, loss });
        } else if loss > EPSILON {
            // Its shares are gone without a sale on record (transferred,
            // or sold beyond the lots): claimed, as far as these records go.
            *out.claimed.entry(acquired.year()).or_default() += loss;
            out.claims.push(Claim { account, security, acquired, on: acquired, amount: loss, long_term: None });
        }
    }
    out
}

#[cfg(test)]
mod follow_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn t(account: &str, date: NaiveDate, event: Event) -> Trade {
        Trade { account: account.into(), security: "X".into(), date, event }
    }

    #[test]
    fn a_washed_loss_rides_on_held_or_moves_on_and_is_claimed() {
        // Bought at 100, sold at 60 (a 400 loss), rebought within 30 days:
        // the 400 rides in the new lot, still held.
        let mut trades = vec![
            t("taxable", day(2025, 1, 5), Event::Buy { quantity: 10.0, cost: 1000.0 }),
            t("taxable", day(2025, 11, 20), Event::Sell { quantity: 10.0, proceeds: 600.0 }),
            t("taxable", day(2025, 12, 1), Event::Buy { quantity: 10.0, cost: 600.0 }),
        ];
        let b = book(&trades);
        let w = wash_sales(&b.realized, &trades);
        let d = follow(&w, &b.realized, &trades, |a| a == "ira");
        assert_eq!(d.held.len(), 1);
        assert!((d.held[0].loss - 400.0).abs() < 1e-9 && d.held[0].acquired == day(2025, 12, 1));
        // Sold in 2026 with nothing rebought: claimed that year.
        trades.push(t("taxable", day(2026, 6, 1), Event::Sell { quantity: 10.0, proceeds: 650.0 }));
        let b = book(&trades);
        let w = wash_sales(&b.realized, &trades);
        let d = follow(&w, &b.realized, &trades, |a| a == "ira");
        assert!(d.held.is_empty());
        assert!((d.claimed[&2026] - 400.0).abs() < 1e-9, "{:?}", d);
    }

    #[test]
    fn replaced_in_an_ira_it_is_lost() {
        let trades = vec![
            t("taxable", day(2025, 1, 5), Event::Buy { quantity: 10.0, cost: 1000.0 }),
            t("taxable", day(2025, 11, 20), Event::Sell { quantity: 10.0, proceeds: 600.0 }),
            t("ira", day(2025, 12, 1), Event::Buy { quantity: 10.0, cost: 600.0 }),
        ];
        let b = book(&trades);
        let w = wash_sales(&b.realized, &trades);
        let d = follow(&w, &b.realized, &trades, |a| a == "ira");
        assert!((d.lost - 400.0).abs() < 1e-9 && d.held.is_empty());
    }
}

/// A brokerage's transaction as the store keeps it (portfolio_transaction:
/// Plaid's and Robinhood's reports): the trades are read from these.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Row {
    pub account: String,
    /// By ticker: the brokers give one holding several ids over time.
    pub security: String,
    /// The security's type: "equity", "etf", "derivative".
    pub kind: String,
    pub date: NaiveDate,
    /// "buy", "sell", "split", "transfer"…
    pub ty: String,
    pub quantity: f64,
    pub amount: f64,
    pub ira: bool,
}

/// The trades in `rows`: the taxable accounts' (for the lots), and every
/// account's (an IRA's purchases wash too).
pub fn trades(rows: &[Row]) -> (Vec<Trade>, Vec<Trade>) {
    let (mut taxable, mut everywhere) = (Vec::new(), Vec::new());
    let mut splits = std::collections::BTreeSet::new();
    for r in rows {
        let (q, amount) = (r.quantity, r.amount);
        let event = match r.ty.as_str() {
            "buy" if q > 0.0 => Event::Buy { quantity: q, cost: amount },
            "sell" if q < 0.0 => Event::Sell { quantity: -q, proceeds: -amount },
            // Once per account, security and day (the reports repeat some).
            "split" if q > 0.0 && splits.insert((r.account.clone(), r.security.clone(), r.date)) => Event::Split { ratio: q },
            // An option expired, assigned or exercised: it closes at nothing,
            // the stock's side a buy or sale of its own.
            "transfer" if r.kind == "derivative" && q != 0.0 => Event::Expire,
            _ => continue,
        };
        let trade = Trade { account: r.account.clone(), security: r.security.clone(), date: r.date, event };
        if !r.ira { taxable.push(trade.clone()) }
        everywhere.push(trade);
    }
    (taxable, everywhere)
}

/// What to watch about one security today, for wash sales.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Watch {
    pub security: String,
    /// Sold at a loss in the last 30 days: buying it in any account before
    /// this day washes that loss (the first safe day), and the loss.
    pub no_buy_until: Option<NaiveDate>,
    pub recent_loss: f64,
    /// Bought in the last 30 days, in these accounts: a sale at a loss
    /// before this day is washed by that purchase (the first safe day).
    pub no_loss_sale_until: Option<NaiveDate>,
    pub bought_in: Vec<String>,
    /// Washed losses riding in shares still held (`follow`): claimed when
    /// they're sold with no purchase 30 days either side.
    pub deferred: f64,
    /// Losses washed this year.
    pub washed_this_year: f64,
}

/// Every security with something to watch on `today`: a recent loss sale,
/// a recent purchase, a deferred loss or a wash this year.
pub fn watch(today: NaiveDate, realized: &[Realized], everywhere: &[Trade], washes: &[Wash], deferred: &Deferred) -> Vec<Watch> {
    fn at<'a>(by: &'a mut BTreeMap<String, Watch>, s: &str) -> &'a mut Watch {
        by.entry(s.to_string()).or_insert_with(|| Watch { security: s.to_string(), ..Default::default() })
    }
    let mut by: BTreeMap<String, Watch> = BTreeMap::new();
    let recent = |d: NaiveDate| (0..=30).contains(&(today - d).num_days());
    let safe = |d: NaiveDate| d + chrono::Days::new(31);
    for r in realized.iter().filter(|r| r.gain() < 0.0 && recent(r.closed)) {
        let w = at(&mut by, &r.security);
        w.recent_loss -= r.gain();
        w.no_buy_until = w.no_buy_until.max(Some(safe(r.closed)));
    }
    for t in everywhere.iter().filter(|t| matches!(t.event, Event::Buy { .. }) && recent(t.date)) {
        let w = at(&mut by, &t.security);
        w.no_loss_sale_until = w.no_loss_sale_until.max(Some(safe(t.date)));
        if !w.bought_in.contains(&t.account) { w.bought_in.push(t.account.clone()) }
    }
    for h in &deferred.held {
        let w = at(&mut by, &h.security);
        w.deferred += h.loss;
    }
    for x in washes.iter().filter(|x| x.sold.year() == today.year()) {
        let w = at(&mut by, &x.security);
        w.washed_this_year += x.disallowed;
    }
    by.into_values().collect()
}

#[cfg(test)]
mod watch_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    #[test]
    fn a_recent_loss_and_a_recent_purchase_set_the_windows() {
        let row = |date, ty: &str, q: f64, amount: f64| Row { account: "taxable".into(), security: "X".into(), kind: "equity".into(),
            date, ty: ty.into(), quantity: q, amount, ira: false };
        let rows = vec![row(day(2026, 1, 5), "buy", 10.0, 1000.0), row(day(2026, 11, 17), "sell", -10.0, -600.0), row(day(2026, 12, 2), "buy", 1.0, 60.0)];
        let (taxable, everywhere) = trades(&rows);
        let b = book(&taxable);
        let w = wash_sales(&b.realized, &everywhere);
        let d = follow(&w, &b.realized, &everywhere, |_| false);
        let today = day(2026, 12, 7);
        let x = &watch(today, &b.realized, &everywhere, &w, &d)[0];
        // Sold at a loss of 400 on Nov 17: no buying until Dec 18.
        assert_eq!(x.no_buy_until, Some(day(2026, 12, 18)));
        assert!((x.recent_loss - 400.0).abs() < 1e-9);
        // Bought Dec 2 (which washed a tenth of it): no loss sale until Jan 2.
        assert_eq!(x.no_loss_sale_until, Some(day(2027, 1, 2)));
        assert!((x.washed_this_year - 40.0).abs() < 1e-9 && (x.deferred - 40.0).abs() < 1e-9);
    }
}

/// The whole chain from the brokerages' rows to what to watch on `today`:
/// the lots, their washes, where the washed losses went (an IRA's
/// purchases lose them), and each security's watch. What the server's
/// Holdings and the phone (from the rows mirrored in iCloud) both show.
#[uniffi::export]
pub fn wash_watch(today: NaiveDate, rows: Vec<Row>) -> Vec<Watch> {
    let iras: std::collections::BTreeSet<&str> = rows.iter().filter(|r| r.ira).map(|r| r.account.as_str()).collect();
    let (taxable, everywhere) = trades(&rows);
    let book = book(&taxable);
    let washes = wash_sales(&book.realized, &everywhere);
    let deferred = follow(&washes, &book.realized, &everywhere, |a| iras.contains(a));
    watch(today, &book.realized, &everywhere, &washes, &deferred)
}

#[cfg(test)]
mod wash_watch_tests {
    use super::*;

    fn row(account: &str, ira: bool, date: NaiveDate, ty: &str, quantity: f64, amount: f64) -> Row {
        Row { account: account.into(), security: "NVDA".into(), kind: "equity".into(), date, ty: ty.into(), quantity, amount, ira }
    }

    #[test]
    fn a_loss_sale_then_a_purchase_in_the_ira() {
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        // Bought at 200, sold at 150: a $50 loss; bought again in the IRA
        // ten days later: washed, and lost for good.
        let rows = vec![
            row("taxable", false, d(1, 5), "buy", 1.0, 200.0),
            row("taxable", false, d(11, 2), "sell", -1.0, -150.0),
            row("Roth IRA", true, d(11, 12), "buy", 1.0, 160.0),
        ];
        let w = wash_watch(d(11, 20), rows);
        assert_eq!(w.len(), 1);
        let nvda = &w[0];
        assert_eq!(nvda.recent_loss, 50.0);
        assert_eq!(nvda.no_buy_until, Some(d(12, 3)));
        assert_eq!(nvda.no_loss_sale_until, Some(d(12, 13)));
        assert_eq!(nvda.bought_in, vec!["Roth IRA".to_string()]);
        assert_eq!(nvda.washed_this_year, 50.0);
        // Lost in the IRA, so none rides in shares still held.
        assert_eq!(nvda.deferred, 0.0);
    }
}

/// A lot still held, as a device shows it under its company.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct HeldLot {
    pub account: String,
    pub acquired: NaiveDate,
    /// Negative: short.
    pub quantity: f64,
    pub cost: f64,
    /// The first day a sale is long-term.
    pub long_term_from: NaiveDate,
    /// At `price`, where one was given.
    pub gain: Option<f64>,
}

/// One security as the owner holds it on `today`: the taxable accounts'
/// open lots, oldest first, and what they'd realize at `price`, short- and
/// long-term; the shares in IRAs (not taxed); the gains realized this year;
/// and its wash-sale watch, if it has one.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Position {
    pub security: String,
    pub shares: f64,
    pub cost: f64,
    pub lots: Vec<HeldLot>,
    pub unrealized_short: f64,
    pub unrealized_long: f64,
    pub ira_shares: f64,
    pub realized_short_this_year: f64,
    pub realized_long_this_year: f64,
    pub watch: Option<Watch>,
    /// The records don't cover some of its trades (shares transferred in,
    /// a sale beyond the lots): the broker's basis is the one to trust.
    pub incomplete: bool,
    /// Its options' open lots (contracts on it, by their OCC symbols),
    /// soonest to expire first; their gains realized this year; and the
    /// washed losses riding in them.
    pub options: Vec<OptionLot>,
    pub options_realized_this_year: f64,
    pub options_deferred: f64,
}

/// An open option lot on a stock.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct OptionLot {
    /// "ABC261218C00050000"
    pub contract: String,
    pub call: bool,
    pub strike: f64,
    pub expires: NaiveDate,
    pub account: String,
    pub acquired: NaiveDate,
    /// Contracts; negative: written.
    pub quantity: f64,
    pub cost: f64,
}

/// An OCC option symbol's parts: the underlying, the expiry, call or put,
/// the strike ("ABC261218C00050000" → ABC, 2026-12-18, call, 50).
pub fn occ(symbol: &str) -> Option<(String, NaiveDate, bool, f64)> {
    let n = symbol.len();
    if n < 16 || !symbol.is_ascii() { return None }
    let (root, rest) = symbol.split_at(n - 15);
    let (date, rest) = rest.split_at(6);
    let (kind, strike) = rest.split_at(1);
    if root.is_empty() || !root.chars().all(|c| c.is_ascii_uppercase() || c == '.') { return None }
    let expires = NaiveDate::parse_from_str(date, "%y%m%d").ok()?;
    let call = match kind { "C" => true, "P" => false, _ => return None };
    let strike = strike.parse::<u64>().ok()? as f64 / 1000.0;
    Some((root.to_string(), expires, call, strike))
}

/// `security`'s position from the brokerages' rows (see `Position`); an
/// empty one when the owner has never traded it.
#[uniffi::export]
pub fn position(today: NaiveDate, rows: Vec<Row>, security: String, price: Option<f64>) -> Position {
    let iras: std::collections::BTreeSet<&str> = rows.iter().filter(|r| r.ira).map(|r| r.account.as_str()).collect();
    let (taxable, everywhere) = trades(&rows);
    let b = book(&taxable);
    let mut p = Position { security: security.clone(), ..Default::default() };
    for l in b.open.iter().filter(|l| l.security == security && l.quantity.abs() > EPSILON) {
        let long_term_from = l.acquired.checked_add_months(Months::new(12)).map(|d| d + chrono::Days::new(1)).unwrap_or(l.acquired);
        let gain = price.map(|x| l.quantity * x - l.cost);
        if let Some(g) = gain {
            if long_term(l.acquired, today) { p.unrealized_long += g } else { p.unrealized_short += g }
        }
        p.shares += l.quantity;
        p.cost += l.cost;
        p.lots.push(HeldLot { account: l.account.clone(), acquired: l.acquired, quantity: l.quantity, cost: l.cost, long_term_from, gain });
    }
    p.lots.sort_by_key(|l| l.acquired);
    for r in b.realized.iter().filter(|r| r.security == security && r.closed.year() == today.year()) {
        if r.long_term { p.realized_long_this_year += r.gain() } else { p.realized_short_this_year += r.gain() }
    }
    p.incomplete = b.unmatched.iter().any(|u| u.security == security);
    let ira_trades: Vec<Trade> = everywhere.iter().filter(|t| iras.contains(t.account.as_str()) && t.security == security).cloned().collect();
    p.ira_shares = book(&ira_trades).open.iter().map(|l| l.quantity).sum();
    let washes = wash_sales(&b.realized, &everywhere);
    let deferred = follow(&washes, &b.realized, &everywhere, |a| iras.contains(a));
    p.watch = watch(today, &b.realized, &everywhere, &washes, &deferred).into_iter().find(|w| w.security == security);
    let on_it = |s: &str| occ(s).is_some_and(|(root, ..)| root == security);
    for l in b.open.iter().filter(|l| on_it(&l.security) && l.quantity.abs() > EPSILON) {
        let Some((_, expires, call, strike)) = occ(&l.security) else { continue };
        p.options.push(OptionLot { contract: l.security.clone(), call, strike, expires, account: l.account.clone(),
                                   acquired: l.acquired, quantity: l.quantity, cost: l.cost });
    }
    p.options.sort_by(|a, b| (a.expires, &a.contract).cmp(&(b.expires, &b.contract)));
    p.options_realized_this_year = b.realized.iter().filter(|r| on_it(&r.security) && r.closed.year() == today.year()).map(|r| r.gain()).sum();
    p.options_deferred = deferred.held.iter().filter(|h| on_it(&h.security)).map(|h| h.loss).sum();
    p
}

#[cfg(test)]
mod position_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    fn row(account: &str, ira: bool, security: &str, date: NaiveDate, ty: &str, quantity: f64, amount: f64) -> Row {
        Row { account: account.into(), security: security.into(), kind: "equity".into(), date, ty: ty.into(), quantity, amount, ira }
    }

    #[test]
    fn lots_split_short_and_long_at_the_price() {
        let rows = vec![
            row("taxable", false, "X", day(2025, 3, 3), "buy", 10.0, 1000.0),
            row("taxable", false, "X", day(2026, 6, 1), "buy", 5.0, 750.0),
            row("taxable", false, "X", day(2026, 9, 1), "sell", -4.0, -480.0),
            row("ira", true, "X", day(2026, 2, 2), "buy", 3.0, 300.0),
            row("taxable", false, "Y", day(2026, 1, 5), "buy", 1.0, 10.0),
        ];
        let p = position(day(2026, 12, 7), rows, "X".into(), Some(120.0));
        // First in, first out: the sale took 4 of the 2025 lot (cost 400, long-term, +80).
        assert!((p.realized_long_this_year - 80.0).abs() < 1e-9 && p.realized_short_this_year == 0.0);
        assert_eq!(p.lots.len(), 2);
        assert!((p.shares - 11.0).abs() < 1e-9 && (p.cost - 1350.0).abs() < 1e-9);
        // 6 left from 2025, long-term: 720 − 600; 5 from June, short-term: 600 − 750.
        assert!((p.unrealized_long - 120.0).abs() < 1e-9);
        assert!((p.unrealized_short + 150.0).abs() < 1e-9);
        assert_eq!(p.lots[1].long_term_from, day(2027, 6, 2));
        assert!((p.ira_shares - 3.0).abs() < 1e-9);
        assert!(!p.incomplete);
        // Bought Jun 1 and Feb 2: no recent purchase, no watch.
        assert!(p.watch.is_none());
    }

    #[test]
    fn its_options_by_their_symbols() {
        assert_eq!(occ("ABC261218C00050000"), Some(("ABC".into(), day(2026, 12, 18), true, 50.0)));
        assert_eq!(occ("XY270115P00012500"), Some(("XY".into(), day(2027, 1, 15), false, 12.5)));
        assert_eq!(occ("TSLA"), None);
        let opt = |date, ty: &str, q: f64, amount: f64| Row { account: "taxable".into(), security: "X260618C00100000".into(),
            kind: "derivative".into(), date, ty: ty.into(), quantity: q, amount, ira: false };
        let rows = vec![
            row("taxable", false, "X", day(2026, 1, 5), "buy", 1.0, 100.0),
            opt(day(2026, 2, 2), "buy", 2.0, 500.0),
            opt(day(2026, 3, 2), "sell", -1.0, -400.0),
        ];
        let p = position(day(2026, 12, 7), rows, "X".into(), None);
        assert_eq!(p.options.len(), 1);
        assert!(p.options[0].call && p.options[0].strike == 100.0 && (p.options[0].quantity - 1.0).abs() < 1e-9);
        // One of two contracts, cost 250, sold for 400.
        assert!((p.options_realized_this_year - 150.0).abs() < 1e-9);
    }

    #[test]
    fn a_call_bought_washes_a_loss_on_its_stock() {
        let opt = |security: &str, date, ty: &str, q: f64, amount: f64| Row { account: "taxable".into(), security: security.into(),
            kind: "derivative".into(), date, ty: ty.into(), quantity: q, amount, ira: false };
        let rows = vec![
            row("taxable", false, "X", day(2026, 1, 5), "buy", 100.0, 10_000.0),
            row("taxable", false, "X", day(2026, 3, 2), "sell", -100.0, -8_000.0),
            // A call on 100 shares ten days later: the 2,000 loss is washed into it.
            opt("X260918C00090000", day(2026, 3, 12), "buy", 100.0, 500.0),
            // A put isn't an option to acquire: it washes nothing.
            opt("X260918P00070000", day(2026, 3, 13), "buy", 100.0, 300.0),
        ];
        let (taxable, everywhere) = trades(&rows);
        let b = book(&taxable);
        let w = wash_sales(&b.realized, &everywhere);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].by_security, "X260918C00090000");
        assert!((w[0].disallowed - 2_000.0).abs() < 1e-9);
        let p = position(day(2026, 4, 1), rows, "X".into(), None);
        assert!((p.options_deferred - 2_000.0).abs() < 1e-9);
    }

    #[test]
    fn a_loss_in_a_call_past_its_expiry_is_claimed_then() {
        let opt = |date, ty: &str, q: f64, amount: f64| Row { account: "taxable".into(), security: "X260618C00090000".into(),
            kind: "derivative".into(), date, ty: ty.into(), quantity: q, amount, ira: false };
        let rows = vec![
            row("taxable", false, "X", day(2026, 1, 5), "buy", 100.0, 10_000.0),
            row("taxable", false, "X", day(2026, 3, 2), "sell", -100.0, -8_000.0),
            opt(day(2026, 3, 12), "buy", 100.0, 500.0),
            // Its expiry in June never recorded; the records run to December.
            row("taxable", false, "Y", day(2026, 12, 1), "buy", 1.0, 10.0),
        ];
        let (taxable, everywhere) = trades(&rows);
        let b = book(&taxable);
        let w = wash_sales(&b.realized, &everywhere);
        let d = follow(&w, &b.realized, &everywhere, |_| false);
        assert!(d.held.is_empty());
        assert!((d.claimed[&2026] - 2_000.0).abs() < 1e-9);
    }

    #[test]
    fn a_security_never_traded_is_empty() {
        let p = position(day(2026, 12, 7), vec![], "X".into(), Some(1.0));
        assert!(p.lots.is_empty() && p.shares == 0.0 && p.watch.is_none());
    }
}

/// A cash dividend's security and amount from the brokerage's description,
/// where its record names no security: "Cash dividend of $12.50 from BOND -
/// DIVIDEND" → (BOND, 12.5); paid on a short, "Cash dividend of $-2.00
/// from BOND" → (BOND, -2.0): received positive, paid negative.
pub fn dividend_of(description: &str) -> Option<(String, f64)> {
    static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(
        r"(?i)dividend of \$(-?[\d,]+(?:\.\d+)?) from ([A-Z][A-Z0-9.\-]*)"
    ).unwrap());
    let c = RE.captures(description)?;
    Some((c[2].to_string(), c[1].replace(',', "").parse().ok()?))
}

/// One account's holding of a security: its open lots' shares (negative:
/// short) and cost, when the oldest was opened, and the distributions it
/// received on the security (negative: paid, as a short pays them).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AccountHolding {
    pub account: String,
    pub ira: bool,
    pub shares: f64,
    pub cost: f64,
    pub opened: Option<NaiveDate>,
    pub distributions: f64,
}

/// `security` in each account that has traded it, the IRAs' too (rows of
/// type "dividend" carry the distributions: received positive, paid
/// negative), for a position held on both sides: long in one account,
/// short in another.
#[uniffi::export]
pub fn holdings(rows: Vec<Row>, security: String) -> Vec<AccountHolding> {
    let (_, everywhere) = trades(&rows);
    let mine: Vec<Trade> = everywhere.into_iter().filter(|t| t.security == security).collect();
    let b = book(&mine);
    let mut by: BTreeMap<String, AccountHolding> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.security == security) {
        by.entry(r.account.clone()).or_insert_with(|| AccountHolding {
            account: r.account.clone(), ira: r.ira, shares: 0.0, cost: 0.0, opened: None, distributions: 0.0 });
        if r.ty == "dividend" { by.get_mut(&r.account).unwrap().distributions += r.amount }
    }
    for l in &b.open {
        let Some(h) = by.get_mut(&l.account) else { continue };
        h.shares += l.quantity;
        h.cost += l.cost;
        h.opened = Some(h.opened.map_or(l.acquired, |o| o.min(l.acquired)));
    }
    by.into_values().collect()
}

#[cfg(test)]
mod holdings_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    #[test]
    fn a_dividend_named_in_its_description() {
        assert_eq!(dividend_of("Cash dividend of $12.50 from BOND - DIVIDEND"), Some(("BOND".into(), 12.5)));
        assert_eq!(dividend_of("Cash dividend of $-2.00 from BOND - DIVIDEND"), Some(("BOND".into(), -2.0)));
        assert_eq!(dividend_of("Interest payment"), None);
    }

    #[test]
    fn long_in_one_account_short_in_another() {
        let row = |account: &str, ira: bool, date, ty: &str, q: f64, amount: f64| Row { account: account.into(), security: "Z".into(),
            kind: "etf".into(), date, ty: ty.into(), quantity: q, amount, ira };
        let rows = vec![
            row("ira", true, day(2020, 1, 10), "buy", 5.0, 400.0),
            row("taxable", false, day(2021, 6, 1), "sell", -2.0, -150.0),
            row("ira", true, day(2021, 7, 1), "dividend", 0.0, 10.0),
            row("taxable", false, day(2021, 7, 1), "dividend", 0.0, -4.0),
        ];
        let h = holdings(rows, "Z".into());
        let ira = h.iter().find(|x| x.account == "ira").unwrap();
        let taxable = h.iter().find(|x| x.account == "taxable").unwrap();
        assert!((ira.shares - 5.0).abs() < 1e-9 && (ira.cost - 400.0).abs() < 1e-9 && ira.ira);
        assert!((ira.distributions - 10.0).abs() < 1e-9);
        // The short: 2 shares, opened for 150 received.
        assert!((taxable.shares + 2.0).abs() < 1e-9 && (taxable.cost + 150.0).abs() < 1e-9);
        assert!((taxable.distributions + 4.0).abs() < 1e-9);
        assert_eq!(taxable.opened, Some(day(2021, 6, 1)));
    }
}

#[cfg(test)]
mod short_after_flat_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn t(date: NaiveDate, event: Event) -> Trade { Trade { account: "a".into(), security: "Z".into(), date, event } }

    #[test]
    fn a_sale_after_months_flat_opens_a_short() {
        let b = book(&[
            t(day(2020, 1, 2), Event::Buy { quantity: 1.6, cost: 160.0 }),
            // Sold all but a fractional remnant.
            t(day(2020, 3, 2), Event::Sell { quantity: 1.597, proceeds: 150.0 }),
            // A year later, a sale of one: a short, not a gap in the record.
            t(day(2021, 3, 2), Event::Sell { quantity: 1.0, proceeds: 60.0 }),
        ]);
        let open: f64 = b.open.iter().map(|l| l.quantity).sum();
        assert!((open + 0.997).abs() < 1e-6, "{open}");
        assert!(b.unmatched.is_empty());
    }

    #[test]
    fn a_sale_beyond_a_held_position_is_a_gap() {
        let b = book(&[
            t(day(2020, 1, 2), Event::Buy { quantity: 10.0, cost: 1000.0 }),
            t(day(2020, 1, 20), Event::Sell { quantity: 12.0, proceeds: 1300.0 }),
        ]);
        assert!(b.open.is_empty());
        assert_eq!(b.unmatched.len(), 1);
    }
}

/// Which lots a sale closes: the oldest first (a broker's default), or
/// the costliest first (the least gain, the most loss: lots picked
/// specifically, as a broker lets one name them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LotOrder {
    FirstIn,
    HighestCost,
}

/// A lot a prospective sale would close, wholly or in part.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SoldLot {
    pub acquired: NaiveDate,
    pub quantity: f64,
    pub cost: f64,
    pub proceeds: f64,
    pub long_term: bool,
}

/// A prospective sale, worked out: the lots it closes and their gains,
/// what of a loss the last 30 days' purchases would wash (in any account,
/// an IRA's too), and the year's capital gains netted with and without it
/// (Schedule D: capital_gains::net, without carryovers, which the records
/// don't hold). For deciding, not filing: the 1099-B is the record.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Sale {
    pub security: String,
    pub account: String,
    /// The shares sold: those asked, or the account's all if it holds fewer.
    pub quantity: f64,
    pub proceeds: f64,
    pub lots: Vec<SoldLot>,
    /// Gains (negative: losses) by character, before any wash.
    pub short_term: f64,
    pub long_term: f64,
    /// The loss the last 30 days' purchases would wash (disallowed now,
    /// carried into the shares that washed it), and where they were bought.
    pub washed: f64,
    pub washed_by: Vec<String>,
    /// At a loss: buying it in any account before this day washes it too.
    pub no_buy_until: Option<NaiveDate>,
    /// The year's realized gains in the taxable accounts so far, every
    /// security's, by character.
    pub year_short_term: f64,
    pub year_long_term: f64,
    /// Netted (the $3,000 deduction's limit), without the sale and with it.
    pub before: Netting,
    pub after: Netting,
}

/// A year's gains netted (capital_gains::Netted), as a device shows them.
#[derive(Clone, Copy, Debug, Default, PartialEq, uniffi::Record)]
pub struct Netting {
    pub short_term_taxed: f64,
    pub long_term_taxed: f64,
    /// A net loss's deduction from ordinary income, and what's carried on.
    pub deduction: f64,
    pub carried: f64,
}

fn netting(short_term: f64, long_term: f64) -> Netting {
    let n = crate::capital_gains::net(crate::capital_gains::Year { short_term, long_term, short_carryover: 0.0, long_carryover: 0.0, limit: 3000.0 });
    Netting { short_term_taxed: n.short_term_taxed, long_term_taxed: n.long_term_taxed, deduction: n.deduction,
              carried: n.short_carryover + n.long_carryover }
}

/// Selling `quantity` of `security` in `account` on `today` at `price`,
/// its lots taken in `order`: see `Sale`.
#[uniffi::export]
pub fn sale(today: NaiveDate, rows: Vec<Row>, security: String, account: String, quantity: f64, price: f64, order: LotOrder) -> Sale {
    let (taxable, everywhere) = trades(&rows);
    let b = book(&taxable);
    let mut lots: Vec<&Lot> = b.open.iter().filter(|l| l.security == security && l.account == account && l.quantity > EPSILON).collect();
    match order {
        LotOrder::FirstIn => lots.sort_by_key(|l| l.acquired),
        LotOrder::HighestCost => lots.sort_by(|a, b| (b.cost / b.quantity).total_cmp(&(a.cost / a.quantity)).then(a.acquired.cmp(&b.acquired))),
    }
    let mut s = Sale { security: security.clone(), account: account.clone(), ..Default::default() };
    let mut left = quantity.max(0.0);
    for l in lots {
        if left <= EPSILON { break }
        let take = l.quantity.min(left);
        let cost = l.cost * take / l.quantity;
        let lot = SoldLot { acquired: l.acquired, quantity: take, cost, proceeds: take * price, long_term: long_term(l.acquired, today) };
        if lot.long_term { s.long_term += lot.proceeds - cost } else { s.short_term += lot.proceeds - cost }
        s.quantity += take;
        s.proceeds += lot.proceeds;
        s.lots.push(lot);
        left -= take;
    }
    // A loss is washed by shares bought in the 30 days before (any account)
    // that the sale itself doesn't close: the losing lots, one share of
    // loss for each such share, in the order they're sold.
    let recent = |d: NaiveDate| (0..=30).contains(&(today - d).num_days());
    let bought: f64 = everywhere.iter().filter(|t| t.security == security && recent(t.date))
        .filter_map(|t| match t.event { Event::Buy { quantity, .. } => Some(quantity), _ => None }).sum();
    let closed_recent: f64 = s.lots.iter().filter(|l| recent(l.acquired)).map(|l| l.quantity).sum();
    let mut replacement = (bought - closed_recent).max(0.0);
    let (mut washed_short, mut washed_long) = (0.0, 0.0);
    for l in s.lots.iter().filter(|l| l.proceeds < l.cost) {
        if replacement <= EPSILON { break }
        let take = l.quantity.min(replacement);
        let loss = (l.cost - l.proceeds) * take / l.quantity;
        if l.long_term { washed_long += loss } else { washed_short += loss }
        replacement -= take;
    }
    s.washed = washed_short + washed_long;
    if s.washed > EPSILON {
        for t in everywhere.iter().filter(|t| t.security == security && recent(t.date) && matches!(t.event, Event::Buy { .. })) {
            if !s.washed_by.contains(&t.account) { s.washed_by.push(t.account.clone()) }
        }
    }
    // A lot sold at a loss, even in a sale that gains: a purchase within
    // 30 days after washes that lot's loss.
    if s.lots.iter().any(|l| l.proceeds < l.cost) { s.no_buy_until = Some(today + chrono::Days::new(31)) }
    for r in b.realized.iter().filter(|r| r.closed.year() == today.year()) {
        if r.long_term { s.year_long_term += r.gain() } else { s.year_short_term += r.gain() }
    }
    s.before = netting(s.year_short_term, s.year_long_term);
    // A washed loss isn't the year's: it rides in the shares that washed it.
    s.after = netting(s.year_short_term + s.short_term + washed_short, s.year_long_term + s.long_term + washed_long);
    s
}

#[cfg(test)]
mod sale_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    fn row(account: &str, ira: bool, security: &str, date: NaiveDate, ty: &str, quantity: f64, amount: f64) -> Row {
        Row { account: account.into(), security: security.into(), kind: "equity".into(), date, ty: ty.into(), quantity, amount, ira }
    }

    /// Invented: 10 X bought in March 2025 at 100, 5 in June 2026 at 150;
    /// a long-term gain of 200 realized on Y this year.
    fn rows() -> Vec<Row> {
        vec![
            row("taxable", false, "X", day(2025, 3, 3), "buy", 10.0, 1000.0),
            row("taxable", false, "X", day(2026, 6, 1), "buy", 5.0, 750.0),
            row("taxable", false, "Y", day(2025, 1, 2), "buy", 1.0, 100.0),
            row("taxable", false, "Y", day(2026, 2, 2), "sell", -1.0, -300.0),
        ]
    }

    #[test]
    fn oldest_first_or_costliest_first() {
        let today = day(2026, 12, 7);
        // At 120, 6 shares: oldest first, from March 2025: long-term +120.
        let s = sale(today, rows(), "X".into(), "taxable".into(), 6.0, 120.0, LotOrder::FirstIn);
        assert_eq!((s.quantity, s.lots.len()), (6.0, 1));
        assert_eq!(s.no_buy_until, None, "every lot sold at a gain");
        assert!((s.long_term - 120.0).abs() < 1e-9 && s.short_term == 0.0 && s.washed == 0.0);
        assert!((s.year_long_term - 200.0).abs() < 1e-9);
        assert!((s.after.long_term_taxed - 320.0).abs() < 1e-9);
        // Costliest first: June's 5 at 150 (short-term −150), then 1 from
        // March (long-term +20); the year nets to 70 long-term.
        let s = sale(today, rows(), "X".into(), "taxable".into(), 6.0, 120.0, LotOrder::HighestCost);
        assert_eq!(s.lots[0].acquired, day(2026, 6, 1));
        assert!((s.short_term + 150.0).abs() < 1e-9 && (s.long_term - 20.0).abs() < 1e-9);
        assert!((s.after.long_term_taxed - 70.0).abs() < 1e-9 && s.after.short_term_taxed == 0.0);
        assert_eq!(s.no_buy_until, Some(day(2027, 1, 7)), "June's lot is sold at a loss");
        // More than held: the account's all.
        assert_eq!(sale(today, rows(), "X".into(), "taxable".into(), 99.0, 120.0, LotOrder::FirstIn).quantity, 15.0);
    }

    #[test]
    fn a_loss_washed_by_a_recent_purchase_in_the_ira() {
        let mut rows = rows();
        rows.push(row("ira", true, "X", day(2026, 11, 20), "buy", 2.0, 160.0));
        // At 80, June's 5 (short-term −350): the IRA's 2 shares bought in the
        // last 30 days wash 2 of them, 140; the rest, 210, is the year's.
        let s = sale(day(2026, 12, 7), rows, "X".into(), "taxable".into(), 5.0, 80.0, LotOrder::HighestCost);
        assert!((s.short_term + 350.0).abs() < 1e-9);
        assert!((s.washed - 140.0).abs() < 1e-9);
        assert_eq!(s.washed_by, ["ira"]);
        assert_eq!(s.no_buy_until, Some(day(2027, 1, 7)));
        // The year: 200 long-term less 210 short-term: a 10 loss deducted.
        assert!((s.after.deduction - 10.0).abs() < 1e-9 && s.after.long_term_taxed == 0.0);
    }
}

/// A lot a rebalance would sell.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PlannedLot {
    pub account: String,
    pub security: String,
    pub acquired: NaiveDate,
    pub quantity: f64,
    pub cost: f64,
    pub proceeds: f64,
    pub long_term: bool,
    /// A loss the last 30 days' purchases (any account) would wash: sold
    /// for its cash, not for its loss.
    pub washed: bool,
}

/// A rebalance worked out: the lots sold to raise the cash asked for, the
/// cheapest in tax first, and what the year's gains and tax come to. A
/// calculation for the owner's decision, not advice; the 1099-B is the
/// record.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Rebalance {
    pub lots: Vec<PlannedLot>,
    pub proceeds: f64,
    /// Gains (negative: losses) by character, washed losses left out.
    pub short_term: f64,
    pub long_term: f64,
    /// Losses washed, and so carried into the shares that washed them.
    pub washed: f64,
    /// The cash asked for and not found (every lot sold short of it).
    pub shortfall: f64,
    pub before: Netting,
    pub after: Netting,
    /// The tax the plan adds (negative: saves) at the rates given.
    pub tax: f64,
}

/// Raising `cash` from the taxable accounts on `today` at `prices`
/// (security, price), the securities in `keep` untouched: every open lot
/// ranked by the tax each dollar it raises costs at `ordinary_rate`
/// (short-term) and `long_term_rate` (losses first: they save it; a washed
/// loss costs nothing and saves nothing), sold in that order, the last in
/// part, until the cash is raised.
#[uniffi::export]
pub fn rebalance(today: NaiveDate, rows: Vec<Row>, prices: Vec<LotPrice>, cash: f64, keep: Vec<String>,
                 ordinary_rate: f64, long_term_rate: f64) -> Rebalance {
    let price: std::collections::HashMap<&str, f64> = prices.iter().map(|p| (p.security.as_str(), p.price)).collect();
    let (taxable, everywhere) = trades(&rows);
    let b = book(&taxable);
    let recent = |d: NaiveDate| (0..=30).contains(&(today - d).num_days());
    let bought_recently: std::collections::HashSet<&str> = everywhere.iter()
        .filter(|t| matches!(t.event, Event::Buy { .. }) && recent(t.date)).map(|t| t.security.as_str()).collect();
    // Each candidate: (tax per dollar, lot).
    let mut candidates: Vec<(f64, PlannedLot)> = b.open.iter()
        .filter(|l| l.quantity > EPSILON && occ(&l.security).is_none() && !keep.iter().any(|k| k.eq_ignore_ascii_case(&l.security)))
        .filter_map(|l| {
            let p = *price.get(l.security.as_str())?;
            let proceeds = l.quantity * p;
            if proceeds <= 0.0 { return None }
            let lt = long_term(l.acquired, today);
            let gain = proceeds - l.cost;
            let washed = gain < 0.0 && bought_recently.contains(l.security.as_str());
            let rate = if lt { long_term_rate } else { ordinary_rate };
            let per_dollar = if washed { 0.0 } else { gain * rate / proceeds };
            Some((per_dollar, PlannedLot { account: l.account.clone(), security: l.security.clone(), acquired: l.acquired,
                                           quantity: l.quantity, cost: l.cost, proceeds, long_term: lt, washed }))
        }).collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.acquired.cmp(&b.1.acquired)));
    let mut r = Rebalance::default();
    for (_, mut lot) in candidates {
        if r.proceeds >= cash - EPSILON { break }
        let need = cash - r.proceeds;
        if lot.proceeds > need {
            let f = need / lot.proceeds;
            lot.quantity *= f; lot.cost *= f; lot.proceeds = need;
        }
        let gain = lot.proceeds - lot.cost;
        if lot.washed { r.washed -= gain } else if lot.long_term { r.long_term += gain } else { r.short_term += gain }
        r.proceeds += lot.proceeds;
        r.lots.push(lot);
    }
    r.shortfall = (cash - r.proceeds).max(0.0);
    let (mut st, mut lt) = (0.0, 0.0);
    for x in b.realized.iter().filter(|x| x.closed.year() == today.year()) {
        if x.long_term { lt += x.gain() } else { st += x.gain() }
    }
    r.before = netting(st, lt);
    r.after = netting(st + r.short_term, lt + r.long_term);
    r.tax = (r.after.short_term_taxed - r.before.short_term_taxed) * ordinary_rate
        + (r.after.long_term_taxed - r.before.long_term_taxed) * long_term_rate
        - (r.after.deduction - r.before.deduction) * ordinary_rate;
    r
}

/// A security's price, as a rebalance values its lots.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LotPrice {
    pub security: String,
    pub price: f64,
}

#[cfg(test)]
mod rebalance_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    fn row(security: &str, date: NaiveDate, q: f64, amount: f64) -> Row {
        Row { account: "taxable".into(), security: security.into(), kind: "equity".into(), date, ty: "buy".into(), quantity: q, amount, ira: false }
    }

    /// Invented lots: a loss (A, long held), a long-term gain (B), a
    /// short-term gain (C), and D kept. $1,000 raised: the loss first, then
    /// the long-term gain; the short-term gain untouched.
    #[test]
    fn losses_then_the_cheapest_gains() {
        let today = day(2026, 12, 7);
        let rows = vec![row("A", day(2024, 1, 2), 10.0, 1000.0), row("B", day(2024, 1, 2), 10.0, 200.0),
                        row("C", day(2026, 9, 1), 10.0, 200.0), row("D", day(2024, 1, 2), 10.0, 100.0)];
        let prices = ["A", "B", "C", "D"].iter().map(|s| LotPrice { security: s.to_string(), price: 50.0 }).collect();
        let r = rebalance(today, rows, prices, 1000.0, vec!["D".into()], 0.37, 0.20);
        assert_eq!(r.lots.iter().map(|l| l.security.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert!((r.proceeds - 1000.0).abs() < 1e-9 && r.shortfall == 0.0);
        // A: 500 for 1,000 (−500 long-term); B: 500 for 200 (+300 long-term): −200, deducted.
        assert!((r.long_term + 200.0).abs() < 1e-9);
        assert!((r.after.deduction - 200.0).abs() < 1e-9 && r.tax < 0.0, "a saving: {}", r.tax);
        // More than every lot: what's short said.
        let all = rebalance(today, vec![row("A", day(2024, 1, 2), 1.0, 10.0)], vec![LotPrice { security: "A".into(), price: 5.0 }], 100.0, vec![], 0.37, 0.2);
        assert!((all.shortfall - 95.0).abs() < 1e-9);
    }
}

/// Raising cash without raising the year's federal tax: what the owner's
/// low income leaves free (the standard deduction's unused part for
/// short-term gains, the 0% bracket for long-term ones, the carryovers
/// from earlier years) filled with the lots that raise the most cash per
/// dollar of gain (losses first: they widen it), each kept only while the
/// tax stays within `tax_budget` of what it would be without them
/// (tax::federal recomputed, the year's realized gains in), the last in
/// part; to `cash` (0: as much as fits). A budget matters with a
/// carryover: past what the carryover absorbs, a gain costs the year's
/// $3,000 deduction from ordinary income before it reaches the 0% bracket
/// (a few hundred dollars of tax that free the whole bracket). A
/// calculation for the owner's decision, not advice.
#[uniffi::export]
pub fn rebalance_tax_free(today: NaiveDate, rows: Vec<Row>, prices: Vec<LotPrice>, cash: f64, keep: Vec<String>,
                          married: bool, other_income: f64, short_carryover: f64, long_carryover: f64, tax_budget: f64) -> Rebalance {
    use crate::tax::{federal, Income, Status};
    let price: std::collections::HashMap<&str, f64> = prices.iter().map(|p| (p.security.as_str(), p.price)).collect();
    let (taxable, everywhere) = trades(&rows);
    let b = book(&taxable);
    let recent = |d: NaiveDate| (0..=30).contains(&(today - d).num_days());
    let bought_recently: std::collections::HashSet<&str> = everywhere.iter()
        .filter(|t| matches!(t.event, Event::Buy { .. }) && recent(t.date)).map(|t| t.security.as_str()).collect();
    let (mut st0, mut lt0) = (0.0, 0.0);
    for x in b.realized.iter().filter(|x| x.closed.year() == today.year()) {
        if x.long_term { lt0 += x.gain() } else { st0 += x.gain() }
    }
    let status = if married { Status::MarriedJointly } else { Status::Single };
    let tax = |st: f64, lt: f64| federal(today.year(), status, Income {
        wages: other_income, short_term: st, long_term: lt, short_carryover, long_carryover, ..Default::default()
    }).map(|r| r.total_tax).unwrap_or(f64::INFINITY);
    let base = tax(st0, lt0);
    let mut candidates: Vec<(f64, PlannedLot)> = b.open.iter()
        .filter(|l| l.quantity > EPSILON && occ(&l.security).is_none() && !keep.iter().any(|k| k.eq_ignore_ascii_case(&l.security)))
        .filter_map(|l| {
            let p = *price.get(l.security.as_str())?;
            let proceeds = l.quantity * p;
            if proceeds <= 0.0 { return None }
            let gain = proceeds - l.cost;
            let washed = gain < 0.0 && bought_recently.contains(l.security.as_str());
            Some((if washed { 0.0 } else { gain / proceeds },
                  PlannedLot { account: l.account.clone(), security: l.security.clone(), acquired: l.acquired, quantity: l.quantity,
                               cost: l.cost, proceeds, long_term: long_term(l.acquired, today), washed }))
        }).collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.acquired.cmp(&b.1.acquired)));
    let mut r = Rebalance::default();
    let (mut st, mut lt) = (st0, lt0);
    let with = |st: f64, lt: f64, lot: &PlannedLot, f: f64| {
        let g = if lot.washed { 0.0 } else { (lot.proceeds - lot.cost) * f };
        if lot.long_term { (st, lt + g) } else { (st + g, lt) }
    };
    for (_, lot) in candidates {
        if cash > 0.0 && r.proceeds >= cash - EPSILON { break }
        // As much of it as the target and the tax allow.
        let cap = if cash > 0.0 { ((cash - r.proceeds) / lot.proceeds).min(1.0) } else { 1.0 };
        let fits = |f: f64| { let (s, l) = with(st, lt, &lot, f); tax(s, l) <= base + tax_budget.max(0.0) + 1e-6 };
        let f = if fits(cap) { cap } else {
            let (mut lo, mut hi) = (0.0, cap);
            for _ in 0..40 { let mid = (lo + hi) / 2.0; if fits(mid) { lo = mid } else { hi = mid } }
            lo
        };
        if f * lot.proceeds < 1.0 { continue }
        let mut part = lot.clone();
        part.quantity *= f; part.cost *= f; part.proceeds *= f;
        (st, lt) = with(st, lt, &lot, f);
        let gain = part.proceeds - part.cost;
        if part.washed { r.washed -= gain } else if part.long_term { r.long_term += gain } else { r.short_term += gain }
        r.proceeds += part.proceeds;
        r.lots.push(part);
    }
    r.shortfall = if cash > 0.0 { (cash - r.proceeds).max(0.0) } else { 0.0 };
    r.before = netting(st0, lt0);
    r.after = netting(st, lt);
    r.tax = tax(st, lt) - base;
    r
}

#[cfg(test)]
mod tax_free_tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    /// Invented: a single filer with $20,000 of wages in 2026 (taxable
    /// $3,900 after the $16,100 standard deduction), long-term lots with
    /// gains: the 0% bracket (to $49,450 taxable) leaves $45,550 of
    /// long-term gain free; the plan fills it and stops, its tax unchanged.
    #[test]
    fn fills_the_zero_bracket_and_stops() {
        let row = |s: &str, q: f64, amount: f64| Row { account: "taxable".into(), security: s.into(), kind: "equity".into(),
            date: day(2020, 1, 2), ty: "buy".into(), quantity: q, amount, ira: false };
        let rows = vec![row("A", 1000.0, 10_000.0), row("B", 1000.0, 10_000.0), row("C", 1000.0, 10_000.0)];
        let prices = ["A", "B", "C"].iter().map(|s| LotPrice { security: s.to_string(), price: 40.0 }).collect();
        let r = rebalance_tax_free(day(2026, 12, 7), rows, prices, 0.0, vec![], false, 20_000.0, 0.0, 0.0, 0.0);
        // Each lot: $40,000 for $10,000, a $30,000 gain; $45,550 of gain is free.
        assert!((r.long_term - 45_550.0).abs() < 1.0, "{}", r.long_term);
        assert!(r.tax.abs() < 1.0, "{}", r.tax);
        assert!((r.proceeds - 45_550.0 / 0.75).abs() < 2.0, "{}", r.proceeds);
        // A $10,000 carryover: $3,000 of it already offsets wages; gains
        // take the other $7,000 at no tax, then each costs the deduction
        // (10%), so a strict plan stops at $7,000; $300 of tax frees the
        // carryover and the whole 0% bracket: $55,550.
        let lots = || vec![row("A", 1000.0, 10_000.0), row("B", 1000.0, 10_000.0), row("C", 1000.0, 10_000.0)];
        let prices = || ["A", "B", "C"].iter().map(|s| LotPrice { security: s.to_string(), price: 40.0 }).collect::<Vec<_>>();
        let strict = rebalance_tax_free(day(2026, 12, 7), lots(), prices(), 0.0, vec![], false, 20_000.0, 0.0, 10_000.0, 0.0);
        assert!((strict.long_term - 7_000.0).abs() < 1.0, "{}", strict.long_term);
        let budget = rebalance_tax_free(day(2026, 12, 7), lots(), prices(), 0.0, vec![], false, 20_000.0, 0.0, 10_000.0, 300.0);
        assert!((budget.long_term - 55_550.0).abs() < 1.0 && (budget.tax - 300.0).abs() < 1.0, "{} {}", budget.long_term, budget.tax);
    }
}
