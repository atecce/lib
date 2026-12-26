//! The clouds, side by side: each provider's cloud segment as it reports
//! it (AWS; Microsoft's Intelligent Cloud, and Agents and Infra since its
//! reorganization of September 2026, a different and larger segment, kept
//! apart; Google Cloud; Oracle's cloud infrastructure, an offering it
//! breaks out since fiscal 2026) a quarter at a time, and each company's
//! capital expenditure a quarter at a time: where the money for the
//! megawatts goes (equities::energy).
//!
//! Filings give a year's fourth quarter only inside the year (a 10-K's
//! twelve months) and cash flows only as the year to date; here, each
//! quarter on its own: the fourth the year less the three before it, a
//! quarter's capex its year to date less the one before.

use chrono::NaiveDate;

use crate::companies::{amzn, googl, msft, orcl};
use crate::Period;

/// A quarter of a cloud segment (dollars): what it reported, or worked
/// out from its year where the quarter isn't filed on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quarter {
    pub end: NaiveDate,
    pub revenue: Option<f64>,
    pub operating_income: Option<f64>,
}

/// A provider's cloud, as its segment is named.
#[derive(Clone, Debug, PartialEq)]
pub struct Cloud {
    pub ticker: &'static str,
    pub segment: &'static str,
    pub quarters: Vec<Quarter>,
}

/// A company's capital expenditure (purchases of property and equipment),
/// each quarter, in dollars spent (positive).
#[derive(Clone, Debug, PartialEq)]
pub struct Capex {
    pub ticker: &'static str,
    pub quarters: Vec<(NaiveDate, f64)>,
}

fn months(p: Period) -> u32 {
    match p { Period::ThreeMonths => 3, Period::SixMonths => 6, Period::NineMonths => 9, Period::TwelveMonths => 12, Period::PointInTime => 0 }
}

/// Whether `a` is about `n` quarters before `b` (quarter ends vary by a
/// few days: 52-week years, months' lengths).
fn quarters_before(a: NaiveDate, b: NaiveDate, n: i64) -> bool {
    let days = (b - a).num_days();
    (days - 91 * n).abs() <= 8 * n.max(1)
}

/// Quarters from reported periods (each a three months' or a year's):
/// the three months as reported, and each year's fourth quarter as the
/// year less the three quarters before it, where all three are there.
/// Oldest first.
pub fn quarterly(rows: &[(NaiveDate, Period, Option<f64>)]) -> Vec<(NaiveDate, Option<f64>)> {
    let threes: Vec<(NaiveDate, Option<f64>)> = rows.iter().filter(|r| months(r.1) == 3).map(|r| (r.0, r.2)).collect();
    let mut out = threes.clone();
    for &(end, _, year) in rows.iter().filter(|r| months(r.1) == 12) {
        if threes.iter().any(|q| q.0 == end) { continue }
        let before: Vec<Option<f64>> = (1..=3).map(|n| threes.iter().find(|q| quarters_before(q.0, end, n)).and_then(|q| q.1)).collect();
        let q4 = match (year, before.iter().all(|b| b.is_some())) {
            (Some(y), true) => Some(y - before.iter().map(|b| b.unwrap()).sum::<f64>()),
            _ => None,
        };
        out.push((end, q4));
    }
    out.sort_by_key(|q| q.0);
    out
}

/// Quarters from year-to-date periods (three, six, nine, twelve months):
/// each the year to date less the one a quarter before. Oldest first.
pub fn quarters_of_ytd(rows: &[(NaiveDate, Period, f64)]) -> Vec<(NaiveDate, f64)> {
    let mut out: Vec<(NaiveDate, f64)> = rows.iter().filter_map(|&(end, p, v)| {
        let m = months(p);
        if m == 3 { return Some((end, v)) }
        let prior = rows.iter().find(|r| months(r.1) == m - 3 && quarters_before(r.0, end, 1))?;
        Some((end, v - prior.2))
    }).collect();
    out.sort_by_key(|q| q.0);
    out.dedup_by_key(|q| q.0);
    out
}

