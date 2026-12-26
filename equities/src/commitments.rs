//! The commitments graph: who has committed money to whom for compute,
//! hosting, power and chips, as each side's filings state it. The edges
//! come from three readings:
//!
//! - Anthropic's prospectus (companies::ant): its compute commitments by
//!   counterparty, the buyer's side, with the direction as stated.
//! - The customers a backlog names (sources::backlog): the seller's side,
//!   the direction as stated (OpenAI's $38bn in Amazon's).
//! - The agreements companies announce (sources::agreements): a sentence
//!   naming a party and an amount. Its direction is read from the parties'
//!   roles (parties.txt): money goes from a lab to a cloud or a neocloud,
//!   from a cloud to a neocloud, from a neocloud to a host or a landlord,
//!   and from anyone to a chipmaker or a power company. Between two of one
//!   role it isn't read (`payer` None).
//!
//! A commitment can appear more than once (each side's filing, each
//! amendment): an edge is a statement, kept with where it's from, and
//! the sums here count each (stated by, counterparty, amount) once.

use chrono::NaiveDate;

/// A party's role in the economy (parties.txt).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role { Lab, Cloud, Neocloud, Host, Landlord, Chips, Power }

/// The parties, from parties.txt: (name, role).
pub fn parties() -> Vec<(&'static str, Role)> {
    include_str!("parties.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| {
        let mut f = l.split('\t');
        let (name, role) = (f.next()?, f.next()?);
        let role = match role { "lab" => Role::Lab, "cloud" => Role::Cloud, "neocloud" => Role::Neocloud, "host" => Role::Host,
                                "landlord" => Role::Landlord, "chips" => Role::Chips, "power" => Role::Power, _ => return None };
        Some((name, role))
    }).collect()
}

/// A party's role, where it's one of them.
pub fn role(name: &str) -> Option<Role> { parties().into_iter().find(|p| p.0 == name).map(|p| p.1) }

/// Which way money goes between two parties, by their roles: Some(true)
/// where `a` pays `b`, Some(false) where `b` pays `a`, None where the roles
/// don't say (two of one role).
pub fn pays(a: Role, b: Role) -> Option<bool> {
    // How far down the chain a role sits: a lab buys from clouds and
    // neoclouds, a cloud from neoclouds, a neocloud from hosts and
    // landlords; chipmakers and power companies sell to all.
    let rank = |r: Role| match r { Role::Lab => 0, Role::Cloud => 1, Role::Neocloud => 2, Role::Host | Role::Landlord => 3, Role::Chips | Role::Power => 4 };
    let (x, y) = (rank(a), rank(b));
    if x == y { None } else { Some(x < y) }
}

/// A commitment as a statement of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    /// Who pays, and who's paid; where the direction isn't read, `payer`
    /// is None and `payee`/`other` are the two parties.
    pub payer: Option<&'static str>,
    pub payee: &'static str,
    pub other: &'static str,
    /// Dollars, the least and the most ("up to": low 0).
    pub low: f64,
    pub high: f64,
    pub what: String,
    /// Whose filing states it: Anthropic, the backlog's company, or the
    /// announcing filer's ticker.
    pub stated_by: &'static str,
    pub stated: NaiveDate,
    pub source: String,
    /// The direction as the statement gives it, not read from roles.
    pub direction_stated: bool,
    /// Said of the future (an announcement's target, not a contract).
    pub forward: bool,
    /// Megawatts, where the commitment is of power (a power purchase
    /// agreement), its dollars unstated (`low`, `high` 0).
    pub mw: f64,
}

/// The party a name in a filing is: the first whose aliases (parties.txt's
/// third column, whole words) it contains ("Open AI Group PBC": OpenAI).
fn party_in(text: &str) -> Option<&'static str> {
    include_str!("parties.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).find_map(|l| {
        let mut f = l.split('\t');
        let (name, _, aliases) = (f.next()?, f.next()?, f.next()?);
        let re = regex::Regex::new(&format!(r"(?:^|[^A-Za-z])(?:{aliases})(?:[^A-Za-z]|$)")).ok()?;
        re.is_match(text).then_some(name)
    })
}

