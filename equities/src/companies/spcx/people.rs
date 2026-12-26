//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1494730, &P1413147, &P1495158, &P1768956];

pub static P1494730: Person = Person {
    cik: 1494730,
    names: &["Elon Musk"],
    roles: &[
        Role { title: "10% owner", from: chrono::NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), predecessor: None },
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(), desc: "315,926,250 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1181412/000162828026044069/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), desc: "gave 10,000,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1181412/000110465926139807/" },
    ],
    career: &[
        Post { issuer: "SPACE EXPLORATION TECHNOLOGIES CORP", issuer_cik: 1181412, ticker: Some("SPCX"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), relationship: "director, 10 percent owner, officer: CEO, CTO & Chairman" },
        Post { issuer: "Tesla, Inc.", issuer_cik: 1318605, ticker: Some("TSLA"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 16).unwrap(), relationship: "director, 10 percent owner, officer: CEO" },
        Post { issuer: "Endeavor Group Holdings, Inc.", issuer_cik: 1766363, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 6, 13).unwrap(), relationship: "director" },
        Post { issuer: "SOLARCITY CORP", issuer_cik: 1408356, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 11, 21).unwrap(), relationship: "director, 10 percent owner" },
    ],
};

pub static P1413147: Person = Person {
    cik: 1413147,
    names: &["Bret W Johnsen"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), desc: "gave 7,401 shares", source: "https://www.sec.gov/Archives/edgar/data/1181412/000110465926136663/" },
    ],
    career: &[
        Post { issuer: "SPACE EXPLORATION TECHNOLOGIES CORP", issuer_cik: 1181412, ticker: Some("SPCX"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "BROADCOM CORP", issuer_cik: 1054374, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 5, 9).unwrap(), relationship: "officer: VP & Corporate Controller" },
    ],
};

pub static P1495158: Person = Person {
    cik: 1495158,
    names: &["Antonio J. Gracias"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 9, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 9, 11).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 11).unwrap(), desc: "42,790,223 shares (code J) (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1181412/000121390026100186/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 11).unwrap(), desc: "42,790,223 shares (code J) (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1181412/000121390026105393/" },
    ],
    career: &[
        Post { issuer: "SPACE EXPLORATION TECHNOLOGIES CORP", issuer_cik: 1181412, ticker: Some("SPCX"), last: chrono::NaiveDate::from_ymd_opt(2026, 9, 11).unwrap(), relationship: "director" },
        Post { issuer: "BITGO HOLDINGS, INC.", issuer_cik: 1740604, ticker: Some("BTGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 1, 23).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "Harmony Biosciences Holdings, Inc.", issuer_cik: 1802665, ticker: Some("HRMY"), last: chrono::NaiveDate::from_ymd_opt(2025, 8, 28).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Tesla, Inc.", issuer_cik: 1318605, ticker: Some("TSLA"), last: chrono::NaiveDate::from_ymd_opt(2021, 2, 8).unwrap(), relationship: "director" },
        Post { issuer: "TELOS CORP", issuer_cik: 320121, ticker: Some("TLS"), last: chrono::NaiveDate::from_ymd_opt(2020, 10, 6).unwrap(), relationship: "10 percent owner, other: Member of 10% Group" },
        Post { issuer: "SOLARCITY CORP", issuer_cik: 1408356, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 11, 21).unwrap(), relationship: "director" },
    ],
};

pub static P1768956: Person = Person {
    cik: 1768956,
    names: &["Gwynne Shotwell"],
    roles: &[
        Role { title: "COO", from: chrono::NaiveDate::from_ymd_opt(2026, 4, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 18).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 4, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 18).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 18).unwrap(), desc: "sold 342,170 shares; exercised options for 555,480 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1181412/000162828026063378/" },
    ],
    career: &[
        Post { issuer: "Polaris Inc.", issuer_cik: 931015, ticker: Some("PII"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), relationship: "director" },
        Post { issuer: "SPACE EXPLORATION TECHNOLOGIES CORP", issuer_cik: 1181412, ticker: Some("SPCX"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 11).unwrap(), relationship: "director, officer: President and COO" },
    ],
};
