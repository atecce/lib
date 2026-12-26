//! Rents by lease term: what a landlord asks for the same unit, moving in
//! the same day, for leases of different lengths. The premium of a short
//! lease over a year's is a term premium, like a bond's: the landlord's
//! price for the risk of the unit standing empty when the lease ends, and
//! for turning it over sooner. It depends on when the lease would end as
//! much as on how long it is: a lease ending in early summer, when the
//! most renters are looking, can cost no more than a year's.
//!
//! The quotes come from the landlords' own pages: Equity Residential's
//! (equityapartments.com) carry each available unit's price at every term
//! it offers, unfurnished and furnished, as JSON (`ea5.unitAvailability`).
//! AvalonBay's unit pages (avaloncommunities.com/.../apartment/<unit>/)
//! carry the unit's price at every term from 2 to 24 months, unfurnished
//! and furnished, for each move-in day of the next weeks.

use chrono::{Datelike, Months, NaiveDate};
use serde_json::Value;

/// The first JSON object in `text` starting at `key` (`{"unitId":`): the
/// whole object, its braces balanced (outside strings).
fn object_at(text: &str, key: &str) -> Option<Value> {
    let start = text.find(key)?;
    let (mut depth, mut in_string, mut escaped) = (0i32, false, false);
    for (i, c) in text[start..].char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '{' if !in_string => depth += 1,
            '}' if !in_string => {
                depth -= 1;
                if depth == 0 { return serde_json::from_str(&text[start..=start + i]).ok() }
            }
            _ => {}
        }
    }
    None
}

/// An AvalonBay unit page's property: the community, where it is.
pub fn avb_property(html: &str) -> Option<Property> {
    let unit = object_at(html, "{\"unitId\":")?;
    let a = &unit["address"];
    let s = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
    let number = |key: &str| -> Option<f64> {
        let at = html.find(&format!("\"{}\":", key))? + key.len() + 3;
        let end = html[at..].find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))?;
        html[at..at + end].parse().ok()
    };
    // The street address less the unit's number ("39939 Stevenson Common 2017").
    let line = s(&a["addressLine1"]);
    let name = s(&unit["name"]);
    let address = line.strip_suffix(name.as_str()).map(|l| l.trim().to_string()).unwrap_or(line);
    // The page's title: "Avalon Fremont | AvalonBay Communities".
    let community = html.find("<title>").map(|i| {
        let rest = &html[i + 7..];
        rest[..rest.find(['|', '<']).unwrap_or(0)].trim().to_string()
    }).filter(|n| !n.is_empty());
    Some(Property {
        name: community.unwrap_or_else(|| s(&unit["propertyId"])), address, city: s(&a["city"]), state: s(&a["state"]),
        zip: s(&a["zip"]), latitude: number("latitude")?, longitude: number("longitude")?,
    })
}

/// An AvalonBay unit page's quotes: every term, unfurnished and furnished,
/// for the first move-in day and one a week after it.
pub fn avb_unit(html: &str) -> Vec<Quote> {
    let Some(unit) = object_at(html, "{\"unitId\":") else { return vec![] };
    let id = unit["unitId"].as_str().unwrap_or("").to_string();
    let bedrooms = unit["bedroom"].as_u64().unwrap_or(0) as u32;
    let sqft = unit["squareFeet"].as_f64().unwrap_or(0.0);
    let mut quotes = Vec::new();
    let days = unit["unitRentPrice"]["pricesPerMoveinDate"].as_array().cloned().unwrap_or_default();
    for (i, day) in days.iter().enumerate() {
        if i % 7 != 0 { continue }
        // "12/23/2026 5:00:00 AM +00:00"
        let Some(available) = day["moveInDate"].as_str().and_then(|d| d.split(' ').next())
            .and_then(|d| NaiveDate::parse_from_str(d, "%m/%d/%Y").ok()) else { continue };
        let Some(terms) = day["pricesPerTerms"].as_object() else { continue };
        for (months, p) in terms {
            let Ok(months) = months.parse::<u32>() else { continue };
            for (field, furnished) in [("price", false), ("furnishedPrice", true)] {
                if let Some(price) = p[field].as_f64().filter(|p| *p > 0.0) {
                    quotes.push(Quote { unit: id.clone(), bedrooms, sqft, available, months, price, furnished });
                }
            }
        }
    }
    quotes
}

