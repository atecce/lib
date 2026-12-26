//! A brokerage's holdings measured: each position's cost, what the same
//! dollars would be worth in the portfolio's baseline (its r) and in the
//! market on the same days, the dividends that belong with it, from the
//! records Plaid gives (accounts, securities, holdings, investment
//! transactions). Pure: the server's Holdings call and the phone (its own
//! Plaid reads, equities_apple) compute the same from the same records.

use std::collections::HashMap;

use chrono::NaiveDate;

/// A brokerage account.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub id: String,
    pub name: String,
    /// "brokerage", "ira", "roth"…
    pub subtype: String,
    pub balance: Option<f64>,
}

/// A security, as Plaid names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Security {
    pub id: String,
    pub ticker: Option<String>,
    pub name: String,
    /// "equity", "etf", "derivative", "cash"…
    pub kind: String,
}

/// A security held in an account, as the institution last priced it.
#[derive(Clone, Debug, PartialEq)]
pub struct Holding {
    pub account_id: String,
    pub security_id: String,
    pub quantity: f64,
    pub price: Option<f64>,
    pub value: Option<f64>,
    pub cost_basis: Option<f64>,
    pub price_as_of: Option<NaiveDate>,
}

/// An investment transaction, as Plaid writes it: money in as a negative
/// amount; Robinhood's description in `name` ("buy 2 ABC", "sell_short…",
/// "Cash dividend of $0.05 from CL - DIVIDEND").
#[derive(Clone, Debug, PartialEq)]
pub struct Transaction {
    pub id: String,
    pub account_id: String,
    pub security_id: Option<String>,
    pub date: NaiveDate,
    pub ty: String,
    pub subtype: String,
    pub quantity: Option<f64>,
    pub amount: Option<f64>,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Long, Short, Option, Cash }

/// Where a position's cost is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostSource {
    /// The institution's cost basis.
    Institution,
    /// A short's: what its newest short sales brought in (short_proceeds).
    ShortSales,
}

/// A position, measured.
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub ticker: String,
    pub name: String,
    pub kind: Kind,
    pub quantity: f64,
    pub price: f64,
    pub value: f64,
    /// What it cost (a short's negative: what it brought in).
    pub cost: Option<(f64, CostSource)>,
    pub price_as_of: Option<NaiveDate>,
    /// The buys behind the shares held, and those dollars in the baseline
    /// and the market on the same days (a long's, when the buys on record
    /// account for every share).
    pub measured: Option<Measured>,
    pub market_value: Option<f64>,
    /// The dividends since the oldest of those buys, cash in positive, and
    /// each payment (day, amount).
    pub dividends: Option<f64>,
    pub dividend_payments: Vec<(NaiveDate, f64)>,
}

/// An account and its positions, the largest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub account: Account,
    pub positions: Vec<Position>,
}

