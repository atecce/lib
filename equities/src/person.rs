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
    /// Their career across companies: every one they've filed as an
    /// insider of (the SEC's ownership page for their CIK), the latest
    /// first, this one too.
    pub career: &'static [Post],
}

/// A company a person has been an insider of.
#[derive(Debug)]
pub struct Post {
    pub issuer: &'static str,
    pub issuer_cik: u64,
    /// Its ticker, where the SEC's list of listed companies has it (a
    /// company since delisted or acquired has none).
    pub ticker: Option<&'static str>,
    /// The latest day of their reports as its insider.
    pub last: NaiveDate,
    /// "director", "officer: President and CEO", "10 percent owner".
    pub relationship: &'static str,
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

/// A person as a device shows them (Person's references flattened), and
/// as iCloud's public database keeps them (JSON).
#[derive(Clone, Debug, PartialEq, uniffi::Record, serde::Serialize, serde::Deserialize)]
pub struct PersonView {
    pub cik: u64,
    pub name: String,
    pub other_names: Vec<String>,
    pub roles: Vec<RoleView>,
    pub deeds: Vec<DeedView>,
    #[serde(default)]
    pub career: Vec<PostView>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record, serde::Serialize, serde::Deserialize)]
pub struct RoleView {
    pub title: String,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub predecessor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record, serde::Serialize, serde::Deserialize)]
pub struct DeedView {
    pub date: NaiveDate,
    pub desc: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record, serde::Serialize, serde::Deserialize)]
pub struct PostView {
    pub issuer: String,
    pub issuer_cik: u64,
    pub ticker: Option<String>,
    pub last: NaiveDate,
    pub relationship: String,
}

impl From<&Person> for PersonView {
    fn from(p: &Person) -> Self {
        PersonView {
            cik: p.cik,
            name: p.name().to_string(),
            other_names: p.names.iter().skip(1).map(|n| n.to_string()).collect(),
            roles: p.roles.iter().map(|r| RoleView { title: r.title.into(), from: r.from, to: r.to, predecessor: r.predecessor.map(|q| q.name().to_string()) }).collect(),
            deeds: p.deeds.iter().rev().map(|d| DeedView { date: d.date, desc: d.desc.into(), source: d.source.into() }).collect(),
            career: p.career.iter().map(|c| PostView { issuer: c.issuer.into(), issuer_cik: c.issuer_cik, ticker: c.ticker.map(String::from),
                                                         last: c.last, relationship: c.relationship.into() }).collect(),
        }
    }
}

/// A company's people as JSON: iCloud's public database's copy (open data,
/// from its filings), the record every device reads.
#[uniffi::export]
pub fn people_json(ticker: String) -> String {
    serde_json::to_string(&people(ticker)).unwrap_or_else(|_| "[]".into())
}

/// People from iCloud's copy (people_json's); none if it doesn't read.
#[uniffi::export]
pub fn people_from_json(json: String) -> Vec<PersonView> {
    serde_json::from_str(&json).unwrap_or_default()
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
        "HOOD" => crate::companies::hood::people::PEOPLE,
        "MU" => crate::companies::mu::people::PEOPLE,
        "SNDK" => crate::companies::sndk::people::PEOPLE,
        "AVGO" => crate::companies::avgo::people::PEOPLE,
        "AMD" => crate::companies::amd::people::PEOPLE,
        "CRWV" => crate::companies::crwv::people::PEOPLE,
        "INTU" => crate::companies::intu::people::PEOPLE,
        "IREN" => crate::companies::iren::people::PEOPLE,
        "TWLO" => crate::companies::twlo::people::PEOPLE,
        "CRWD" => crate::companies::crwd::people::PEOPLE,
        "SPCX" => crate::companies::spcx::people::PEOPLE,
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
        // A career across companies: Cloudflare's CFO, at Symantec (Gen
        // Digital now) before.
        let seifert = people("NET".into()).into_iter().find(|p| p.name == "Thomas J Seifert" || p.other_names.iter().any(|n| n == "Thomas J Seifert")).unwrap();
        // The name in reading order from the proxy first, the filings' kept.
        assert_eq!(seifert.name, "Thomas Seifert");
        assert!(seifert.career.iter().any(|c| c.ticker.as_deref() == Some("GEN")), "{:?}", seifert.career);
        assert!(seifert.career.iter().any(|c| c.ticker.as_deref() == Some("NET")));
        // iCloud's copy reads back the same.
        assert_eq!(people_from_json(people_json("NET".into())), people("NET".into()));
    }
}