fn cloud(ticker: &'static str, segment: &'static str, revenue: Vec<(NaiveDate, Period, Option<f64>)>, income: Vec<(NaiveDate, Period, Option<f64>)>) -> Cloud {
    let r = quarterly(&revenue);
    let i = quarterly(&income);
    let quarters = r.iter().map(|&(end, revenue)| Quarter { end, revenue, operating_income: i.iter().find(|q| q.0 == end).and_then(|q| q.1) })
        .filter(|q| q.revenue.is_some() || q.operating_income.is_some()).collect();
    Cloud { ticker, segment, quarters }
}

/// Every provider's cloud segment, a quarter at a time.
pub fn clouds() -> Vec<Cloud> {
    let aws = amzn::filed::segments();
    let ms = msft::filed::segment_revenue();
    let ms_income = msft::filed::segment_operating_income();
    let g = googl::filed::segment_operating_income();
    let g_revenue = googl::filed::segment_revenue();
    let o = orcl::filed::revenues_by_offering();
    // Microsoft's income by segment: its own page, or (since fiscal 2026)
    // beside the revenue.
    let ic_income = |d: NaiveDate| ms_income.iter().find(|s| s.date == d).and_then(|s| s.operating_income_intelligent_cloud)
        .or_else(|| ms.iter().find(|s| s.date == d).and_then(|s| s.operating_income_intelligent_cloud));
    // Google Cloud's revenue: beside its income, or on a page of its own.
    let gc_revenue = |d: NaiveDate| g.iter().find(|s| s.date == d).and_then(|s| s.revenue_google_cloud)
        .or_else(|| g_revenue.iter().find(|s| s.date == d).and_then(|s| s.revenue_google_cloud));
    let mut dates: Vec<(NaiveDate, Period)> = g.iter().map(|s| (s.date, s.p)).chain(g_revenue.iter().map(|s| (s.date, s.p))).collect();
    dates.sort();
    dates.dedup();
    vec![
        cloud("AMZN", "AWS",
              aws.iter().map(|s| (s.date, s.p, s.revenue_amazon_web_services_segment)).collect(),
              aws.iter().map(|s| (s.date, s.p, s.operating_income_amazon_web_services_segment)).collect()),
        cloud("MSFT", "Intelligent Cloud",
              ms.iter().map(|s| (s.date, s.p, s.revenue_intelligent_cloud)).collect(),
              ms.iter().map(|s| (s.date, s.p, ic_income(s.date))).collect()),
        cloud("MSFT", "Agents and Infra",
              ms.iter().map(|s| (s.date, s.p, s.revenue_agents_and_infra)).collect(),
              ms.iter().map(|s| (s.date, s.p, s.operating_income_agents_and_infra)).collect()),
        cloud("GOOGL", "Google Cloud",
              dates.iter().map(|&(d, p)| (d, p, gc_revenue(d))).collect(),
              // Its income as filed, or (its 10-Ks, which give each
              // segment's revenue and costs but not the difference) its
              // revenue less its costs and expenses.
              g.iter().map(|s| (s.date, s.p, s.operating_income_google_cloud
                  .or_else(|| s.revenue_google_cloud.zip(s.costs_and_expenses_google_cloud).map(|(r, c)| r - c)))).collect()),
        cloud("ORCL", "Oracle Cloud Infrastructure",
              o.iter().map(|s| (s.date, s.p, s.revenue_cloud_infrastructure)).collect(),
              Vec::new()),
    ]
}

/// What a line of revenue is, as near as its filer breaks it out. No
/// filer splits infrastructure (VMs, networks, storage: the commodity)
/// from its platform's managed services (the lock-in): both are
/// "infrastructure" here, as filed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// IaaS and PaaS together: AWS, Azure, Oracle Cloud Infrastructure.
    Infrastructure,
    /// SaaS: Microsoft 365 cloud, Oracle's cloud applications.
    Software,
    /// Cloud and something else in one line: Google Cloud (its platform
    /// and Workspace), Microsoft's lines before September 2026 (Azure
    /// with server licenses; Office's cloud with its licenses).
    Mixed,
    /// Licenses and support for software run on the customer's own
    /// machines.
    OnPremises,
}