/// A unit's asking rent at one term, moving in on `available`.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub unit: String,
    pub bedrooms: u32,
    pub sqft: f64,
    pub available: NaiveDate,
    pub months: u32,
    /// Monthly, in dollars.
    pub price: f64,
    pub furnished: bool,
}

impl Quote {
    /// The month (1–12) the lease would end in.
    pub fn ends_in(&self) -> u32 {
        self.available.checked_add_months(Months::new(self.months)).map(|d| d.month()).unwrap_or(0)
    }
}

/// Where the quotes are: a property and its place on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub name: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// One of the page's `ea5.<name> = {...};` assignments, as JSON.
fn ea5(html: &str, name: &str) -> Option<Value> {
    let prefix = format!("ea5.{} = ", name);
    let json = html.lines().find_map(|l| l.trim().strip_prefix(prefix.as_str()).map(|j| j.trim_end_matches(';')))?;
    serde_json::from_str(json).ok()
}

/// The property of one of Equity Residential's pages.
pub fn eqr_property(html: &str) -> Option<Property> {
    let v = ea5(html, "property")?;
    let s = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    Some(Property {
        name: s("Name"), address: s("Address"), city: s("City"), state: s("State"), zip: s("Zip"),
        latitude: v["Coordinates"]["Latitude"].as_f64()?, longitude: v["Coordinates"]["Longitude"].as_f64()?,
    })
}

/// The quotes on one of Equity Residential's property pages.
pub fn eqr_page(html: &str) -> Vec<Quote> {
    let Some(v) = ea5(html, "unitAvailability") else { return vec![] };
    let mut quotes = Vec::new();
    for bedrooms in v["BedroomTypes"].as_array().into_iter().flatten() {
        for u in bedrooms["AvailableUnits"].as_array().into_iter().flatten() {
            let Some(available) = u["AvailableDate"].as_str().and_then(|d| NaiveDate::parse_from_str(d, "%m/%d/%Y").ok()) else { continue };
            let unit = format!("{}-{}", u["BuildingId"].as_i64().unwrap_or(0), u["UnitId"].as_str().map(String::from).unwrap_or_else(|| u["UnitId"].to_string()));
            let bedrooms = u["Bed"].as_u64().unwrap_or(0) as u32;
            let sqft = u["SqFt"].as_f64().unwrap_or(0.0);
            for (field, furnished) in [("Terms", false), ("FurnishedTerms", true)] {
                for t in u[field].as_array().into_iter().flatten() {
                    let (Some(months), Some(price)) = (t["Length"].as_u64(), t["Price"].as_f64()) else { continue };
                    if price > 0.0 {
                        quotes.push(Quote { unit: unit.clone(), bedrooms, sqft, available, months: months as u32, price, furnished });
                    }
                }
            }
        }
    }
    quotes
}

/// The premium of shorter leases over a year's: each quote against the
/// same unit's 12-month quote (same move-in day, both furnished or not),
/// as a fraction (0.2: 20% more a month).
#[derive(Clone, Debug, PartialEq)]
pub struct Premium {
    pub months: u32,
    /// The month (1–12) the lease would begin, and end.
    pub moves_in: u32,
    pub ends_in: u32,
    pub premium: f64,
}

/// The premiums of `quotes` (one property's: units are named within it).
pub fn premiums(quotes: &[Quote]) -> Vec<Premium> {
    let year: std::collections::HashMap<(&str, NaiveDate, bool), f64> = quotes.iter().filter(|q| q.months == 12)
        .map(|q| ((q.unit.as_str(), q.available, q.furnished), q.price)).collect();
    quotes.iter().filter(|q| q.months != 12).filter_map(|q| {
        let year = year.get(&(q.unit.as_str(), q.available, q.furnished))?;
        Some(Premium { months: q.months, moves_in: q.available.month(), ends_in: q.ends_in(), premium: q.price / year - 1.0 })
    }).collect()
}