/// Every account's positions measured: against `baseline` and `market`,
/// total return levels by day (adjusted closes), oldest first; `splits` by
/// ticker (day, new shares per old), which Plaid doesn't give, with those
/// recorded as transactions (type "split", its quantity the ratio: the
/// brokerage's own reports). The accounts largest first, each one's
/// positions by size.
pub fn positions(accounts: &[Account], securities: &[Security], holdings: &[Holding], transactions: &[Transaction],
                 splits: &HashMap<String, Vec<(NaiveDate, f64)>>, baseline_index: &[(NaiveDate, f64)],
                 market_index: &[(NaiveDate, f64)]) -> Vec<Held> {
    let security: HashMap<&str, &Security> = securities.iter().map(|s| (s.id.as_str(), s)).collect();
    let mut splits = splits.clone();
    for t in transactions.iter().filter(|t| t.ty == "split" && t.quantity.is_some_and(|q| q > 0.0)) {
        let Some(ticker) = t.security_id.as_deref().and_then(|i| security.get(i)).and_then(|s| s.ticker.clone()) else { continue };
        let these = splits.entry(ticker).or_default();
        if !these.iter().any(|(d, _)| *d == t.date) { these.push((t.date, t.quantity.unwrap())) }
    }
    let mut newest_first: Vec<&Transaction> = transactions.iter().collect();
    newest_first.sort_by(|a, b| b.date.cmp(&a.date).then(a.id.cmp(&b.id)));
    type Key = (String, String);
    let mut sales: HashMap<Key, Vec<(f64, f64)>> = HashMap::new();
    let mut buys: HashMap<Key, Vec<(NaiveDate, f64, f64)>> = HashMap::new();
    let mut paid: HashMap<Key, Vec<(NaiveDate, f64)>> = HashMap::new();
    // A dividend has no security in Plaid: its description names the ticker.
    let by_ticker: HashMap<&str, &str> = securities.iter().filter(|s| s.kind != "derivative")
        .filter_map(|s| Some((s.ticker.as_deref()?, s.id.as_str()))).collect();
    for t in newest_first {
        let (q, a) = (t.quantity.unwrap_or(0.0), t.amount);
        if let Some(sid) = &t.security_id {
            let key = (t.account_id.clone(), sid.clone());
            if t.name.starts_with("sell_short") && q < 0.0 {
                sales.entry(key).or_default().push((-q, -a.unwrap_or(0.0)));
            } else if t.name.starts_with("buy ") && q > 0.0 && a.is_some_and(|a| a > 0.0) {
                let ticker = security.get(sid.as_str()).and_then(|s| s.ticker.as_deref()).unwrap_or("");
                let factor = splits.get(ticker).map(|s| split_factor(t.date, s.as_slice())).unwrap_or(1.0);
                buys.entry(key).or_default().push((t.date, q * factor, a.unwrap()));
            }
        } else if t.ty == "cash" && t.subtype == "dividend" {
            let ticker = t.name.split(" from ").nth(1).and_then(|r| r.split(" - DIVIDEND").next());
            if let (Some(sid), Some(a)) = (ticker.and_then(|k| by_ticker.get(k.trim())), a) {
                paid.entry((t.account_id.clone(), sid.to_string())).or_default().push((t.date, a));
            }
        }
    }
    let mut held: Vec<Held> = accounts.iter().map(|a| Held { account: a.clone(), positions: Vec::new() }).collect();
    held.sort_by(|a, b| b.account.balance.unwrap_or(f64::MIN).total_cmp(&a.account.balance.unwrap_or(f64::MIN)).then(a.account.id.cmp(&b.account.id)));
    for h in holdings {
        let Some(account) = held.iter_mut().find(|a| a.account.id == h.account_id) else { continue };
        let s = security.get(h.security_id.as_str());
        let kind_name = s.map(|s| s.kind.as_str()).unwrap_or("");
        let kind = match kind_name {
            "derivative" => Kind::Option,
            "cash" => Kind::Cash,
            _ if h.quantity < 0.0 => Kind::Short,
            _ => Kind::Long,
        };
        let key = (h.account_id.clone(), h.security_id.clone());
        let cost = match kind {
            Kind::Long => h.cost_basis.map(|c| (c, CostSource::Institution)),
            Kind::Short => sales.get(&key).and_then(|s| short_proceeds(-h.quantity, s)).map(|p| (-p, CostSource::ShortSales)),
            _ => None,
        };
        let measured = (kind == Kind::Long).then(|| buys.get(&key).and_then(|b| baseline(h.quantity, b, baseline_index))).flatten();
        let market_value = measured.as_ref().and_then(|_| buys.get(&key).and_then(|b| baseline(h.quantity, b, market_index))).map(|m| m.value);
        let payments: Vec<(NaiveDate, f64)> = match &measured {
            Some(m) => paid.get(&key).into_iter().flatten().filter(|(d, _)| *d >= m.since).map(|&(d, a)| (d, -a)).collect(),
            None => Vec::new(),
        };
        let dividends = measured.as_ref().map(|m| paid.get(&key).map(|p| dividends_since(m.since, p)).unwrap_or(0.0));
        let price = h.price.unwrap_or(0.0);
        account.positions.push(Position {
            ticker: s.and_then(|s| s.ticker.clone()).unwrap_or_default(),
            name: s.map(|s| s.name.clone()).unwrap_or_default(),
            kind, quantity: h.quantity, price,
            value: h.value.unwrap_or(h.quantity * price),
            cost, price_as_of: h.price_as_of, measured, market_value, dividends, dividend_payments: payments,
        });
    }
    for a in &mut held {
        a.positions.sort_by(|x, y| y.value.abs().total_cmp(&x.value.abs()));
    }
    held
}

/// What a short of `short` shares brought in: its newest short sales, as
/// (shares, proceeds), newest first. The older ones were covered first
/// (FIFO), so the newest are what's still open. None if the sales on record
/// (Plaid's two years) don't add up to the position.
pub fn short_proceeds(short: f64, sales_newest_first: &[(f64, f64)]) -> Option<f64> {
    let (mut left, mut proceeds) = (short, 0.0);
    for &(shares, amount) in sales_newest_first {
        if left <= 1e-9 { break }
        if shares <= 0.0 { continue }
        let take = shares.min(left);
        proceeds += amount * take / shares;
        left -= take;
    }
    (left <= 1e-6).then_some(proceeds)
}