/// Every edge, Anthropic's, the backlogs', the announcements'.
pub fn edges() -> Vec<Edge> {
    let mut out = Vec::new();
    for c in crate::companies::ant::COMMITMENTS {
        let Some(payee) = party_in(c.counterparty) else { continue };
        out.push(Edge {
            payer: Some("Anthropic"), payee, other: "Anthropic", low: c.low * 1e9, high: c.high * 1e9,
            what: format!("{}{}", c.what, if c.in_total { "" } else { " (not in its committed total)" }),
            stated_by: "Anthropic", stated: NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(),
            source: crate::companies::ant::PROSPECTUS.to_string(), direction_stated: true, forward: !c.in_total, mw: 0.0,
        });
    }
    for b in crate::sources::backlog::CUSTOMERS {
        let (Some(payer), Some(payee)) = (party_in(b.customer), party_of_ticker(b.ticker)) else { continue };
        out.push(Edge { payer: Some(payer), payee, other: payer, low: b.usd, high: b.usd, what: format!("in {}'s backlog at {}", b.ticker, b.end),
                        stated_by: payee, stated: b.filed, source: format!("{} {}", b.ticker, b.form), direction_stated: true, forward: false, mw: 0.0 });
    }
    for s in crate::sources::agreements::STATED {
        let (Some(a), Some(b)) = (role(s.filer), role(s.party)) else { continue };
        // A guarantee isn't a payment: no payer.
        let direction = if s.guarantee { None } else { pays(a, b) };
        let (payer, payee, other) = match direction {
            Some(true) => (Some(s.filer), s.party, s.filer),
            Some(false) => (Some(s.party), s.filer, s.party),
            None => (None, s.filer, s.party),
        };
        // An option's value is the most it could come to: low 0.
        out.push(Edge { payer, payee, other, low: if s.option { 0.0 } else { s.usd }, high: s.usd, what: s.said.to_string(), stated_by: s.ticker, stated: s.filed,
                        source: format!("{} 8-K {} ({})", s.ticker, s.accession, s.document), direction_stated: false, forward: s.forward, mw: s.mw });
    }
    // The notes to the statements: a company's commitments by category, to
    // counterparties it doesn't name (audited, all of them at once).
    let (day, rows) = crate::companies::nvda::commitments();
    for (what, to, usd) in rows {
        out.push(Edge { payer: Some("NVIDIA"), payee: to, other: "NVIDIA", low: usd, high: usd, what: what.to_string(), stated_by: "NVDA",
                        stated: day.unwrap_or_default(), source: "NVIDIA 10-Q, Commitments and Contingencies note".into(), direction_stated: true, forward: false, mw: 0.0 });
    }
    let (day, rows) = crate::companies::orcl::commitments();
    for (what, to, usd, guarantee) in rows {
        out.push(Edge { payer: (!guarantee).then_some("Oracle"), payee: to, other: "Oracle", low: usd, high: usd, what: what.to_string(), stated_by: "ORCL",
                        stated: day.unwrap_or_default(), source: "Oracle 10-Q, Leases and Other Commitments note".into(), direction_stated: true, forward: false, mw: 0.0 });
    }
    out
}

/// The party a ticker is.
fn party_of_ticker(ticker: &str) -> Option<&'static str> {
    Some(match ticker { "AMZN" => "Amazon", "MSFT" => "Microsoft", "GOOGL" => "Google", "ORCL" => "Oracle", "META" => "Meta",
                        "CRWV" => "CoreWeave", "NVDA" => "NVIDIA", "AMD" => "AMD", "AVGO" => "Broadcom", "MU" => "Micron",
                        "CEG" => "Constellation", "VST" => "Vistra", "TLN" => "Talen", "GEV" => "GE Vernova", "BE" => "Bloom Energy", "VRT" => "Vertiv", "ETN" => "Eaton", _ => return None })
}

/// What's committed of an edge: its least where it states a range (an
/// option's value counts nothing; Anthropic's "up to" with SpaceXAI, its
/// stated most, as its prospectus counts it in its total).
fn committed(e: &Edge) -> f64 { if e.direction_stated { e.high } else { e.low } }