/// The median of some premiums, None without any.
pub fn median(mut xs: Vec<f64>) -> Option<f64> {
    if xs.is_empty() { return None }
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    Some(if n % 2 == 1 { xs[n / 2] } else { (xs[n / 2 - 1] + xs[n / 2]) / 2.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<script>
        ea5.property = {"Name":"Radius Uptown Apartments","Address":"1950 N. Broadway ","City":"Denver","State":"CO","Zip":"80202","Coordinates":{"Latitude":39.7469,"Longitude":-104.9857}};
        ea5.unitAvailability = {"BedroomTypes":[{"Id":0,"DisplayName":"Studio","AvailableUnits":[{"UnitId":"1102","BuildingId":1,"Bed":0,"SqFt":563,"AvailableDate":"1/21/2027","Terms":[{"Length":3,"Price":1740},{"Length":6,"Price":1390},{"Length":8,"Price":1580},{"Length":12,"Price":1390}],"FurnishedTerms":[]}]}]};
    </script>"#;

    #[test]
    fn reads_a_page_and_its_premiums() {
        let q = eqr_page(PAGE);
        assert_eq!(q.len(), 4);
        assert_eq!(q[0].unit, "1-1102");
        assert_eq!(q[0].available, NaiveDate::from_ymd_opt(2027, 1, 21).unwrap());
        // Six months from January 21 ends in July; eight, in September.
        assert_eq!(q[1].ends_in(), 7);
        assert_eq!(q[2].ends_in(), 9);
        let p = premiums(&q);
        assert_eq!(p.len(), 3);
        assert!((p[0].premium - (1740.0 / 1390.0 - 1.0)).abs() < 1e-9);
        assert_eq!(p[1].premium, 0.0);
        assert_eq!(median(vec![0.3, 0.1, 0.2]), Some(0.2));
        let p = eqr_property(PAGE).unwrap();
        assert_eq!((p.city.as_str(), p.state.as_str(), p.address.as_str()), ("Denver", "CO", "1950 N. Broadway"));
        assert_eq!(p.latitude, 39.7469);
    }
}

#[cfg(test)]
mod avb_tests {
    use super::*;

    const UNIT: &str = r#"<title>Avalon Fremont | AvalonBay Communities</title><script>{"unitId":"AVB-CA001-00C-2017","propertyId":"AVB-CA001","name":"2017","address":{"addressLine1":"39939 Stevenson Common 2017","city":"Fremont","state":"CA","zip":"94538"},"bedroom":2,"squareFeet":1120,"unitRentPrice":{"pricesPerMoveinDate":[{"moveInDate":"12/23/2026 5:00:00 AM +00:00","pricesPerTerms":{"3":{"price":5505,"furnishedPrice":7005},"12":{"price":3690,"furnishedPrice":5190}}}]}} "latitude":37.543598,"longitude":-121.971816</script>"#;

    #[test]
    fn reads_a_unit_page() {
        let p = avb_property(UNIT).unwrap();
        assert_eq!((p.name.as_str(), p.address.as_str(), p.city.as_str()), ("Avalon Fremont", "39939 Stevenson Common", "Fremont"));
        assert_eq!(p.longitude, -121.971816);
        let q = avb_unit(UNIT);
        assert_eq!(q.len(), 4);
        let three = q.iter().find(|q| q.months == 3 && !q.furnished).unwrap();
        assert_eq!((three.price, three.bedrooms, three.available), (5505.0, 2, NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()));
        let p = premiums(&q);
        assert!(p.iter().any(|p| p.months == 3 && (p.premium - (5505.0 / 3690.0 - 1.0)).abs() < 1e-9));
    }
}

/// A unit's rents by term read as a curve, like a bond's yields by
/// maturity: a lease is the tenant's debt, so many months at so much a
/// month. The forward rent between two terms is what the longer lease
/// implicitly charges for the months beyond the shorter: (b·R_b − a·R_a)
/// / (b − a). Below the longer rent, it's what the landlord gives up for
/// not having to lease the unit again sooner.
pub fn forward_rent(a: u32, rent_a: f64, b: u32, rent_b: f64) -> Option<f64> {
    (b > a).then(|| (b as f64 * rent_b - a as f64 * rent_a) / (b - a) as f64)
}

/// The premium over a year's rent split in two: one part for the lease's
/// length, one for the month it ends, fitted together by least squares
/// (premium = term effect + month effect), the month effects averaging
/// zero. Within one reading most move-in days fall in the same few weeks,
/// so a term nearly fixes the month it ends; the split sharpens as the
/// readings span more move-in months (`move_in_months`).
#[derive(Clone, Debug, PartialEq)]
pub struct Season {
    /// The premium of each term (months), in a month of average season.
    pub terms: Vec<(u32, f64)>,
    /// Each month's (1–12) premium over the average month, for ending a
    /// lease in it.
    pub months: Vec<(u32, f64)>,
    pub quotes: usize,
    /// How many different months the quotes move in: 1 can't separate
    /// the season from the term.
    pub move_in_months: usize,
}

pub fn season(premiums: &[Premium]) -> Option<Season> {
    let mut terms: Vec<u32> = premiums.iter().map(|p| p.months).collect();
    terms.sort();
    terms.dedup();
    let mut months: Vec<u32> = premiums.iter().map(|p| p.ends_in).collect();
    months.sort();
    months.dedup();
    let mut moves: Vec<u32> = premiums.iter().map(|p| p.moves_in).collect();
    moves.sort();
    moves.dedup();
    // A column for each term; one for each month but the first (its effect
    // is 0, before the months are centered).
    let x: Vec<Vec<f64>> = premiums.iter().map(|p| {
        terms.iter().map(|t| (p.months == *t) as u8 as f64)
            .chain(months.iter().skip(1).map(|m| (p.ends_in == *m) as u8 as f64)).collect()
    }).collect();
    let y: Vec<f64> = premiums.iter().map(|p| p.premium).collect();
    // A little ridge: a term and an end month can't be told apart when the
    // move-in days don't vary; it keeps the fit from breaking, and the
    // split between them small, then.
    let fit = stats::regression::least_squares(&x, &y, 1e-3)?;
    let (t, m) = fit.coefficients.split_at(terms.len());
    let month: Vec<f64> = std::iter::once(0.0).chain(m.iter().copied()).collect();
    let mean = month.iter().sum::<f64>() / month.len() as f64;
    Some(Season {
        terms: terms.iter().zip(t).map(|(t, c)| (*t, c + mean)).collect(),
        months: months.iter().zip(&month).map(|(m, c)| (*m, c - mean)).collect(),
        quotes: premiums.len(),
        move_in_months: moves.len(),
    })
}

#[cfg(test)]
mod season_tests {
    use super::*;

    #[test]
    fn forward_rent_of_a_short_and_a_year() {
        // Fremont: 3 months at $5,505, 12 at $3,690: months 4–12 at $3,085.
        assert_eq!(forward_rent(3, 5505.0, 12, 3690.0), Some(3085.0));
        assert_eq!(forward_rent(12, 1.0, 3, 1.0), None);
    }

    #[test]
    fn splits_the_term_from_the_season() {
        // Short leases cost 30% more, 3 more points a month shorter than 6;
        // ending in June or July takes 20 points off. Moving in every month.
        let mut p = Vec::new();
        for moves_in in 1..=12u32 {
            for months in [3u32, 4, 5, 6, 9] {
                let ends_in = (moves_in - 1 + months) % 12 + 1;
                let term = 0.3 + 0.03 * (6 - months.min(6)) as f64 - 0.02 * months.saturating_sub(6) as f64;
                let summer = if ends_in == 6 || ends_in == 7 { -0.2 } else { 0.0 };
                p.push(Premium { months, moves_in, ends_in, premium: term + summer });
            }
        }
        let s = season(&p).unwrap();
        assert_eq!(s.move_in_months, 12);
        let month = |m| s.months.iter().find(|x| x.0 == m).unwrap().1;
        let term = |t| s.terms.iter().find(|x| x.0 == t).unwrap().1;
        // June against March: the 20 points, whatever the terms.
        assert!((month(6) - month(3) + 0.2).abs() < 0.01, "{}", month(6) - month(3));
        assert!((term(3) - term(6) - 0.09).abs() < 0.01, "{}", term(3) - term(6));
    }
}

/// A lessee's leases read as a bond (ASC 842 puts them on the balance
/// sheet as debt): the payments it owes by year, as its 10-K's maturity
/// table gives them (years 1–5 and the rest), and what they're carried at
/// (the liability: the payments discounted at its own borrowing rate).
#[derive(Clone, Debug, PartialEq)]
pub struct LeaseDebt {
    /// Years 1 to 5.
    pub due: [f64; 5],
    pub after_five: f64,
    /// The liability: the present value.
    pub liability: f64,
}

impl LeaseDebt {
    /// The payments by year, the rest after year 5 spread at year 5's pace
    /// (its last year a part), each paid mid-year.
    pub fn cash_flows(&self) -> Vec<(f64, f64)> {
        let mut flows: Vec<(f64, f64)> = self.due.iter().enumerate().map(|(i, p)| (i as f64 + 0.5, *p)).collect();
        let pace = if self.due[4] > 0.0 { self.due[4] } else { self.due.iter().copied().fold(0.0, f64::max) };
        if self.after_five > 0.0 && pace > 0.0 {
            let (mut left, mut year) = (self.after_five, 5.5);
            while left > 1e-9 && year < 100.0 {
                let p = left.min(pace);
                flows.push((year, p));
                left -= p;
                year += 1.0;
            }
        }
        flows
    }

    fn present_value(flows: &[(f64, f64)], rate: f64) -> f64 {
        flows.iter().map(|(t, p)| p / (1.0 + rate).powf(*t)).sum()
    }

    /// The rate that discounts the payments to the liability: the yield
    /// the lessee's lease debt carries (bisection). None when it doesn't
    /// lie between -50% and 100%.
    pub fn implied_yield(&self) -> Option<f64> {
        let flows = self.cash_flows();
        let f = |r: f64| Self::present_value(&flows, r) - self.liability;
        let (mut lo, mut hi) = (-0.5, 1.0);
        if f(lo) * f(hi) > 0.0 { return None }
        for _ in 0..100 {
            let mid = (lo + hi) / 2.0;
            if f(lo) * f(mid) <= 0.0 { hi = mid } else { lo = mid }
        }
        Some((lo + hi) / 2.0)
    }

    /// Macaulay duration at `rate`, in years: when, on average, the money
    /// is paid, weighted by present value.
    pub fn duration(&self, rate: f64) -> f64 {
        let flows = self.cash_flows();
        let pv = Self::present_value(&flows, rate);
        if pv <= 0.0 { return 0.0 }
        flows.iter().map(|(t, p)| t * p / (1.0 + rate).powf(*t)).sum::<f64>() / pv
    }
}

/// A yield curve's rate at `years`, linearly between its points (years,
/// rate), flat beyond the ends.
pub fn rate_at(curve: &[(f64, f64)], years: f64) -> Option<f64> {
    let first = curve.first()?;
    if years <= first.0 { return Some(first.1) }
    for w in curve.windows(2) {
        if years <= w[1].0 {
            let f = (years - w[0].0) / (w[1].0 - w[0].0);
            return Some(w[0].1 + f * (w[1].1 - w[0].1));
        }
    }
    curve.last().map(|l| l.1)
}

#[cfg(test)]
mod debt_tests {
    use super::*;

    #[test]
    fn a_lease_as_a_bond() {
        // 100 a year for 7 years discounted at 5% (mid-year).
        let flows: Vec<f64> = vec![100.0; 7];
        let pv: f64 = flows.iter().enumerate().map(|(i, p)| p / 1.05f64.powf(i as f64 + 0.5)).sum();
        let d = LeaseDebt { due: [100.0; 5], after_five: 200.0, liability: pv };
        assert_eq!(d.cash_flows().len(), 7);
        assert!((d.implied_yield().unwrap() - 0.05).abs() < 1e-9);
        let dur = d.duration(0.05);
        assert!(dur > 3.0 && dur < 3.5, "{}", dur);
        assert_eq!(rate_at(&[(1.0, 4.0), (5.0, 4.4)], 3.0), Some(4.2));
    }
}

/// UDR's pricing page's view model (`window.udr.jsonObjPropertyViewModel`).
fn udr_model(html: &str) -> Option<Value> {
    let json = html.lines().find_map(|l| l.trim().strip_prefix("window.udr.jsonObjPropertyViewModel = ").map(|j| j.trim_end_matches(';')))?;
    serde_json::from_str(json).ok()
}

/// A UDR property: its name and address from the pricing page, where it
/// is from the property's main page (`"latitude":…`).
pub fn udr_property(pricing: &str, main: &str) -> Option<Property> {
    let v = udr_model(pricing)?;
    let number = |key: &str| -> Option<f64> {
        let at = main.find(&format!("\"{}\":", key))? + key.len() + 3;
        let rest = main[at..].trim_start_matches('"');
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))?;
        rest[..end].parse().ok()
    };
    // "388 Beale Street, San Francisco, CA 94105"
    let full = v["fullAddress"].as_str().unwrap_or("");
    let parts: Vec<&str> = full.split(", ").collect();
    let (address, city, zip) = match parts.as_slice() {
        [street, city, state_zip] => (street.to_string(), city.to_string(), state_zip.rsplit(' ').next().unwrap_or("").to_string()),
        _ => (full.to_string(), String::new(), String::new()),
    };
    Some(Property {
        name: v["propertyName"].as_str().unwrap_or("").to_string(), address, city,
        state: v["stateAbbr"].as_str().unwrap_or("").to_string(), zip,
        latitude: number("latitude")?, longitude: number("longitude")?,
    })
}

