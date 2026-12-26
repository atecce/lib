//! A company's revenue and income broken down: by product line, by
//! geography, by business segment; and an asset manager's holdings, by
//! industry and by company. Each company's tables of them are its own
//! structs (Apple's net sales by category, NVIDIA's revenue by market
//! platform, Berkshire's equity securities by industry), their lines its
//! own as the years changed them; what they share is this: each gives its
//! lines, each a measure along an axis, and the totals they add to.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::Period;

/// What a breakdown divides a company along.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Axis {
    /// Product lines and services: iPhone, Data Center, automotive sales.
    Product,
    /// Where its customers are: the Americas, China.
    Geography,
    /// The businesses it reports as segments: Tesla's automotive and
    /// energy, NVIDIA's compute & networking and graphics.
    Segment,
    /// The industries an asset manager's holdings are in: Berkshire's
    /// banks, insurance and finance; consumer products.
    Industry,
    /// The companies it holds: Apple, American Express.
    Holding,
    /// What a bank's assets or revenue are: loans, securities, trading
    /// assets; net interest income, fees, trading revenue.
    Kind,
}

impl Axis {
    /// Its name in a chart's series name ("revenue:product=iPhone").
    pub fn as_str(self) -> &'static str {
        match self {
            Axis::Product => "product", Axis::Geography => "geography", Axis::Segment => "segment",
            Axis::Industry => "industry", Axis::Holding => "holding", Axis::Kind => "kind",
        }
    }
}

/// What a breakdown's line measures. Charts run in this order: a bank's
/// assets before its revenue (what it holds, then what it earns on it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Measure {
    /// A bank's assets, at a quarter's end.
    Assets,
    /// A bank's deposits, at a quarter's end (crate::banking).
    Deposits,
    /// An insurer's float, at a quarter's end: what it owes its
    /// policyholders and holds meanwhile.
    Float,
    Revenue,
    CostOfRevenue,
    GrossProfit,
    OperatingIncome,
    /// Gross profit over revenue, in percent: derived (margins), not filed.
    GrossMargin,
    /// Units delivered to customers (Tesla's vehicles).
    Deliveries,
    /// Units produced.
    Production,
    // An asset manager's, its holdings first.
    /// Holdings at their fair value, at a quarter's end.
    FairValue,
    /// Holdings at what they cost.
    Cost,
    /// Earnings after tax of a business a company runs (Berkshire's
    /// railroad, its insurers' underwriting), its investment gains apart.
    OperatingEarnings,
    /// Gains and losses on investments and derivatives, after tax.
    InvestmentGains,
}

/// What a measure's figures count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// The filing's currency.
    Money,
    /// Percent (12.5 is 12.5%).
    Percent,
    /// Things made or sold: vehicles.
    Units,
}

impl Measure {
    /// What its figures count.
    pub fn unit(self) -> Unit {
        match self {
            Measure::GrossMargin => Unit::Percent,
            Measure::Deliveries | Measure::Production => Unit::Units,
            _ => Unit::Money,
        }
    }
    /// Its name in a chart's series name ("income:geography=Japan").
    pub fn as_str(self) -> &'static str {
        match self {
            Measure::Revenue => "revenue",
            Measure::CostOfRevenue => "cost",
            Measure::GrossProfit => "gross profit",
            Measure::OperatingIncome => "income",
            Measure::GrossMargin => "margin",
            Measure::Deliveries => "deliveries",
            Measure::Production => "production",
            Measure::OperatingEarnings => "operating earnings",
            Measure::InvestmentGains => "investment gains",
            Measure::Assets => "assets",
            Measure::Deposits => "deposits",
            Measure::Float => "float",
            Measure::FairValue => "fair value",
            Measure::Cost => "cost basis",
        }
    }
    /// Its name for people, in a chart's title.
    pub fn title(self) -> &'static str {
        match self {
            Measure::Revenue => "revenue",
            Measure::CostOfRevenue => "cost of revenue",
            Measure::GrossProfit => "gross profit",
            Measure::OperatingIncome => "operating income",
            Measure::GrossMargin => "gross margin (%)",
            Measure::Deliveries => "deliveries",
            Measure::Production => "production",
            Measure::OperatingEarnings => "operating earnings (after tax)",
            Measure::InvestmentGains => "investment and derivative gains (after tax)",
            Measure::Assets => "assets",
            Measure::Deposits => "deposits",
            Measure::Float => "float",
            Measure::FairValue => "holdings at fair value",
            Measure::Cost => "holdings at cost",
        }
    }
}

