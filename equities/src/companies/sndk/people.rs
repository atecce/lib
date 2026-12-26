//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1342570, &P1713941, &P1816289, &P2058338, &P2059630, &P2060144, &P1338515, &P1558880, &P1600370, &P1645425, &P1867852, &P2057171, &P1232826, &P1336514];

pub static P1342570: Person = Person {
    cik: 1342570,
    names: &["Thomas Caulfield"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 28).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 3).unwrap(), desc: "gave 29,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 12).unwrap(), desc: "gave 9,666 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000031/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(), relationship: "director" },
        Post { issuer: "USA Rare Earth, Inc.", issuer_cik: 1970622, ticker: Some("USAR"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), relationship: "director" },
        Post { issuer: "GLOBALFOUNDRIES Inc.", issuer_cik: 1709048, ticker: Some("GFS"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2024, 11, 20).unwrap(), relationship: "director" },
        Post { issuer: "PDF SOLUTIONS INC", issuer_cik: 1120914, ticker: Some("PDFS"), last: chrono::NaiveDate::from_ymd_opt(2013, 9, 11).unwrap(), relationship: "director" },
        Post { issuer: "NOVELLUS SYSTEMS INC", issuer_cik: 836106, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2009, 6, 2).unwrap(), relationship: "officer: EVP/Sales, Mkt, & Cust Serv" },
    ],
};

pub static P1713941: Person = Person {
    cik: 1713941,
    names: &["David V. Goeckeler", "David Goeckeler"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 14).unwrap(), desc: "sold 33,838 shares at $146.03 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000032/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 17).unwrap(), desc: "sold 33,841 shares at $7.74 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000041/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), relationship: "director, officer: CEO & Chairman" },
        Post { issuer: "AUTOMATIC DATA PROCESSING INC", issuer_cik: 8670, ticker: Some("ADP"), last: chrono::NaiveDate::from_ymd_opt(2025, 11, 12).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2024, 11, 27).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "CISCO SYSTEMS, INC.", issuer_cik: 858877, ticker: Some("CSCO"), last: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), relationship: "officer: EVP, Networking and Security" },
    ],
};

pub static P1816289: Person = Person {
    cik: 1816289,
    names: &["Luis Felipe Visoso"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(), desc: "sold 1,000 shares at $1568.83 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000033/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), relationship: "officer: EVP & CFO" },
        Post { issuer: "JFrog Ltd", issuer_cik: 1800667, ticker: Some("FROG"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 21).unwrap(), relationship: "director" },
        Post { issuer: "Unity Software Inc.", issuer_cik: 1810806, ticker: Some("U"), last: chrono::NaiveDate::from_ymd_opt(2024, 5, 28).unwrap(), relationship: "officer: EVP and CFO" },
        Post { issuer: "SPLUNK INC", issuer_cik: 1353283, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 3, 18).unwrap(), relationship: "director" },
        Post { issuer: "Palo Alto Networks Inc", issuer_cik: 1327567, ticker: Some("PANW"), last: chrono::NaiveDate::from_ymd_opt(2020, 12, 5).unwrap(), relationship: "officer: EVP, Chief Financial Officer" },
    ],
};

pub static P2058338: Person = Person {
    cik: 2058338,
    names: &["Michael Pokorny"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2025, 5, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 12).unwrap(), desc: "sold 2,446 shares at $1426.18", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000032/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 20).unwrap(), desc: "sold 26,016 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000059/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), relationship: "officer: VP, Chief Accounting Officer" },
    ],
};

pub static P2059630: Person = Person {
    cik: 2059630,
    names: &["Alper Ilkbahar"],
    roles: &[
        Role { title: "CTO", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 12).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(), desc: "sold 2,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000048/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 3).unwrap(), desc: "sold 4,712 shares at $104.48 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000028/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 3).unwrap(), desc: "sold 400 shares at $156.44 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000029/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 21).unwrap(), desc: "sold 1,968 shares at $98.01 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000055/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 25).unwrap(), desc: "sold 2,664 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000063/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), relationship: "officer: EVP & Chief Technology Officer" },
    ],
};

pub static P2060144: Person = Person {
    cik: 2060144,
    names: &["Bernard Shek"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 3).unwrap(), desc: "sold 600 shares at $1736.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000052/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "sold 600 shares at $2088.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000056/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 3).unwrap(), desc: "sold 600 shares at $1162.16 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000058/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "sold 600 shares at $1525.60 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000074/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 3).unwrap(), desc: "sold 2,308 shares at $1767.33 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "sold 600 shares at $1734.94 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(), desc: "sold 600 shares at $1158.26 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000049/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), relationship: "officer: Chief Legal Officer and Secty." },
    ],
};