/// A UDR pricing page's quotes: each available unit at every term, for the
/// first move-in day and one a week after (its rents matrix runs daily),
/// unfurnished; the corporate (furnished) rent as furnished.
pub fn udr_page(pricing: &str) -> Vec<Quote> {
    let Some(v) = udr_model(pricing) else { return vec![] };
    let mut quotes = Vec::new();
    for plan in v["floorPlans"].as_array().into_iter().flatten() {
        for u in plan["units"].as_array().into_iter().flatten() {
            let unit = u["marketingName"].as_str().map(String::from).unwrap_or_else(|| u["apartmentId"].to_string());
            let bedrooms = u["bedrooms"].as_u64().unwrap_or(0) as u32;
            let sqft = u["sqFt"].as_f64().unwrap_or(0.0);
            let rows = u["rentsMatrix"].as_array().cloned().unwrap_or_default();
            let mut days: Vec<NaiveDate> = rows.iter().filter_map(|r| NaiveDate::parse_from_str(r["MoveInDate"].as_str()?, "%Y-%m-%d").ok()).collect();
            days.sort();
            days.dedup();
            let kept: std::collections::HashSet<NaiveDate> = days.iter().step_by(7).copied().collect();
            for r in &rows {
                let (Some(available), Some(months)) = (r["MoveInDate"].as_str().and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()), r["LeaseTerm"].as_u64()) else { continue };
                if !kept.contains(&available) { continue }
                for (field, furnished) in [("Rent", false), ("CorporateRent", true)] {
                    if let Some(price) = r[field].as_f64().filter(|p| *p > 0.0) {
                        quotes.push(Quote { unit: unit.clone(), bedrooms, sqft, available, months: months as u32, price, furnished });
                    }
                }
            }
        }
    }
    quotes
}