/// What `payee` is owed, by payer: the most each payer has been stated to
/// commit (a commitment stated again, or amended, counted once at its
/// largest), contracts only (not what's said of the future, nor an
/// option's value), in dollars.
pub fn owed_to(payee: &str) -> Vec<(&'static str, f64)> {
    let mut by: Vec<(&'static str, f64)> = Vec::new();
    for e in edges().into_iter().filter(|e| e.payee == payee && !e.forward && committed(e) > 0.0) {
        let Some(payer) = e.payer else { continue };
        match by.iter_mut().find(|x| x.0 == payer) { Some(x) => x.1 = x.1.max(committed(&e)), None => by.push((payer, committed(&e))) }
    }
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    by
}

/// What `payer` has committed, by payee, likewise.
pub fn owed_by(payer: &str) -> Vec<(&'static str, f64)> {
    let mut by: Vec<(&'static str, f64)> = Vec::new();
    for e in edges().into_iter().filter(|e| e.payer == Some(payer) && !e.forward && committed(e) > 0.0) {
        match by.iter_mut().find(|x| x.0 == e.payee) { Some(x) => x.1 = x.1.max(committed(&e)), None => by.push((e.payee, committed(&e))) }
    }
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    by
}

/// The power `party` has contracted, by counterparty, in megawatts: each
/// counterparty's largest stated power purchase agreement with it, either
/// way (who buys from whom is the roles': a generator sells), contracts
/// only (not what's said of the future, nor an option's).
pub fn power_with(party: &str) -> Vec<(&'static str, f64)> {
    let mut by: Vec<(&'static str, f64)> = Vec::new();
    for e in edges().into_iter().filter(|e| e.mw > 0.0 && !e.forward && (e.payee == party || e.payer == Some(party) || e.other == party)) {
        let other = if e.payee == party { e.payer.unwrap_or(e.other) } else { e.payee };
        if other == party { continue }
        match by.iter_mut().find(|x| x.0 == other) { Some(x) => x.1 = x.1.max(e.mw), None => by.push((other, e.mw)) }
    }
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    by
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The generators' power purchase agreements, as their 8-Ks state them:
    /// Talen's 1,920 MW and Vistra's Beaver Valley 1,900 MW to Amazon,
    /// Vistra's 2,609 MW to Meta.
    #[test]
    fn power_purchase_agreements() {
        let amazon = power_with("Amazon");
        assert!(amazon.iter().any(|x| x.0 == "Talen" && x.1 == 1920.0), "{amazon:?}");
        assert!(amazon.iter().any(|x| x.0 == "Vistra" && x.1 == 1900.0), "{amazon:?}");
        assert!(power_with("Meta").iter().any(|x| x.0 == "Vistra" && x.1 == 2609.0));
    }
    /// Anthropic's commitments as its prospectus states them (Google's
    /// $121.3bn), OpenAI's in Amazon's backlog, and the roles' reading
    /// (Meta pays CoreWeave).
    #[test]
    fn the_graph_reads() {
        let e = edges();
        assert!(e.iter().any(|x| x.payer == Some("Anthropic") && x.payee == "Google" && (x.high - 121.3e9).abs() < 1e6));
        assert!(owed_to("Amazon").iter().any(|x| x.0 == "OpenAI"));
        assert_eq!(pays(Role::Cloud, Role::Neocloud), Some(true));
        assert_eq!(pays(Role::Host, Role::Lab), Some(false));
        assert_eq!(pays(Role::Cloud, Role::Cloud), None);
        assert!(parties().iter().any(|p| p.0 == "TeraWulf" && p.1 == Role::Host));
        // The notes: Oracle's leases not yet commenced ($263bn at 30
        // November 2026), NVIDIA's supply and capacity commitments.
        assert!(owed_by("Oracle").iter().any(|x| x.0 == "Oracle's landlords" && (x.1 - 263e9).abs() < 1e6), "{:?}", owed_by("Oracle"));
        assert!(owed_by("NVIDIA").iter().any(|x| x.0 == "NVIDIA's suppliers" && x.1 > 300e9), "{:?}", owed_by("NVIDIA"));
    }
}