/// A line of a provider's revenue, a quarter at a time (dollars).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub ticker: &'static str,
    pub line: &'static str,
    pub kind: Kind,
    pub quarters: Vec<(NaiveDate, f64)>,
}

fn line(ticker: &'static str, name: &'static str, kind: Kind, rows: Vec<(NaiveDate, Period, Option<f64>)>) -> Line {
    Line { ticker, line: name, kind, quarters: quarterly(&rows).into_iter().filter_map(|(d, v)| v.map(|v| (d, v))).collect() }
}

/// Every provider's revenue by line, as each breaks it out: the clouds'
/// infrastructure and software apart where the filings say, and the rest
/// where they don't.
pub fn lines() -> Vec<Line> {
    let ms = msft::filed::revenue_by_offering();
    let ms_prior = msft::filed::revenue_by_offering_prior();
    // Microsoft's lines since September 2026, and the year before as those
    // filings recast it.
    let recast = |f: fn(&msft::filed::RevenueByOffering) -> Option<f64>, g: fn(&msft::filed::RevenueByOfferingPrior) -> Option<f64>| {
        let mut rows: Vec<(NaiveDate, Period, Option<f64>)> = ms.iter().filter_map(|s| f(s).map(|v| (s.date, s.p, Some(v)))).collect();
        for s in ms_prior { if let Some(v) = g(s) { if !rows.iter().any(|r| r.0 == s.date) { rows.push((s.date, s.p, Some(v))) } } }
        rows.sort_by_key(|r| r.0);
        rows
    };
    let o = orcl::filed::revenues_by_offering();
    let aws = amzn::filed::segments();
    let gc = clouds().into_iter().find(|c| c.ticker == "GOOGL").map(|c| c.quarters).unwrap_or_default();
    vec![
        line("AMZN", "AWS", Kind::Infrastructure, aws.iter().map(|s| (s.date, s.p, s.revenue_amazon_web_services_segment)).collect()),
        line("MSFT", "Azure", Kind::Infrastructure, recast(|s| s.revenue_azure, |s| s.revenue_azure)),
        line("MSFT", "Microsoft 365 cloud", Kind::Software, recast(|s| s.revenue_microsoft_three_six_five_cloud, |s| s.revenue_microsoft_three_six_five_cloud)),
        line("MSFT", "Server products and cloud services (Azure with server licenses, to June 2026)", Kind::Mixed,
             ms.iter().map(|s| (s.date, s.p, s.revenue_server_products_and_cloud_services)).collect()),
        line("MSFT", "Microsoft 365 Commercial (its cloud with Office licenses, to June 2026)", Kind::Mixed,
             ms.iter().map(|s| (s.date, s.p, s.revenue_microsoft_three_six_five_commercial_products_and_cloud_services)).collect()),
        line("MSFT", "Productivity and server licensing", Kind::OnPremises, recast(|s| s.revenue_productivity_and_server_licensing, |s| s.revenue_productivity_and_server_licensing)),
        Line { ticker: "GOOGL", line: "Google Cloud (its platform and Workspace)", kind: Kind::Mixed,
               quarters: gc.iter().filter_map(|q| q.revenue.map(|r| (q.end, r))).collect() },
        line("ORCL", "Oracle Cloud Infrastructure", Kind::Infrastructure, o.iter().map(|s| (s.date, s.p, s.revenue_cloud_infrastructure)).collect()),
        line("ORCL", "Oracle cloud applications", Kind::Software, o.iter().map(|s| (s.date, s.p, s.revenue_cloud_applications)).collect()),
        line("ORCL", "Oracle software license and support", Kind::OnPremises,
             o.iter().map(|s| (s.date, s.p, s.revenue_software_license.zip(s.revenue_software_support).map(|(a, b)| a + b))).collect()),
    ].into_iter().filter(|l| !l.quarters.is_empty()).collect()
}

/// Each provider's capital expenditure, a quarter at a time.
pub fn capex() -> Vec<Capex> {
    macro_rules! of {
        ($t:literal, $m:ident) => {
            Capex { ticker: $t, quarters: quarters_of_ytd(&$m::filed::cash_flow_statements().iter()
                .filter_map(|c| { let v: Option<f64> = c.purchases_related_to_property_and_equipment_and_intangible_assets.into(); v.map(|v| (c.date, c.p, -v)) })
                .collect::<Vec<_>>()) }
        };
    }
    vec![of!("AMZN", amzn), of!("MSFT", msft), of!("GOOGL", googl), of!("ORCL", orcl)]
}

