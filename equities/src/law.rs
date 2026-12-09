//! The law of renting, from federal down: what each jurisdiction lets a
//! landlord and a host do, as data, each rule with the law that makes it
//! and whether it has been checked against that law's text.
//!
//! First, short-term rentals (stays under 30 days), whose rules explain
//! much of how a city's listings look: where an unhosted stay under 30
//! nights is banned, listings ask for 30 or more (New York: 81% of them).
//! Rent caps, just cause, deposits and notice come next.
//!
//! An entry from memory is `checked: false` until it has been read against
//! the cited text; a rule's effective date is the latest change known.
//! The cities' codes on Municode and American Legal refuse automated
//! reading; a city's own published text (D.C.'s council publishes its code
//! as open XML) or a document the user downloads is what checks them.

/// A level of government.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Federal,
    State,
    County,
    City,
}

/// A jurisdiction's rules for stays under 30 nights.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortTermRentals {
    pub jurisdiction: &'static str,
    pub level: Level,
    /// Inside Airbnb's name for the place, where it has one ("new-york-city").
    pub inside_airbnb: Option<&'static str>,
    /// An unhosted stay (the host away) under 30 nights is not allowed.
    pub unhosted_banned: bool,
    /// Only the host's primary residence may be rented short-term.
    pub primary_residence_only: bool,
    pub registration_required: bool,
    /// A cap on unhosted nights a year, where there is one.
    pub unhosted_nights_cap: Option<u32>,
    /// The state forbids its local governments to restrict short-term
    /// rentals (Florida, for rules adopted after June 1, 2011).
    pub state_preempts_local: bool,
    /// The law: "NYC Admin. Code § 26-3101 et seq.; MDL § 4(8)".
    pub citation: &'static str,
    /// The latest change in force, as known.
    pub effective: &'static str,
    /// Read against the cited text.
    pub checked: bool,
}

/// The rules known, by jurisdiction. Unchecked entries are from memory of
/// the ordinances as of 2025 and are to be read against their text.
pub fn short_term_rentals() -> Vec<ShortTermRentals> {
    use Level::*;
    let r = |jurisdiction, level, inside_airbnb, unhosted_banned, primary_residence_only, registration_required, unhosted_nights_cap, citation, effective| ShortTermRentals {
        jurisdiction, level, inside_airbnb, unhosted_banned, primary_residence_only, registration_required, unhosted_nights_cap,
        state_preempts_local: false, citation, effective, checked: false,
    };
    let mut out = vec![
        // The ban on paid stays under 30 days checked 2026-12-07 against MDL
        // § 4(8)(a) (nysenate.gov): a class A dwelling "shall only be used for
        // permanent residence purposes", 30 consecutive days or more. Local
        // Law 18's registration and host-present rules not yet read.
        r("New York City", City, Some("new-york-city"), true, true, true, None,
          "NY Multiple Dwelling Law § 4(8)(a); NYC Admin. Code § 26-3101 et seq. (Local Law 18 of 2022)", "2023-09-05"),
        r("Los Angeles", City, Some("los-angeles"), false, true, true, Some(120),
          "LAMC § 12.22 A.32 (Home-Sharing Ordinance, Ord. 185931)", "2019-07-01"),
        r("San Francisco", City, Some("san-francisco"), false, true, true, Some(90),
          "SF Admin. Code ch. 41A", "2017-01-01"),
        // Checked 2026-12-07 against D.C. Law 22-307 (dccouncil/law-xml):
        // "shall be the host's primary residence"; a license endorsement; a
        // vacation rental "no more than 90 nights cumulatively in any
        // calendar year". Marked checked below.
        r("Washington, D.C.", City, Some("washington-dc"), false, true, true, Some(90),
          "D.C. Law 22-307 (Short-term Rental Regulation and Affordable Housing Protection Act of 2018)", "2022-10-01"),
        r("Boston", City, Some("boston"), false, true, true, None,
          "Boston City Code § 9-14 (Short-Term Residential Rental Ordinance)", "2019-01-01"),
        r("Denver", City, Some("denver"), false, true, true, None,
          "Denver Rev. Mun. Code ch. 33, art. VI", "2017-01-01"),
        r("Seattle", City, Some("seattle"), false, false, true, None,
          "Seattle Mun. Code ch. 6.600 (an operator: a primary residence and one more unit)", "2019-01-01"),
        r("Chicago", City, Some("chicago"), false, false, true, None,
          "Chicago Mun. Code ch. 4-14 (Shared Housing Units) and 4-6-300 (Vacation Rentals)", "2016-12-01"),
        r("Nashville", City, Some("nashville"), false, false, true, None,
          "Metro Nashville Code § 6.28.030; non-owner-occupied permits limited in residential zones (Code § 17.16.250)", "2020-01-01"),
        r("New Orleans", City, Some("new-orleans"), false, false, true, None,
          "New Orleans Comprehensive Zoning Ordinance art. 21.8; City Code ch. 26 (one residential permit per block face, 2023)", "2023-01-01"),
        r("San Diego", City, Some("san-diego"), false, false, true, None,
          "San Diego Mun. Code ch. 5, art. 10 (Ord. O-21305: whole-home licenses capped at 1% of housing units)", "2022-10-01"),
    ];
    for r in out.iter_mut().filter(|r| r.jurisdiction == "Washington, D.C.") { r.checked = true }
    // Florida preempts local short-term rental rules adopted after June 1,
    // 2011: Broward's listings are almost all short (4% ask 30+ nights).
    out.push(ShortTermRentals {
        jurisdiction: "Florida", level: State, inside_airbnb: Some("broward-county"), unhosted_banned: false,
        primary_residence_only: false, registration_required: false, unhosted_nights_cap: None, state_preempts_local: true,
        // Checked 2026-12-07 (leg.state.fl.us, 2026 Statutes): "may not prohibit
        // vacation rentals or regulate the duration or frequency of rental";
        // laws adopted on or before June 1, 2011 exempt.
        citation: "Fla. Stat. § 509.032(7)(b)", effective: "2011-06-01", checked: true,
    });
    out
}

/// The rules for an Inside Airbnb place, if known.
pub fn short_term_rentals_for(inside_airbnb: &str) -> Option<ShortTermRentals> {
    short_term_rentals().into_iter().find(|r| r.inside_airbnb == Some(inside_airbnb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_cites_its_law() {
        for r in short_term_rentals() {
            assert!(!r.citation.is_empty() && r.effective.len() == 10, "{}", r.jurisdiction);
        }
        assert!(short_term_rentals_for("new-york-city").unwrap().unhosted_banned);
        assert!(short_term_rentals_for("broward-county").unwrap().state_preempts_local);
    }
}