/// One line of a breakdown: a measure of one part along an axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub measure: Measure,
    pub axis: Axis,
    /// The part, as people name it ("Wearables, Home and Accessories").
    pub name: &'static str,
    pub value: f64,
    /// The line this one is a part of, where the table prints both
    /// (NVIDIA's compute and networking, within its data center): not
    /// counted toward the axis's total.
    pub part_of: Option<&'static str>,
}

impl Line {
    pub fn new(measure: Measure, axis: Axis, name: &'static str, value: f64) -> Line {
        Line { measure, axis, name, value, part_of: None }
    }
    /// A line that is a part of another of the table's lines.
    pub fn within(self, whole: &'static str) -> Line {
        Line { part_of: Some(whole), ..self }
    }
}

/// A table of a company's breakdowns from one filing.
pub trait Breakdown {
    fn date(&self) -> NaiveDate;
    /// The period it covers (a 10-Q's quarter, a 10-K's year).
    fn period(&self) -> Period;
    /// Its lines, each it prints (a line a filing doesn't have, absent),
    /// not its totals.
    fn lines(&self) -> Vec<Line>;
    /// The total it prints of a measure along an axis, where it prints one:
    /// what that axis's lines (not their parts) add to.
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64>;
}

/// The key of a breakdown's line across filings.
pub type Key = (Measure, Axis, &'static str);

/// Each line's quarters across `tables` (each filing's own quarter, a
/// 10-K's year), oldest first: a fourth quarter is its year less the
/// three quarters before it, where all three were filed.
pub fn quarterly<B: Breakdown>(tables: &[B]) -> BTreeMap<Key, Vec<(NaiveDate, f64)>> {
    let mut quarters: BTreeMap<Key, BTreeMap<NaiveDate, f64>> = BTreeMap::new();
    let mut years: Vec<(Key, NaiveDate, f64)> = Vec::new();
    for t in tables {
        for l in t.lines() {
            let key = (l.measure, l.axis, l.name);
            match t.period() {
                // A balance at a quarter's end (holdings) is that quarter's.
                Period::ThreeMonths | Period::PointInTime => { quarters.entry(key).or_default().entry(t.date()).or_insert(l.value); }
                Period::TwelveMonths => years.push((key, t.date(), l.value)),
                _ => {}
            }
        }
    }
    for (key, end, year) in years {
        let q = quarters.entry(key).or_default();
        let before: Vec<f64> = q.range(end - chrono::Duration::days(350)..end).map(|(_, v)| *v).collect();
        if before.len() == 3 {
            q.entry(end).or_insert(year - before.iter().sum::<f64>());
        }
    }
    quarters.into_iter().map(|(k, q)| (k, q.into_iter().collect())).collect()
}

/// Where `tables`' lines don't add to their totals (beyond `tolerance`):
/// each such table, measure and axis, for a test to show.
pub fn gaps<B: Breakdown>(tables: &[B], tolerance: f64) -> Vec<String> {
    let mut out = Vec::new();
    for t in tables {
        let lines = t.lines();
        let mut along: Vec<(Measure, Axis)> = lines.iter().map(|l| (l.measure, l.axis)).collect();
        along.sort();
        along.dedup();
        for (m, a) in along {
            let Some(total) = t.total(m, a) else { continue };
            let sum: f64 = lines.iter().filter(|l| l.measure == m && l.axis == a && l.part_of.is_none()).map(|l| l.value).sum();
            if (sum - total).abs() > tolerance {
                out.push(format!("{} {:?} {:?} {:?}: lines {sum} against {total}", t.date(), t.period(), m, a));
            }
        }
        for l in lines.iter().filter(|l| l.part_of.is_some()) {
            let whole = lines.iter().find(|w| Some(w.name) == l.part_of && w.measure == l.measure && w.axis == l.axis);
            let parts: f64 = lines.iter().filter(|p| p.part_of == l.part_of && p.measure == l.measure && p.axis == l.axis).map(|p| p.value).sum();
            if let Some(w) = whole {
                if (parts - w.value).abs() > tolerance {
                    out.push(format!("{} {:?}: {}'s parts {parts} against {}", t.date(), t.period(), w.name, w.value));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// One line of a company's breakdowns across its filings: each quarter's
/// figure, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub measure: Measure,
    pub axis: Axis,
    pub name: &'static str,
    /// The line it is a part of, if any (Line::part_of).
    pub part_of: Option<&'static str>,
    pub quarters: Vec<(NaiveDate, f64)>,
}

impl Series {
    /// Its name in a chart's series ("revenue:product=iPhone").
    pub fn charted_name(&self) -> String {
        format!("{}:{}={}", self.measure.as_str(), self.axis.as_str(), self.name)
    }
}

/// Each line of `tables`, each quarter (quarterly), with the line it's a
/// part of.
pub fn series<B: Breakdown>(tables: &[B]) -> Vec<Series> {
    let mut part_of: BTreeMap<Key, &'static str> = BTreeMap::new();
    for t in tables {
        for l in t.lines() {
            if let Some(whole) = l.part_of { part_of.insert((l.measure, l.axis, l.name), whole); }
        }
    }
    quarterly(tables).into_iter()
        .map(|(key @ (measure, axis, name), quarters)| Series { measure, axis, name, part_of: part_of.get(&key).copied(), quarters })
        .collect()
}

/// The gross margins (percent) of the parts whose revenue and gross profit
/// `all` has, each quarter it has both (and revenue).
pub fn margins(all: &[Series]) -> Vec<Series> {
    all.iter().filter(|r| r.measure == Measure::Revenue).filter_map(|r| {
        let g = all.iter().find(|g| g.measure == Measure::GrossProfit && g.axis == r.axis && g.name == r.name)?;
        let quarters = r.quarters.iter().filter_map(|&(d, rev)| {
            let profit = g.quarters.iter().find(|(e, _)| *e == d)?.1;
            (rev > 0.0).then_some((d, 100.0 * profit / rev))
        }).collect();
        Some(Series { measure: Measure::GrossMargin, axis: r.axis, name: r.name, part_of: r.part_of, quarters })
    }).collect()
}

/// A company's breakdowns as charts name them ("revenue:product=iPhone"),
/// each quarter.
pub fn charted(all: &[Series]) -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    all.iter().map(|s| (s.charted_name(), s.quarters.clone())).collect()
}

/// A chart of breakdowns: one measure along one axis (the parts of one
/// line, where `whole` is), its lines largest first by their latest
/// quarter.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub measure: Measure,
    pub axis: Axis,
    pub whole: Option<&'static str>,
    pub lines: Vec<Series>,
}

impl Panel {
    /// Its title: "revenue by product, each quarter", "Data Center revenue
    /// by part, each quarter".
    pub fn title(&self) -> String {
        match self.whole {
            Some(whole) => format!("{whole} {} by part, each quarter", self.measure.title()),
            // Things counted by product are counted by model: "deliveries
            // by model".
            None if self.measure.unit() == Unit::Units && self.axis == Axis::Product =>
                format!("{} by model, each quarter", self.measure.title()),
            None => format!("{} by {}, each quarter", self.measure.title(), self.axis.as_str()),
        }
    }
}

/// `all` as charts: a panel for each measure along each axis, and one for
/// each line's parts; the lines a company stopped filing two years before
/// its latest quarter left out (a product it no longer reports). A
/// revenue panel's lines run largest first by the latest quarter; another
/// measure's along the same axis in its revenue's order, so a line keeps
/// its place (and its color) from chart to chart: Tesla's automotive
/// first in its margins too, though energy's margin is the higher.
pub fn panels(all: &[Series]) -> Vec<Panel> {
    // Each chart's latest quarter: a line two years older is one no longer
    // filed (Berkshire's holdings' values end in 2024, its earnings don't).
    let latest = |s: &Series| all.iter().filter(|o| o.measure == s.measure && o.axis == s.axis && o.part_of == s.part_of)
        .filter_map(|o| o.quarters.last().map(|q| q.0)).max();
    let mut out: Vec<Panel> = Vec::new();
    for s in all {
        let last = s.quarters.last();
        if let (Some(latest), Some(&(d, _))) = (latest(s), last) { if d < latest - chrono::Duration::days(730) { continue } }
        match out.iter_mut().find(|p| p.measure == s.measure && p.axis == s.axis && p.whole == s.part_of) {
            Some(p) => p.lines.push(s.clone()),
            None => out.push(Panel { measure: s.measure, axis: s.axis, whole: s.part_of, lines: vec![s.clone()] }),
        }
    }
    for p in &mut out {
        p.lines.sort_by(|a, b| b.quarters.last().map(|q| q.1).partial_cmp(&a.quarters.last().map(|q| q.1)).unwrap_or(std::cmp::Ordering::Equal));
    }
    let revenue: Vec<(Axis, Option<&'static str>, Vec<&'static str>)> = out.iter().filter(|p| p.measure == Measure::Revenue)
        .map(|p| (p.axis, p.whole, p.lines.iter().map(|l| l.name).collect())).collect();
    for p in out.iter_mut().filter(|p| p.measure != Measure::Revenue) {
        let Some((_, _, order)) = revenue.iter().find(|(a, w, _)| *a == p.axis && *w == p.whole) else { continue };
        // Stable: a line the revenue panel lacks keeps its place after them.
        p.lines.sort_by_key(|l| order.iter().position(|n| *n == l.name).unwrap_or(usize::MAX));
    }
    out.sort_by_key(|p| (p.measure, p.axis, p.whole.is_some(), p.whole));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct T { date: NaiveDate, p: Period, a: f64, b: f64, total: f64 }
    impl Breakdown for T {
        fn date(&self) -> NaiveDate { self.date }
        fn period(&self) -> Period { self.p }
        fn lines(&self) -> Vec<Line> {
            vec![Line::new(Measure::Revenue, Axis::Product, "A", self.a), Line::new(Measure::Revenue, Axis::Product, "B", self.b)]
        }
        fn total(&self, _: Measure, _: Axis) -> Option<f64> { Some(self.total) }
    }

    #[test]
    fn a_fourth_quarter_is_its_year_less_three() {
        let d = |m, day| NaiveDate::from_ymd_opt(2025, m, day).unwrap();
        let t = |date, p, a| T { date, p, a, b: 1.0, total: a + 1.0 };
        let tables = [t(d(3, 31), Period::ThreeMonths, 1.0), t(d(6, 30), Period::ThreeMonths, 2.0),
                      t(d(9, 30), Period::ThreeMonths, 3.0), t(d(12, 31), Period::TwelveMonths, 10.0)];
        let q = quarterly(&tables);
        assert_eq!(q[&(Measure::Revenue, Axis::Product, "A")].last(), Some(&(d(12, 31), 4.0)));
        assert!(gaps(&tables, 0.5).is_empty());
        assert_eq!(gaps(&[T { date: d(3, 31), p: Period::ThreeMonths, a: 1.0, b: 1.0, total: 3.0 }], 0.5).len(), 1);
    }
}
