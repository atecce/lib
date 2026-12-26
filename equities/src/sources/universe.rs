//! Every company lib knows, with its EDGAR CIK (src/universe.txt): what
//! the generic XBRL-facts readers (interest, revenue, maturities) are run
//! for by perl/facts_universe.sh.

/// (ticker, CIK), sorted by ticker.
pub fn universe() -> Vec<(&'static str, u64)> {
    include_str!("../universe.txt").lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .filter_map(|l| { let mut f = l.split('\t'); Some((f.next()?, f.next()?.parse().ok()?)) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many of the universe each reader has rows for: none of them
    /// should fall back to the handful it began with.
    #[test]
    fn readers_cover_the_universe() {
        let u = universe();
        assert!(u.len() >= 60, "{}", u.len());
        let covered = |has: &dyn Fn(&str) -> bool| u.iter().filter(|(t, _)| has(t)).count();
        let interest = covered(&|t| !super::super::interest::by(t).is_empty());
        let revenue = covered(&|t| !super::super::revenue::by(t).is_empty());
        let debt = covered(&|t| !super::super::maturities::by(t, "debt").is_empty());
        let leases = covered(&|t| !super::super::maturities::by(t, "operating lease").is_empty());
        eprintln!("of {}: interest {interest}, revenue {revenue}, debt ladders {debt}, operating lease ladders {leases}", u.len());
        assert!(interest >= 40 && revenue >= 50 && debt >= 30 && leases >= 40, "interest {interest}, revenue {revenue}, debt {debt}, leases {leases}");
    }
}
