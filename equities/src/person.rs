//! A company's people, modeled on lib's daemon::Daemon: an entity carrying
//! its genealogy across time. A person is who the SEC knows by a CIK (the
//! same at every company they serve: their career's thread), with the
//! names they're filed under, their roles at a company (as its insiders'
//! Form 4s show them, first day to last), each role's predecessor (who
//! held it before: the genealogy), and their deeds, each with the filing
//! it rests on (Daemon's Deed's sources). Generated per company from its
//! Form 4s (perl/People.pm, perl/people_rs.pl) as statics, so a
//! predecessor is a reference, as a Daemon's is. Words (what they said)
//! and teachers are for later.

use chrono::NaiveDate;

/// A person, as their filings show them.
#[derive(Debug)]
pub struct Person {
    /// The SEC's identifier for them.
    pub cik: u64,
    /// Their names as filed, the most used first, in reading order.
    pub names: &'static [&'static str],
    pub roles: &'static [Role],
    pub deeds: &'static [Deed],
}

/// A role at the company, from the first Form 4 showing it to the last.
#[derive(Debug)]
pub struct Role {
    /// "CEO", "CFO", "Director", "10% owner", or the title as filed.
    pub title: &'static str,
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Who held it before: of the others with the title, the last to
    /// leave it before this one began. None for a director, or the first.
    pub predecessor: Option<&'static Person>,
}

/// What they did: a Form 4's trades, in a line.
#[derive(Debug)]
pub struct Deed {
    pub date: NaiveDate,
    pub desc: &'static str,
    /// The filing it rests on.
    pub source: &'static str,
}

impl Person {
    pub fn name(&self) -> &'static str { self.names.first().copied().unwrap_or("") }
}

/// A person as a device shows them (Person's references flattened).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PersonView {
    pub cik: u64,
    pub name: String,
    pub other_names: Vec<String>,
    pub roles: Vec<RoleView>,
    pub deeds: Vec<DeedView>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RoleView {
    pub title: String,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub predecessor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DeedView {
    pub date: NaiveDate,
    pub desc: String,
    pub source: String,
}

impl From<&Person> for PersonView {
    fn from(p: &Person) -> Self {
        PersonView {
            cik: p.cik,
            name: p.name().to_string(),
            other_names: p.names.iter().skip(1).map(|n| n.to_string()).collect(),
            roles: p.roles.iter().map(|r| RoleView { title: r.title.into(), from: r.from, to: r.to, predecessor: r.predecessor.map(|q| q.name().to_string()) }).collect(),
            deeds: p.deeds.iter().rev().map(|d| DeedView { date: d.date, desc: d.desc.into(), source: d.source.into() }).collect(),
        }
    }
}

/// A company's people, those in office most recently first (by the last
/// day a Form 4 shows them), each with their deeds newest first; none for
/// a company whose people aren't generated.
#[uniffi::export]
pub fn people(ticker: String) -> Vec<PersonView> {
    let all: &[&Person] = match ticker.to_uppercase().as_str() {
        "NET" => crate::companies::net::people::PEOPLE,
        "OKTA" => crate::companies::okta::people::PEOPLE,
        "NVDA" => crate::companies::nvda::people::PEOPLE,
        _ => return Vec::new(),
    };
    all.iter().map(|p| PersonView::from(*p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every generated company's people: each role's days in order, each
    /// predecessor someone who held the title and left it before.
    #[test]
    fn the_genealogies_hold() {
        for t in ["NET", "OKTA", "NVDA"] {
            let all = people(t.into());
            assert!(all.len() >= 8, "{t}: {}", all.len());
            for p in crate::companies::net::people::PEOPLE.iter().chain(crate::companies::okta::people::PEOPLE).chain(crate::companies::nvda::people::PEOPLE) {
                for r in p.roles {
                    assert!(r.from <= r.to, "{}: {}", p.name(), r.title);
                    if let Some(q) = r.predecessor {
                        let theirs = q.roles.iter().find(|x| x.title == r.title).expect("the predecessor held it");
                        assert!(theirs.to < r.from, "{} after {} as {}", p.name(), q.name(), r.title);
                    }
                }
            }
        }
        // Cloudflare's general counsel before its current one.
        let starzak = people("NET".into()).into_iter().find(|p| p.name.starts_with("Alissa")).unwrap();
        assert_eq!(starzak.roles[0].predecessor.as_deref(), Some("Douglas James Kramer"));
        assert!(people("MSFT".into()).is_empty());
        // A name in its own script is the standard, its romanizations after
        // (perl/people_names.txt): NVIDIA's chief executive.
        let huang = people("NVDA".into()).into_iter().find(|p| p.cik == 1197649).unwrap();
        assert_eq!((huang.name.as_str(), huang.other_names[0].as_str()), ("黃仁勳", "Huáng Rénxūn"));
        assert!(huang.other_names.iter().any(|n| n == "Jen Hsun Huang"), "the filings' name kept");
    }
}
