//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1816739, &P1901482, &P1909120, &P1909308, &P2073544, &P2086133, &P2000969, &P2073547];

pub static P1816739: Person = Person {
    cik: 1816739,
    names: &["Michael Alfred"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2015, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Opendoor Technologies Inc.", issuer_cik: 1801169, ticker: Some("OPEN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 29).unwrap(), relationship: "director" },
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "director" },
        Post { issuer: "Barnes & Noble Education, Inc.", issuer_cik: 1634117, ticker: Some("BNED"), last: chrono::NaiveDate::from_ymd_opt(2020, 6, 26).unwrap(), relationship: "other: See Explanation of Responses" },
    ],
};

pub static P1901482: Person = Person {
    cik: 1901482,
    names: &["Sunita Parasuraman"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2015, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Baldwin Insurance Group, Inc.", issuer_cik: 1781755, ticker: Some("BWIN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), relationship: "director" },
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "director" },
        Post { issuer: "BITGO HOLDINGS, INC.", issuer_cik: 1740604, ticker: Some("BTGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 1, 21).unwrap(), relationship: "director" },
    ],
};

pub static P1909120: Person = Person {
    cik: 1909120,
    names: &["Daniel John Roberts"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 11).unwrap(), desc: "sold 1,000,000 shares at $33.13", source: "https://www.sec.gov/Archives/edgar/data/1878848/000095010325011563/" },
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "director, officer: Co-Chief Executive Officer" },
    ],
};

pub static P1909308: Person = Person {
    cik: 1909308,
    names: &["William Gregory Roberts"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 11).unwrap(), desc: "sold 1,000,000 shares at $33.13", source: "https://www.sec.gov/Archives/edgar/data/1878848/000095010325011561/" },
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "director, officer: Co-Chief Executive Officer" },
    ],
};

pub static P2073544: Person = Person {
    cik: 2073544,
    names: &["David James Bartholomew"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "director" },
    ],
};

pub static P2086133: Person = Person {
    cik: 2086133,
    names: &["Anthony Lewis", "Anthony J Lewis"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: Some(&P2073547) },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};

pub static P2000969: Person = Person {
    cik: 2000969,
    names: &["Christopher Guzowski"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 9, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 16).unwrap(), desc: "sold 11,958 shares at $36.32", source: "https://www.sec.gov/Archives/edgar/data/1878848/000095010326009962/" },
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2025, 9, 16).unwrap(), relationship: "director" },
    ],
};

pub static P2073547: Person = Person {
    cik: 2073547,
    names: &["Belinda Nucifora"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2015, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2015, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "IREN Ltd", issuer_cik: 1878848, ticker: Some("IREN"), last: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};