/// What the dollars behind `held` shares would be worth had they gone into
/// the baseline instead, on the same days: (cost, value now). The buys are
/// (day, shares, dollars), newest first; the older ones were sold first
/// (FIFO), so the newest are what's held. `index` is the baseline's total
/// return level (adjusted closes) by day, oldest first; a buy is matched to
/// the last level on or before its day. None if the buys on record don't
/// account for every share held, or one predates the index.
pub fn baseline(held: f64, buys_newest_first: &[(NaiveDate, f64, f64)], index: &[(NaiveDate, f64)]) -> Option<Measured> {
    let now = index.last()?.1;
    let level = |day: NaiveDate| -> Option<f64> {
        let i = index.partition_point(|(d, _)| *d <= day);
        (i > 0).then(|| index[i - 1].1)
    };
    let (mut left, mut cost, mut value, mut since, mut lots) = (held, 0.0, 0.0, None, Vec::new());
    for &(day, shares, dollars) in buys_newest_first {
        if left <= 1e-9 { break }
        if shares <= 0.0 { continue }
        let take = shares.min(left);
        let part = dollars * take / shares;
        cost += part;
        value += part * now / level(day)?;
        since = Some(day);
        lots.push((day, part));
        left -= take;
    }
    (left <= 1e-6).then_some(Measured { cost, value, since: since?, lots })
}

/// A position measured against the baseline: what its held shares' buys
/// cost, what those dollars would be worth in the baseline, the day of the
/// oldest of those buys, and the buys themselves (day, dollars): the dated
/// flows an annual rate is solved from (xirr).
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    pub cost: f64,
    pub value: f64,
    pub since: NaiveDate,
    pub lots: Vec<(NaiveDate, f64)>,
}

/// The ratio that turns shares bought on `day` into today's shares: the
/// product of the splits (day, new shares per old) after that day. A buy on
/// a split's day is already in the new shares.
pub fn split_factor(day: NaiveDate, splits: &[(NaiveDate, f64)]) -> f64 {
    splits.iter().filter(|(d, _)| *d > day).map(|(_, r)| r).product()
}