pub static P1338515: Person = Person {
    cik: 1338515,
    names: &["Necip Sayiner"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 3).unwrap(), desc: "sold 1,271 shares at $195.14", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264825000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 8).unwrap(), desc: "sold 579 shares at $1503.11", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324926000028/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "AXCELIS TECHNOLOGIES INC", issuer_cik: 1113232, ticker: Some("ACLS"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 3).unwrap(), relationship: "director" },
        Post { issuer: "RAMBUS INC", issuer_cik: 917273, ticker: Some("RMBS"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 3).unwrap(), relationship: "director" },
        Post { issuer: "TERADYNE, INC", issuer_cik: 97210, ticker: Some("TER"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 8).unwrap(), relationship: "director" },
        Post { issuer: "POWER INTEGRATIONS INC", issuer_cik: 833640, ticker: Some("POWI"), last: chrono::NaiveDate::from_ymd_opt(2023, 5, 26).unwrap(), relationship: "director" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director, officer: President and CEO" },
    ],
};

pub static P1558880: Person = Person {
    cik: 1558880,
    names: &["Devinder Kumar"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "CIENA CORP", issuer_cik: 936395, ticker: Some("CIEN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2023, 3, 16).unwrap(), relationship: "officer: EVP" },
    ],
};

pub static P1600370: Person = Person {
    cik: 1600370,
    names: &["Ellyn J. Shook", "Ellyn Shook"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "Baldwin Insurance Group, Inc.", issuer_cik: 1781755, ticker: Some("BWIN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), relationship: "director" },
        Post { issuer: "Accenture plc", issuer_cik: 1467373, ticker: Some("ACN"), last: chrono::NaiveDate::from_ymd_opt(2024, 8, 15).unwrap(), relationship: "officer: Chief Leadership & HR Officer" },
        Post { issuer: "ACCENTURE SCA", issuer_cik: 1143908, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 3, 1).unwrap(), relationship: "other: See Footnote 1 below." },
    ],
};

pub static P1645425: Person = Person {
    cik: 1645425,
    names: &["Alexander Bradley", "Alexander R. Bradley"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 12, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "FIRST SOLAR, INC.", issuer_cik: 1274494, ticker: Some("FSLR"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 4).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "8point3 Energy Partners LP", issuer_cik: 1635581, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 6, 18).unwrap(), relationship: "officer: Vice President of Operations" },
    ],
};

pub static P1867852: Person = Person {
    cik: 1867852,
    names: &["Miyuki Suzuki"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 28).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 25).unwrap(), desc: "sold 3,500 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000124264826000010/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "MITSUBISHI UFJ FINANCIAL GROUP INC", issuer_cik: 67088, ticker: Some("MUFG"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 18).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2024, 11, 20).unwrap(), relationship: "director" },
    ],
};

pub static P2057171: Person = Person {
    cik: 2057171,
    names: &["Richard B. Cassidy II"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "MICROCHIP TECHNOLOGY INC", issuer_cik: 827054, ticker: Some("MCHP"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 17).unwrap(), relationship: "director" },
    ],
};

pub static P1232826: Person = Person {
    cik: 1232826,
    names: &["Matthew E. Massengill", "Matthew E Massengill"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 20).unwrap(), relationship: "director" },
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), relationship: "director" },
        Post { issuer: "MICROSEMI CORP", issuer_cik: 310568, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 5, 29).unwrap(), relationship: "director" },
        Post { issuer: "GT Advanced Technologies Inc.", issuer_cik: 1394954, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 6, 3).unwrap(), relationship: "director" },
        Post { issuer: "CONEXANT SYSTEMS INC", issuer_cik: 1069353, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 4, 19).unwrap(), relationship: "director" },
        Post { issuer: "VIEWSONIC CORP", issuer_cik: 1068806, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 5, 11).unwrap(), relationship: "director" },
    ],
};

pub static P1336514: Person = Person {
    cik: 1336514,
    names: &["Kimberly E. Alexy", "Kimberly Alexy"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), desc: "awarded 8,574 shares", source: "https://www.sec.gov/Archives/edgar/data/2023554/000136324925000008/" },
    ],
    career: &[
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(), relationship: "director" },
        Post { issuer: "Netskope Inc", issuer_cik: 2063196, ticker: Some("NTSK"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(), relationship: "director" },
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), relationship: "director" },
        Post { issuer: "Five9, Inc.", issuer_cik: 1288847, ticker: Some("FIVN"), last: chrono::NaiveDate::from_ymd_opt(2023, 2, 2).unwrap(), relationship: "director" },
        Post { issuer: "Alteryx, Inc.", issuer_cik: 1689923, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "MICROSEMI CORP", issuer_cik: 310568, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 5, 29).unwrap(), relationship: "director" },
        Post { issuer: "SMART Modular Technologies (WWH), Inc.", issuer_cik: 1326973, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 8, 26).unwrap(), relationship: "director" },
        Post { issuer: "SOUTHWEST WATER CO", issuer_cik: 92472, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 9, 13).unwrap(), relationship: "director" },
        Post { issuer: "DOT HILL SYSTEMS CORP", issuer_cik: 1042783, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2009, 6, 15).unwrap(), relationship: "director" },
        Post { issuer: "MAXTOR CORP", issuer_cik: 711039, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 5, 19).unwrap(), relationship: "director" },
    ],
};