/// A supplier's sales into data centers as its segments report them, a
/// quarter at a time (dollars): where the clouds' capex goes after the
/// buildings. Each at its own fiscal quarter's end (NVIDIA's late January,
/// Broadcom's early November, Micron's early December and so on).
#[derive(Clone, Debug, PartialEq)]
pub struct Supplier {
    pub ticker: &'static str,
    pub line: &'static str,
    pub quarters: Vec<(NaiveDate, f64)>,
}

/// The clouds' suppliers: NVIDIA's data center platform, AMD's Data
/// Center segment, Broadcom's semiconductor solutions (its AI chips and
/// networking with its other chips: the filings don't split them),
/// Micron's cloud memory (CMBU, since fiscal 2026) and its compute and
/// networking before (CNBU, to fiscal 2025, a different segment).
pub fn suppliers() -> Vec<Supplier> {
    use crate::companies::{amd, avgo, mu, nvda};
    let s = |ticker, line, rows: Vec<(NaiveDate, Period, Option<f64>)>| Supplier {
        ticker, line, quarters: quarterly(&rows).into_iter().filter_map(|(d, v)| v.map(|v| (d, v))).collect(),
    };
    // A segment's revenue, asked by element and member (crate::lines):
    // whatever field a filer's wording put it in ("Datacenter" to 2023).
    use crate::lines::{values, Ask, REVENUE};
    let segment = |rows: Vec<(NaiveDate, Period, f64)>| rows.into_iter().map(|(d, p, v)| (d, p, Some(v))).collect::<Vec<_>>();
    let ask = |member| Ask { elements: REVENUE, member: Some(member) };
    let n = nvda::filed_breakdowns::revenue_by_market_platform();
    let (a, b, m) = (amd::segments(), avgo::filed::segments(), mu::filed::segments());
    vec![
        s("NVDA", "Data Center", n.iter().map(|r| (r.date, r.p, r.data_center)).collect()),
        s("AMD", "Data Center", segment(values(&a, ask("Data Center")))),
        s("AVGO", "Semiconductor solutions", segment(values(b, ask("Semiconductor Solutions")))),
        s("MU", "Cloud Memory (CMBU)", segment(values(m, ask("CMBU")))),
        s("MU", "Compute and Networking (CNBU)", segment(values(m, ask("CNBU")))),
    ]
}

/// The four clouds' capex summed by calendar quarter (each company's
/// quarter in the calendar quarter its end falls in: Oracle's end a month
/// before the others'), where all four have one.
pub fn capex_together() -> Vec<(NaiveDate, f64)> {
    use chrono::Datelike;
    let all = capex();
    let quarter_end = |d: NaiveDate| {
        let m = ((d.month() - 1) / 3 + 1) * 3;
        NaiveDate::from_ymd_opt(d.year(), m, 1).unwrap() + chrono::Months::new(1) - chrono::Duration::days(1)
    };
    let mut by: std::collections::BTreeMap<NaiveDate, (usize, f64)> = Default::default();
    for c in &all {
        for &(d, v) in &c.quarters {
            let e = by.entry(quarter_end(d)).or_default();
            e.0 += 1;
            e.1 += v;
        }
    }
    by.into_iter().filter(|(_, (n, _))| *n == all.len()).map(|(d, (_, v))| (d, v)).collect()
}

/// A provider's electricity in a year of its sustainability report, beside
/// its capex and its cloud's revenue in the same year: what a megawatt
/// costs to add, and what one earns.
///
/// The electricity is the report's (sources::sustainability): Alphabet's
/// data centers', Microsoft's all, Oracle's total energy (Amazon states
/// none). `average_mw` is a draw, the year's MWh over its hours, not a
/// capacity: a site's IT capacity (IREN's megawatts) is its peak, and
/// more. The draw serves everything a company runs (Search, YouTube,
/// Microsoft 365, Oracle's databases), not its cloud segment alone, so
/// the revenue per megawatt is the cloud's revenue over all the draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Power {
    pub ticker: &'static str,
    pub scope: &'static str,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub mwh: f64,
    pub average_mw: f64,
    /// On the period before (the report's year before).
    pub added_mw: Option<f64>,
    /// The four quarters' capex ending in the period, and in the one
    /// before (dollars): a building's spent before it draws.
    pub capex: Option<f64>,
    pub capex_before: Option<f64>,
    /// The cloud segments' revenue in the period (dollars).
    pub cloud_revenue: Option<f64>,
}