/// Dividends a position received from `since` on: cash in, positive (Plaid
/// writes money in as a negative amount; a short pays dividends out, which
/// count against it). `paid` is (day, amount as Plaid wrote it).
pub fn dividends_since(since: NaiveDate, paid: &[(NaiveDate, f64)]) -> f64 {
    paid.iter().filter(|(d, _)| *d >= since).map(|(_, amount)| -amount).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

    #[test]
    fn shorts_cost_what_their_newest_sales_brought_in() {
        // Shorted 1 share at 60, covered, shorted 1 at 50; short 1 now.
        let sales = [(1.0, 50.0), (1.0, 60.0)];
        assert_eq!(short_proceeds(1.0, &sales), Some(50.0));
        assert_eq!(short_proceeds(2.0, &sales), Some(110.0));
        assert_eq!(short_proceeds(1.5, &sales), Some(80.0));
        // More short than the sales on record: not known.
        assert_eq!(short_proceeds(3.0, &sales), None);
        assert_eq!(short_proceeds(1.0, &[]), None);
    }

    #[test]
    fn the_same_dollars_in_the_baseline() {
        // The baseline rose 2% from January to June, then 1% to now.
        let index = [(d(2026, 1, 2), 100.0), (d(2026, 6, 1), 102.0), (d(2026, 11, 25), 103.02)];
        // Held 3 shares: bought 2 in June ($200), 2 in January ($100), 1 sold since.
        let buys = [(d(2026, 6, 1), 2.0, 200.0), (d(2026, 1, 5), 2.0, 100.0)];
        let m = baseline(3.0, &buys, &index).unwrap();
        // June's $200 grew 1%; half of January's ($50), bought on a weekend
        // after the 2nd's level, grew 3.02%. The oldest held buy: January's.
        assert!((m.cost - 250.0).abs() < 1e-9);
        assert!((m.value - (200.0 * 1.01 + 50.0 * 1.0302)).abs() < 1e-9);
        assert_eq!(m.since, d(2026, 1, 5));
        // More held than bought on record: not known.
        assert_eq!(baseline(5.0, &buys, &index), None);
        // A buy before the index starts: not known.
        assert_eq!(baseline(1.0, &[(d(2025, 12, 1), 1.0, 10.0)], &index), None);
    }

    #[test]
    fn splits_after_a_buy_scale_its_shares() {
        let splits = [(d(2020, 8, 31), 5.0), (d(2022, 8, 25), 3.0)];
        assert_eq!(split_factor(d(2020, 1, 2), &splits), 15.0);
        assert_eq!(split_factor(d(2021, 1, 4), &splits), 3.0);
        // On the day: already new shares.
        assert_eq!(split_factor(d(2022, 8, 25), &splits), 1.0);
    }

    #[test]
    fn dividends_since_the_oldest_held_buy() {
        // Plaid writes cash in as negative: $1.57 and $1.60 received, the
        // first before the shares held were bought; $0.35 paid out (a short).
        let paid = [(d(2025, 12, 1), -1.57), (d(2026, 3, 1), -1.60), (d(2026, 6, 1), 0.35)];
        assert!((dividends_since(d(2026, 1, 5), &paid) - (1.60 - 0.35)).abs() < 1e-9);
        assert_eq!(dividends_since(d(2027, 1, 1), &paid), 0.0);
    }

    /// Invented records: one account holding 3 ABC (bought 2 in June, 2 in
    /// January, 1 sold), short 1 XYZ, and cash; a dividend from ABC; ABC
    /// split 2-for-1 in March (so January's 1 share bought is 2 today).
    #[test]
    fn positions_from_plaids_records() {
        let account = Account { id: "a".into(), name: "Individual".into(), subtype: "brokerage".into(), balance: Some(500.0) };
        let sec = |id: &str, t: Option<&str>, kind: &str| Security { id: id.into(), ticker: t.map(String::from), name: id.into(), kind: kind.into() };
        let securities = [sec("abc", Some("ABC"), "equity"), sec("xyz", Some("XYZ"), "equity"), sec("usd", None, "cash")];
        let hold = |s: &str, q: f64, p: f64, c: Option<f64>| Holding { account_id: "a".into(), security_id: s.into(), quantity: q, price: Some(p),
                                                                       value: None, cost_basis: c, price_as_of: Some(d(2026, 11, 25)) };
        let holdings = [hold("abc", 3.0, 110.0, Some(240.0)), hold("xyz", -1.0, 40.0, None), hold("usd", 100.0, 1.0, None)];
        let t = |id: &str, s: Option<&str>, date: NaiveDate, ty: &str, sub: &str, q: f64, a: f64, name: &str| Transaction {
            id: id.into(), account_id: "a".into(), security_id: s.map(String::from), date, ty: ty.into(), subtype: sub.into(),
            quantity: Some(q), amount: Some(a), name: name.into() };
        let transactions = [
            t("1", Some("abc"), d(2026, 1, 5), "buy", "buy", 1.0, 100.0, "buy 1 ABC"),
            t("2", Some("abc"), d(2026, 6, 1), "buy", "buy", 2.0, 200.0, "buy 2 ABC"),
            t("3", Some("xyz"), d(2026, 7, 1), "sell", "sell short", -1.0, -50.0, "sell_short 1 XYZ"),
            t("4", None, d(2026, 8, 1), "cash", "dividend", 0.0, -1.5, "Cash dividend of $0.75 from ABC - DIVIDEND"),
        ];
        // The split as the brokerage recorded it, a transaction.
        let transactions = [&transactions[..], &[t("5", Some("abc"), d(2026, 3, 2), "split", "split", 2.0, 0.0, "split ABC")]].concat();
        let splits = HashMap::new();
        let index = [(d(2026, 1, 2), 100.0), (d(2026, 6, 1), 102.0), (d(2026, 11, 25), 103.02)];
        let market = [(d(2026, 1, 2), 100.0), (d(2026, 11, 25), 110.0)];
        let held = positions(&[account], &securities, &holdings, &transactions, &splits, &index, &market);
        let p = &held[0].positions;
        assert_eq!(p.iter().map(|p| (p.ticker.as_str(), p.kind)).collect::<Vec<_>>(),
                   [("ABC", Kind::Long), ("", Kind::Cash), ("XYZ", Kind::Short)]);
        let abc = &p[0];
        assert_eq!((abc.value, abc.cost), (330.0, Some((240.0, CostSource::Institution))));
        // The 3 shares: June's 2 ($200) and half of January's (2 after the split, $50).
        let m = abc.measured.as_ref().unwrap();
        assert!((m.cost - 250.0).abs() < 1e-9 && m.since == d(2026, 1, 5));
        assert!((abc.market_value.unwrap() - (200.0 * 1.10 + 50.0 * 1.10)).abs() < 1e-9);
        assert_eq!((abc.dividends, abc.dividend_payments.clone()), (Some(1.5), vec![(d(2026, 8, 1), 1.5)]));
        assert_eq!(p[2].cost, Some((-50.0, CostSource::ShortSales)));
    }
}
