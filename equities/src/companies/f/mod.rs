//! Ford Motor: what it files that no other company does. Its vehicles on
//! operating leases, mostly Ford Credit's, carry its own element.

use crate::item::Item;

/// Who this company is with each regulator it files with (company.rs
/// dispatches its own elements, names and corrections by these).
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(37996)];

/// The item one of Ford's own elements reports.
pub fn item(tag: &str) -> Option<Item> {
    match tag {
        "f_NetInvestmentInOperatingLeasesNoncurrent" => Some(Item::OperatingLeaseVehiclesNet),
        _ => None,
    }
}

/// What Ford calls its own sections and rows (its lending arm, its
/// vehicles), which the shared labels don't name: the item each reports.
pub fn label(label: &str) -> Option<Item> {
    match label {
        "Company excluding Ford Credit" => Some(Item::AutomotiveRevenue),
        "Ford Credit" => Some(Item::FinancialServicesRevenue),
        "Ford Credit finance receivables, net" => Some(Item::FinanceReceivablesCurrent),
        _ => None,
    }
}

/// Ford's U.S. sales in a quarter as its release states them: its total
/// ("Total sales: 612,095", Ford and Lincoln), the quarter's own where
/// stated, else the year to date less the quarter before's year to date.
pub fn total(year: i32, quarter: u32) -> Option<u64> {
    let rows: Vec<_> = crate::sources::model_sales::by("F").into_iter().filter(|s| s.nameplate == "Total" && s.measure == "sold").collect();
    let at = |q: u32, scope: &str| rows.iter().filter(|s| (s.year, s.quarter, s.scope) == (year, q, scope)).max_by_key(|s| s.filed).map(|s| s.units);
    at(quarter, "quarter").or_else(|| {
        let ytd = at(quarter, "year to date")?;
        if quarter == 1 { return Some(ytd) }
        let before = at(quarter - 1, "year to date").or_else(|| (quarter == 2).then(|| at(1, "quarter")).flatten())?;
        ytd.checked_sub(before)
    })
}

/// Ford's U.S. fleet as sold in a quarter, by its vehicles' physics
/// (vehicles::fleet over the nameplates its release counts for the
/// quarter alone), and its stated total, for the matched share.
///
/// F-Series counts the Super Duty pickups too, which the EPA doesn't test;
/// matching all of it to the F-150 would make the fleet look lighter than
/// it is. Where the release states Super Duty's quarter as well, F-Series
/// less Super Duty is matched to the F-150 and Super Duty stays unmatched;
/// where it doesn't (every release read so far), F-Series stays unmatched
/// whole, its units in the fleet's but not in what's weighed.
pub fn sold_fleet(year: i32, quarter: u32) -> Option<(crate::vehicles::Fleet, Option<u64>)> {
    let mut latest: Vec<(&'static str, u64, chrono::NaiveDate)> = Vec::new();
    for s in crate::sources::model_sales::by("F").into_iter()
        .filter(|s| (s.year, s.quarter, s.scope, s.measure) == (year, quarter, "quarter", "sold") && s.nameplate != "Total") {
        match latest.iter_mut().find(|x| x.0 == s.nameplate) { Some(x) if s.filed >= x.2 => { x.1 = s.units; x.2 = s.filed } Some(_) => {} None => latest.push((s.nameplate, s.units, s.filed)) }
    }
    if latest.is_empty() { return None }
    let super_duty = latest.iter().find(|x| x.0 == "Super Duty").map(|x| x.1);
    let sold: Vec<(&str, u64)> = latest.iter().map(|&(n, u, _)| match (n, super_duty) {
        ("F-Series", Some(sd)) => ("F-Series", u.saturating_sub(sd)),
        // vehicles::models_of matches nothing named for Super Duty.
        ("F-Series", None) => ("F-Series and Super Duty", u),
        _ => (n, u),
    }).collect();
    Some((crate::vehicles::fleet("Ford", 2026, &sold), total(year, quarter)))
}

#[cfg(test)]
mod tests {
    /// Ford's totals as its releases state them: 612,095 in the second
    /// quarter of 2025, 545,522 in the third; 457,315 in the first of
    /// 2026 and 1,006,515 in its first half, so 549,200 in its second.
    #[test]
    fn totals() {
        assert_eq!(super::total(2025, 2), Some(612_095));
        assert_eq!(super::total(2025, 3), Some(545_522));
        assert_eq!(super::total(2026, 1), Some(457_315));
        assert_eq!(super::total(2026, 2), Some(549_200));
    }

    /// F-Series without a Super Duty count of its own stays unmatched: the
    /// weighed fleet is Ford's other nameplates.
    #[test]
    fn f_series_whole_is_unmatched() {
        let (f, _) = super::sold_fleet(2025, 1).unwrap();
        let fs = f.nameplates.iter().find(|n| n.0 == "F-Series and Super Duty").unwrap();
        assert_eq!(fs.1, 190_389);
        assert!(fs.2.is_none());
    }

    #[test]
    fn its_own_elements() {
        assert_eq!(super::item("f_NetInvestmentInOperatingLeasesNoncurrent"), Some(crate::item::Item::OperatingLeaseVehiclesNet));
    }
}