#[cfg(test)]
mod udr_tests {
    use super::*;

    const PRICING: &str = r#"<script>
        window.udr.jsonObjPropertyViewModel = {"propertyName":"388 Beale","fullAddress":"388 Beale Street, San Francisco, CA 94105","stateAbbr":"CA","floorPlans":[{"units":[{"marketingName":"1411","apartmentId":9557377,"bedrooms":1,"sqFt":808,"rentsMatrix":[{"LeaseTerm":3,"MoveInDate":"2026-12-09","Rent":14543,"CorporateRent":14943},{"LeaseTerm":12,"MoveInDate":"2026-12-09","Rent":6990,"CorporateRent":null},{"LeaseTerm":3,"MoveInDate":"2026-12-10","Rent":14600}]}]}]};
    </script>"#;

    #[test]
    fn reads_a_pricing_page() {
        let p = udr_property(PRICING, r#"{"latitude":37.787602,"longitude":-122.392}"#).unwrap();
        assert_eq!((p.name.as_str(), p.address.as_str(), p.city.as_str(), p.zip.as_str()), ("388 Beale", "388 Beale Street", "San Francisco", "94105"));
        assert_eq!(p.latitude, 37.787602);
        let q = udr_page(PRICING);
        // The 9th only (one move-in day a week), unfurnished and corporate.
        assert_eq!(q.len(), 3);
        assert!(q.iter().any(|q| q.months == 3 && q.furnished && q.price == 14943.0));
        let p = premiums(&q);
        assert!(p.iter().any(|p| p.months == 3 && !q.is_empty() && (p.premium - (14543.0 / 6990.0 - 1.0)).abs() < 1e-9));
    }
}

/// Essex's quotes, as read from its site's own API (essexapartmenthomes.com,
/// /api/properties/<id>/units/<unit>/availability: every term from 1 to 13
/// months, for each move-in day) by a browser, one line each, tab-separated:
///
/// ```text
/// P  <path>  <name>  <address>  <city>  <state>  <zip>  <lat>  <lng>
/// U  <path>  <unit>  <beds>  <sqft>  <move-in day>  1:<rent>,2:<rent>,…
/// ```
///
/// Each property with its quotes, the property's page as its key.
pub fn essex_lines(text: &str) -> Vec<(String, Property, Vec<Quote>)> {
    let mut out: Vec<(String, Property, Vec<Quote>)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["P", path, name, address, city, state, zip, lat, lng] => {
                let (Ok(latitude), Ok(longitude)) = (lat.parse(), lng.parse()) else { continue };
                out.push((path.to_string(), Property {
                    name: name.to_string(), address: address.to_string(), city: city.to_string(),
                    state: state.to_string(), zip: zip.to_string(), latitude, longitude,
                }, Vec::new()));
            }
            ["U", path, unit, beds, sqft, day, terms] => {
                let Some(p) = out.iter_mut().rev().find(|p| p.0 == *path) else { continue };
                let Ok(available) = NaiveDate::parse_from_str(day, "%Y-%m-%d") else { continue };
                for t in terms.split(',') {
                    let Some((m, r)) = t.split_once(':') else { continue };
                    let (Ok(months), Ok(price)) = (m.parse::<u32>(), r.parse::<f64>()) else { continue };
                    if price > 0.0 {
                        p.2.push(Quote { unit: unit.to_string(), bedrooms: beds.parse().unwrap_or(0), sqft: sqft.parse().unwrap_or(0.0),
                                         available, months, price, furnished: false });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod essex_tests {
    use super::*;

    #[test]
    fn reads_the_lines() {
        let text = "P\t/apartments/anaheim/park-viridian\tPark Viridian\t1515 E Katella Avenue\tAnaheim\tCA\t92805\t33.80431900\t-117.89307800\n\
                    U\t/apartments/anaheim/park-viridian\t3142\t0\t593\t2026-12-09\t1:10209,2:5907,3:4647,12:2969,13:2537\n";
        let p = essex_lines(text);
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].1.name.as_str(), p[0].1.zip.as_str(), p[0].1.latitude), ("Park Viridian", "92805", 33.804319));
        assert_eq!(p[0].2.len(), 5);
        let pr = premiums(&p[0].2);
        assert!(pr.iter().any(|x| x.months == 3 && (x.premium - (4647.0 / 2969.0 - 1.0)).abs() < 1e-9));
    }
}
