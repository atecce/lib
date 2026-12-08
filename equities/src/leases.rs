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
    pub ends_in: u32,
    pub premium: f64,
}

pub fn premiums(quotes: &[Quote]) -> Vec<Premium> {
    quotes.iter().filter(|q| q.months != 12).filter_map(|q| {
        let year = quotes.iter().find(|y| y.months == 12 && y.unit == q.unit && y.available == q.available && y.furnished == q.furnished)?;
        Some(Premium { months: q.months, ends_in: q.ends_in(), premium: q.price / year.price - 1.0 })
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