impl Power {
    /// Dollars of capex, this period's and the one before's, per megawatt
    /// of draw added.
    pub fn capex_per_added_mw(&self) -> Option<f64> {
        let mw = self.added_mw.filter(|&m| m > 0.0)?;
        Some((self.capex? + self.capex_before?) / mw)
    }

    /// The cloud's revenue per megawatt drawn (dollars a year).
    pub fn cloud_revenue_per_mw(&self) -> Option<f64> {
        Some(self.cloud_revenue? / self.average_mw)
    }
}

/// The sum of the four quarters ending in a period (a quarter's end a
/// few days either side of the period's, for 52-week years), or none
/// unless all four are there.
fn in_period(quarters: &[(NaiveDate, f64)], from: NaiveDate, to: NaiveDate) -> Option<f64> {
    let q: Vec<f64> = quarters.iter()
        .filter(|(d, _)| *d > from + chrono::Duration::days(45) && *d <= to + chrono::Duration::days(10))
        .map(|q| q.1).collect();
    (q.len() == 4).then(|| q.iter().sum())
}

/// Each provider's years of electricity, its capex and its cloud's
/// revenue beside them. Oldest first, by company.
pub fn power() -> Vec<Power> {
    use crate::sources::sustainability;
    let capex = capex();
    let clouds = clouds();
    let mut out = Vec::new();
    for (ticker, scope) in [("GOOGL", "data centers"), ("MSFT", "electricity"), ("ORCL", "total energy")] {
        let spent: &[(NaiveDate, f64)] = capex.iter().find(|c| c.ticker == ticker).map(|c| c.quarters.as_slice()).unwrap_or(&[]);
        // The cloud's quarters, its segments' summed where a company has
        // more than one (Microsoft's two are of different years).
        let mut revenue: Vec<(NaiveDate, f64)> = Vec::new();
        for c in clouds.iter().filter(|c| c.ticker == ticker) {
            for q in &c.quarters {
                if let Some(r) = q.revenue { revenue.push((q.end, r)) }
            }
        }
        revenue.sort_by_key(|q| q.0);
        revenue.dedup_by_key(|q| q.0);
        let years: Vec<_> = sustainability::of(ticker).into_iter().filter(|r| r.scope == scope).collect();
        for (i, r) in years.iter().enumerate() {
            let hours = ((r.to - r.from).num_days() + 1) as f64 * 24.0;
            let average_mw = r.mwh / hours;
            let before = i.checked_sub(1).map(|j| &years[j]);
            let year_before = |d: NaiveDate| d - chrono::Duration::days(365);
            out.push(Power {
                ticker, scope, from: r.from, to: r.to, mwh: r.mwh, average_mw,
                added_mw: before.map(|b| average_mw - b.mwh / (((b.to - b.from).num_days() + 1) as f64 * 24.0)),
                capex: in_period(spent, r.from, r.to),
                capex_before: in_period(spent, year_before(r.from), year_before(r.to)),
                cloud_revenue: in_period(&revenue, r.from, r.to),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The suppliers read: AMD's Data Center in the fourth quarter of 2024
    /// its year less its three ($12,579m less 8,720m); Micron's cloud
    /// memory $20.9bn in its quarter to 3 December 2026; the four clouds'
    /// capex together each calendar quarter.
    #[test]
    fn the_suppliers_read() {
        let s = suppliers();
        let at = |t: &str, line: &str, d: NaiveDate| s.iter().find(|s| s.ticker == t && s.line.starts_with(line))
            .and_then(|s| s.quarters.iter().find(|q| q.0 == d)).map(|q| (q.1 / 1e6).round());
        assert_eq!(at("AMD", "Data Center", day(2024, 12, 28)), Some(3_859.0));
        assert_eq!(at("MU", "Cloud Memory", day(2026, 12, 3)), Some(20_909.0));
        assert!(s.iter().any(|s| s.ticker == "NVDA" && s.quarters.len() > 20));
        assert!(capex_together().iter().any(|q| q.0 == day(2026, 9, 30)));
    }

    /// Alphabet's data centers drew 42.4 TWh in 2025: about 4.8 GW on
    /// average, some 1.35 GW more than 2024's.
    #[test]
    fn the_draw_and_what_it_cost() {
        let p = power();
        let g = p.iter().find(|p| p.ticker == "GOOGL" && p.to == day(2025, 12, 31)).unwrap();
        assert!((g.average_mw - 4_842.0).abs() < 2.0, "{}", g.average_mw);
        assert!((g.added_mw.unwrap() - 1_354.0).abs() < 5.0, "{:?}", g.added_mw);
        assert!(p.iter().any(|p| p.ticker == "MSFT") && p.iter().any(|p| p.ticker == "ORCL"));
        let q = [(day(2025, 3, 31), 1.0), (day(2025, 6, 30), 2.0), (day(2025, 9, 30), 3.0), (day(2025, 12, 31), 4.0)];
        assert_eq!(in_period(&q, day(2025, 1, 1), day(2025, 12, 31)), Some(10.0));
        assert_eq!(in_period(&q[1..], day(2025, 1, 1), day(2025, 12, 31)), None);
    }

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    /// A year's fourth quarter is the year less its three; a quarter's
    /// capex its year to date less the last.
    #[test]
    fn quarters_from_years_and_years_to_date() {
        let rows = [(day(2026, 3, 31), Period::ThreeMonths, Some(10.0)), (day(2026, 6, 30), Period::ThreeMonths, Some(11.0)),
                    (day(2026, 9, 30), Period::ThreeMonths, Some(12.0)), (day(2026, 12, 31), Period::TwelveMonths, Some(46.0))];
        assert_eq!(quarterly(&rows).last(), Some(&(day(2026, 12, 31), Some(13.0))));
        let ytd = [(day(2026, 3, 31), Period::ThreeMonths, 5.0), (day(2026, 6, 30), Period::SixMonths, 12.0), (day(2026, 9, 30), Period::NineMonths, 20.0)];
        assert_eq!(quarters_of_ytd(&ytd), vec![(day(2026, 3, 31), 5.0), (day(2026, 6, 30), 7.0), (day(2026, 9, 30), 8.0)]);
    }

    /// From the filings: AWS's fourth quarter of 2025 is its year less
    /// its three ($128.72bn less 93.15); every provider has capex in 2026.
    #[test]
    fn the_providers_read() {
        let c = clouds();
        let aws = c.iter().find(|c| c.segment == "AWS").unwrap();
        let q4 = aws.quarters.iter().find(|q| q.end == day(2025, 12, 31)).unwrap();
        assert!((q4.revenue.unwrap() / 1e9 - 35.57).abs() < 0.05, "{:?}", q4);
        for x in capex() {
            assert!(x.quarters.iter().any(|q| q.0.format("%Y").to_string() == "2026" && q.1 > 0.0), "{}", x.ticker);
        }
    }

    /// Azure in dollars since September 2026, its year before as recast
    /// ($22.4bn to $33.2bn); Oracle's infrastructure and applications
    /// apart.
    #[test]
    fn infrastructure_and_software_apart() {
        let l = lines();
        let azure = l.iter().find(|l| l.line == "Azure").unwrap();
        let at = |d: NaiveDate| azure.quarters.iter().find(|q| q.0 == d).map(|q| (q.1 / 1e8).round() / 10.0);
        assert_eq!((at(day(2025, 9, 30)), at(day(2026, 9, 30))), (Some(22.4), Some(33.2)));
        assert_eq!(azure.kind, Kind::Infrastructure);
        assert!(l.iter().any(|l| l.line == "Oracle cloud applications" && l.kind == Kind::Software && !l.quarters.is_empty()));
    }
}
