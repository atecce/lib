//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1568238, &P1593199, &P1201490, &P1218363, &P1224095, &P1242654, &P1354116, &P1453368, &P1498287, &P1632063, &P1652149, &P1689498, &P1790292, &P1798757, &P2058769, &P2058781, &P1311079, &P1224905, &P1565570, &P1754666, &P1183792, &P1902257, &P1330891, &P1595382, &P1215807, &P1791731, &P1316476, &P1225110, &P1323015, &P1548545, &P1227050];

pub static P1568238: Person = Person {
    cik: 1568238,
    names: &["Scott DeBoer", "Scott J Deboer"],
    roles: &[
        Role { title: "EVP, Technology Development", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), predecessor: None },
        Role { title: "EVP, Technology", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 19).unwrap(), predecessor: None },
        Role { title: "EVP, Technology and Products", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 7, 15).unwrap(), predecessor: None },
        Role { title: "CTO", from: chrono::NaiveDate::from_ymd_opt(2024, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 10, 27).unwrap(), predecessor: None },
        Role { title: "Pres. and Chief Tech and Prod Offr", from: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), desc: "exercised options for 7,452 shares; 3,678 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 2, 7).unwrap(), desc: "sold 14,750 shares at $43.28; exercised options for 14,750 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), desc: "exercised options for 51,362 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000116/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 22).unwrap(), desc: "sold 14,486 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000016/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 15).unwrap(), desc: "sold 20,000 shares at $45.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 24).unwrap(), desc: "sold 8,475 shares at $48.00; exercised options for 8,475 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000052/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 11).unwrap(), desc: "sold 20,000 shares at $50.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000065/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 19).unwrap(), desc: "sold 20,000 shares at $55.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000176/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 23).unwrap(), desc: "sold 13,694 shares at $56.00; exercised options for 13,694 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000189/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 29).unwrap(), desc: "sold 10,000 shares at $48.50", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000070/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 30).unwrap(), desc: "sold 10,000 shares at $51.79", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000071/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 12).unwrap(), desc: "sold 13,695 shares at $48.34; exercised options for 13,695 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320004034/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 6).unwrap(), desc: "sold 27,640 shares at $55.00; exercised options for 17,640 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005499/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 16).unwrap(), desc: "sold 25,000 shares at $60.00; exercised options for 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005774/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 30).unwrap(), desc: "sold 12,446 shares at $65.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005963/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 3).unwrap(), desc: "sold 10,000 shares at $70.72", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320006036/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 4).unwrap(), desc: "sold 17,538 shares at $72.00; exercised options for 17,538 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320006126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 5).unwrap(), desc: "sold 25,089 shares; exercised options for 25,089 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002696/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 22).unwrap(), desc: "sold 15,000 shares at $90.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021007874/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 26).unwrap(), desc: "sold 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023000653/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 13).unwrap(), desc: "sold 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023002776/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 22).unwrap(), desc: "sold 20,000 shares at $60.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023003111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 26).unwrap(), desc: "sold 20,000 shares at $70.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023004583/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 1).unwrap(), desc: "sold 20,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 27).unwrap(), desc: "sold 28,228 shares; exercised options for 8,770 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023008577/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), desc: "sold 40,000 shares at $110.31 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003838/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 14).unwrap(), desc: "sold 23,047 shares at $100.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025001365/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "2,313 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003194/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 6).unwrap(), desc: "sold 20,000 shares at $110.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025004700/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 24).unwrap(), desc: "sold 20,000 shares at $125.11 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005090/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "2,293 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156823825000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 27).unwrap(), desc: "sold 82,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156823825000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(), desc: "sold 28,545 shares at $900.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156823826000003/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(), relationship: "officer: Pres. & Chief Tech & Prod Offr" },
    ],
};

pub static P1593199: Person = Person {
    cik: 1593199,
    names: &["Michael Charles Ray"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2024, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 14).unwrap(), predecessor: Some(&P1902257) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 14).unwrap(), desc: "sold 6,525 shares at $100.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025001364/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 14).unwrap(), desc: "sold 6,525 shares at $100.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025002548/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 16).unwrap(), desc: "sold 3,682 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000159319925000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 27).unwrap(), desc: "sold 12,268 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000159319926000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(), desc: "sold 7,601 shares at $2.73 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000159319926000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), desc: "sold 6,288 shares at $5.93; awarded 4,298 shares; 8,989 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000159319926000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 14).unwrap(), desc: "sold 40 shares at $947.29 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000159319926000005/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 14).unwrap(), relationship: "officer: SVP, Chief Legal Officer" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2023, 11, 27).unwrap(), relationship: "officer: EVP, Chief Legal Officer & Sec" },
    ],
};

pub static P1201490: Person = Person {
    cik: 1201490,
    names: &["Michael D Cordano"],
    roles: &[
        Role { title: "EVP, Worldwide Sales", from: chrono::NaiveDate::from_ymd_opt(2025, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 9).unwrap(), desc: "sold 3,407 shares at $420.81", source: "https://www.sec.gov/Archives/edgar/data/723125/000120149026000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(), desc: "sold 3,407 shares at $435.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000120149026000003/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "officer: EVP, Worldwide Sales" },
        Post { issuer: "Prime Impact Acquisition I", issuer_cik: 1819175, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 9, 9).unwrap(), relationship: "officer: Co-Chief Executive Officer" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2020, 2, 12).unwrap(), relationship: "officer: President and COO" },
        Post { issuer: "MAXTOR CORP", issuer_cik: 711039, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2004, 3, 23).unwrap(), relationship: "officer: Exec. VP Wldwide Sales & Mktg" },
    ],
};

pub static P1218363: Person = Person {
    cik: 1218363,
    names: &["Robert Holmes Swan"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2024, 3, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "AUTOMATIC DATA PROCESSING INC", issuer_cik: 8670, ticker: Some("ADP"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "EBAY INC", issuer_cik: 1065088, ticker: Some("EBAY"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 8).unwrap(), relationship: "director" },
        Post { issuer: "INTEL CORP", issuer_cik: 50863, ticker: Some("INTC"), last: chrono::NaiveDate::from_ymd_opt(2021, 2, 1).unwrap(), relationship: "director, officer: CEO" },
        Post { issuer: "APPLIED MATERIALS INC /DE", issuer_cik: 6951, ticker: Some("AMAT"), last: chrono::NaiveDate::from_ymd_opt(2016, 3, 10).unwrap(), relationship: "director" },
        Post { issuer: "PayPal Holdings, Inc.", issuer_cik: 1633917, ticker: Some("PYPL"), last: chrono::NaiveDate::from_ymd_opt(2015, 6, 29).unwrap(), relationship: "director" },
        Post { issuer: "ELECTRONIC DATA SYSTEMS CORP /DE/", issuer_cik: 1007456, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 3, 15).unwrap(), relationship: "officer: EVP CFO" },
    ],
};

pub static P1224095: Person = Person {
    cik: 1224095,
    names: &["Steven J. Gomo", "Steven J Gomo"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 27).unwrap(), desc: "sold 7,000 shares at $125.15", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 19).unwrap(), desc: "sold 5,000 shares at $263.63", source: "https://www.sec.gov/Archives/edgar/data/723125/000122409525000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap(), desc: "sold 2,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000122409526000001/" },
    ],
    career: &[
        Post { issuer: "Nutanix, Inc.", issuer_cik: 1618732, ticker: Some("NTNX"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "Enphase Energy, Inc.", issuer_cik: 1463101, ticker: Some("ENPH"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "NETSUITE INC", issuer_cik: 1117106, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 11, 7).unwrap(), relationship: "director" },
        Post { issuer: "SANDISK CORP", issuer_cik: 1000180, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 5, 12).unwrap(), relationship: "director" },
        Post { issuer: "NetApp, Inc.", issuer_cik: 1002047, ticker: Some("NTAP"), last: chrono::NaiveDate::from_ymd_opt(2011, 6, 1).unwrap(), relationship: "officer: Executive VP, CFO" },
        Post { issuer: "MACROMEDIA INC", issuer_cik: 913949, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2005, 12, 3).unwrap(), relationship: "director" },
    ],
};

pub static P1242654: Person = Person {
    cik: 1242654,
    names: &["Sanjay Mehrotra"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 5, 8).unwrap(), desc: "gave 105,464 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000024/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 8).unwrap(), desc: "gave 40,682 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 8).unwrap(), desc: "gave 203,020 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021003420/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 14).unwrap(), desc: "sold 100,000 shares; exercised options for 100,000 shares; gave 340,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218022000529/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 10).unwrap(), desc: "gave 1,000,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023003527/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 14).unwrap(), desc: "sold 37,000 shares; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006387/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 22).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006565/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 29).unwrap(), desc: "sold 37,000 shares at $56.76; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006649/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 6).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006793/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 12).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006866/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 19).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006982/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 26).unwrap(), desc: "sold 7,000 shares at $3.21; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007056/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 3).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007226/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 10).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007280/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 17).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007400/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 24).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007432/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 31).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007517/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 7).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007614/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 14).unwrap(), desc: "sold 22,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007738/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 21).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007906/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 28).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007985/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 5).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023008209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 12).unwrap(), desc: "sold 134,000 shares; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023008375/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 19).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023008540/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 27).unwrap(), desc: "sold 7,000 shares at $0.25; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023008576/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000309/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 9).unwrap(), desc: "sold 7,000 shares at $5.10; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000444/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000500/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 23).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000598/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 25).unwrap(), desc: "sold 45,000 shares at $90.00; exercised options for 30,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000788/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 30).unwrap(), desc: "sold 7,000 shares at $1.26; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000907/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 6).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024001195/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 13).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024001344/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 21).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024001709/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 27).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024001996/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 5).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024002439/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 8).unwrap(), desc: "sold 52,000 shares at $86.54; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024002624/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 19).unwrap(), desc: "sold 52,000 shares at $98.12; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024002928/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 25).unwrap(), desc: "sold 52,000 shares at $105.59; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 2).unwrap(), desc: "sold 52,000 shares at $112.50; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003309/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 9).unwrap(), desc: "sold 7,000 shares at $0.36; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003394/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 15).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003469/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 23).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003524/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 30).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003743/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 7).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003949/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 14).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 21).unwrap(), desc: "sold 7,000 shares at $0.35; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004347/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 29).unwrap(), desc: "sold 7,000 shares at $0.37; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004549/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 4).unwrap(), desc: "sold 7,000 shares; exercised options for 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004775/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 11).unwrap(), desc: "sold 37,000 shares; exercised options for 37,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024005042/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 18).unwrap(), desc: "sold 34,284 shares at $120.85; exercised options for 34,284 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024005234/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 14).unwrap(), desc: "sold 7,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025001366/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "9,527 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003195/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 6).unwrap(), desc: "sold 7,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025004702/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 16).unwrap(), desc: "sold 7,500 shares at $5.29 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025004955/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "9,527 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 5).unwrap(), desc: "sold 7,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 10).unwrap(), desc: "sold 15,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 15).unwrap(), desc: "sold 7,500 shares at $3.86 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 18).unwrap(), desc: "sold 15,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000009/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "sold 15,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 3).unwrap(), desc: "sold 37,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000013/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 20).unwrap(), desc: "sold 22,500 shares; gave 10,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000016/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 27).unwrap(), desc: "sold 22,500 shares at $3.06; gave 5,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000017/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 29).unwrap(), desc: "sold 22,500 shares; gave 10,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 6).unwrap(), desc: "sold 12,500 shares at $5.16 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265425000019/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(), desc: "sold 40,000 shares at $2.88 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(), desc: "sold 37,439 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000009/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(), desc: "sold 2,561 shares at $30.59 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 26).unwrap(), desc: "sold 28,506 shares at $2.72 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 26).unwrap(), desc: "sold 11,494 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 24).unwrap(), desc: "sold 31,285 shares at $0.03 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000013/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 24).unwrap(), desc: "sold 8,715 shares at $145.97 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 21).unwrap(), desc: "sold 40,000 shares at $23.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000124265426000015/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director, officer: President and CEO" },
        Post { issuer: "CDW Corp", issuer_cik: 1402057, ticker: Some("CDW"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2017, 1, 17).unwrap(), relationship: "director" },
        Post { issuer: "SANDISK CORP", issuer_cik: 1000180, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 5, 12).unwrap(), relationship: "director, officer: President/CEO" },
    ],
};

pub static P1354116: Person = Person {
    cik: 1354116,
    names: &["MaryAnn Wright", "Mary Ann Wright", "Maryann Wright"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "BRUNSWICK CORP", issuer_cik: 14930, ticker: Some("BC"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 30).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "GROUP 1 AUTOMOTIVE INC", issuer_cik: 1031203, ticker: Some("GPI"), last: chrono::NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(), relationship: "director" },
        Post { issuer: "MAXIM INTEGRATED PRODUCTS INC", issuer_cik: 743316, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 8, 26).unwrap(), relationship: "director" },
        Post { issuer: "Delphi Technologies PLC", issuer_cik: 1707092, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 10, 1).unwrap(), relationship: "director" },
        Post { issuer: "COLLINS & AIKMAN CORP", issuer_cik: 846815, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 2, 16).unwrap(), relationship: "officer: EVP Sales & Program Management" },
    ],
};

pub static P1453368: Person = Person {
    cik: 1453368,
    names: &["Lynn A. Dugle", "Lynn A Dugle"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 8, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(), desc: "sold 1,300 shares; gave 700 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000145336826000001/" },
    ],
    career: &[
        Post { issuer: "EOG RESOURCES INC", issuer_cik: 821189, ticker: Some("EOG"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 30).unwrap(), relationship: "director" },
        Post { issuer: "KBR, INC.", issuer_cik: 1357615, ticker: Some("KBR"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "STATE STREET CORP", issuer_cik: 93751, ticker: Some("STT"), last: chrono::NaiveDate::from_ymd_opt(2020, 5, 20).unwrap(), relationship: "director" },
        Post { issuer: "Engility Holdings, Inc.", issuer_cik: 1544229, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 1, 14).unwrap(), relationship: "director, officer: Chairman, President & CEO" },
        Post { issuer: "RAYTHEON CO/", issuer_cik: 1047122, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 2, 13).unwrap(), relationship: "officer: Vice President" },
    ],
};

pub static P1498287: Person = Person {
    cik: 1498287,
    names: &["Mark Murphy", "Mark J. Murphy"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2022, 4, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: Some(&P1330891) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "2,934 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003197/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 18).unwrap(), desc: "14,386 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003229/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "2,777 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000149828725000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 22).unwrap(), desc: "sold 34,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000149828725000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 30).unwrap(), desc: "sold 126,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000149828725000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 24).unwrap(), desc: "70,000 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/723125/000149828725000009/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "officer: EVP & Chief Financial Officer" },
        Post { issuer: "ALBANY INTERNATIONAL CORP /DE/", issuer_cik: 819793, ticker: Some("AIN"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(), relationship: "director" },
        Post { issuer: "Qorvo, Inc.", issuer_cik: 1604778, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "Aptiv PLC", issuer_cik: 1521332, ticker: Some("APTV"), last: chrono::NaiveDate::from_ymd_opt(2016, 2, 29).unwrap(), relationship: "officer: CFO and EVP" },
        Post { issuer: "SUNEDISON, INC.", issuer_cik: 945436, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 4, 25).unwrap(), relationship: "officer: SVP & CFO" },
    ],
};

pub static P1632063: Person = Person {
    cik: 1632063,
    names: &["April S Arnzen"],
    roles: &[
        Role { title: "SVP, Human Resources", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 19).unwrap(), predecessor: None },
        Role { title: "SVP, Chief People Officer", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 1, 30).unwrap(), predecessor: None },
        Role { title: "EVP, Chief People Officer", from: chrono::NaiveDate::from_ymd_opt(2023, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 3, 27).unwrap(), predecessor: None },
        Role { title: "EVP and Chief People Officer", from: chrono::NaiveDate::from_ymd_opt(2024, 4, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), desc: "exercised options for 2,187 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 12, 5).unwrap(), desc: "exercised options for 1,125 shares; 556 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000156/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 12, 22).unwrap(), desc: "sold 27,878 shares; exercised options for 27,878 shares; gave 50 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000167/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 1, 10).unwrap(), desc: "exercised options for 889 shares; 357 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), desc: "exercised options for 29,118 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000117/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 6).unwrap(), desc: "exercised options for 1,125 shares; 521 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000146/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 25).unwrap(), desc: "656 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000015/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 27).unwrap(), desc: "sold 21,182 shares; exercised options for 21,182 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000017/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 15).unwrap(), desc: "sold 4,800 shares at $45.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000042/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 25).unwrap(), desc: "sold 2,400 shares at $48.44", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000053/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 29).unwrap(), desc: "sold 2,491 shares at $45.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000063/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 25).unwrap(), desc: "sold 2,477 shares at $48.47", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000070/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 24).unwrap(), desc: "sold 4,252 shares at $47.22", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 25).unwrap(), desc: "sold 4,534 shares at $46.10", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 23).unwrap(), desc: "sold 4,400 shares at $55.45", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000186/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 24).unwrap(), desc: "sold 4,400 shares at $60.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 25).unwrap(), desc: "sold 4,400 shares at $54.75", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 26).unwrap(), desc: "sold 4,441 shares at $45.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000036/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 4, 27).unwrap(), desc: "sold 2,542 shares at $45.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000038/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 1).unwrap(), desc: "sold 25,739 shares; exercised options for 25,739 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000072/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 16).unwrap(), desc: "sold 11,668 shares at $61.16; exercised options for 11,668 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005772/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 13).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299321000356/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 25).unwrap(), desc: "sold 8,300 shares at $80.95", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002465/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 25).unwrap(), desc: "sold 8,300 shares at $81.57", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004567/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 24).unwrap(), desc: "sold 8,300 shares at $73.32", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021006114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 20).unwrap(), desc: "sold 8,300 shares at $82.09; gave 284 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021007820/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 24).unwrap(), desc: "sold 5,600 shares at $76.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218022002954/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 30).unwrap(), desc: "sold 24,000 shares; gave 350 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023000775/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 13).unwrap(), desc: "sold 3,508 shares at $69.71; exercised options for 3,508 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007347/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 3).unwrap(), desc: "gave 300 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007584/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 27).unwrap(), desc: "sold 4,890 shares at $119.30 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 27).unwrap(), desc: "sold 4,890 shares at $135.86 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024005406/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 26).unwrap(), desc: "sold 4,890 shares at $113.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024006995/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 20).unwrap(), desc: "sold 4,890 shares at $85.21 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024008587/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 25).unwrap(), desc: "sold 15,000 shares at $96.18 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025002782/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "1,602 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003193/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 24).unwrap(), desc: "sold 15,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005089/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "1,587 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206325000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 30).unwrap(), desc: "sold 15,000 shares at $164.04 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206325000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 22).unwrap(), desc: "sold 15,000 shares; gave 110 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206325000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "sold 40,000 shares at $217.79 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206326000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "sold 40,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206326000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), desc: "gave 1,013 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000163206326000005/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "officer: EVP and Chief People Officer" },
    ],
};

pub static P1652149: Person = Person {
    cik: 1652149,
    names: &["Scott R. Allen"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2021, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: Some(&P1791731) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 10).unwrap(), desc: "sold 13,687 shares at $60.80", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023005874/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 19).unwrap(), desc: "exercised options for 269 shares; 122 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007417/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 24).unwrap(), desc: "sold 8,882 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023007433/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 19).unwrap(), desc: "exercised options for 270 shares; 152 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024000562/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 19).unwrap(), desc: "exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003513/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 19).unwrap(), desc: "exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024005832/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 13).unwrap(), desc: "exercised options for 6,613 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024007357/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 19).unwrap(), desc: "exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024007431/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 7).unwrap(), desc: "sold 5,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025000319/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 19).unwrap(), desc: "exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025000440/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "911 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003192/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 19).unwrap(), desc: "exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003228/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "910 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214925000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 19).unwrap(), desc: "exercised options for 270 shares; 138 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214925000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 19).unwrap(), desc: "sold 8,800 shares; exercised options for 269 shares; 137 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214925000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 6).unwrap(), desc: "sold 2,000 shares at $337.50", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214926000001/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(), desc: "exercised options for 269 shares; 1,074 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214926000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 15).unwrap(), desc: "912 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214926000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 15).unwrap(), desc: "912 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214926000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 23).unwrap(), desc: "sold 879 shares at $1000.00", source: "https://www.sec.gov/Archives/edgar/data/723125/000165214926000005/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "officer: CVP, Chief Accounting Officer" },
        Post { issuer: "NetApp, Inc.", issuer_cik: 1002047, ticker: Some("NTAP"), last: chrono::NaiveDate::from_ymd_opt(2020, 9, 15).unwrap(), relationship: "officer: SVP, Chief Accounting Officer" },
        Post { issuer: "RYDER SYSTEM INC", issuer_cik: 85961, ticker: Some("R"), last: chrono::NaiveDate::from_ymd_opt(2016, 2, 10).unwrap(), relationship: "officer: VP and Controller" },
    ],
};

pub static P1689498: Person = Person {
    cik: 1689498,
    names: &["Manish Bhatia", "Manish H Bhatia"],
    roles: &[
        Role { title: "EVP, Global Operations", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), predecessor: None },
        Role { title: "COO", from: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), desc: "34,985 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 13).unwrap(), desc: "sold 50,000 shares at $79.01", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299321000386/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 14).unwrap(), desc: "sold 97,107 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218022000491/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 27).unwrap(), desc: "sold 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023000767/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 6).unwrap(), desc: "sold 53,317 shares; exercised options for 53,317 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003919/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 10).unwrap(), desc: "sold 40,650 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "2,552 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003196/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(), desc: "sold 80,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005267/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "3,310 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000168949825000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "sold 26,623 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000168949826000001/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "officer: President and COO" },
        Post { issuer: "Quantinuum Inc.", issuer_cik: 2110105, ticker: Some("QNT"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 4).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2017, 8, 18).unwrap(), relationship: "officer: EVP Silicon Operations" },
    ],
};

pub static P1790292: Person = Person {
    cik: 1790292,
    names: &["Linnie M. Haynesworth", "Linnie M Haynesworth"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 2, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "AUTOMATIC DATA PROCESSING INC", issuer_cik: 8670, ticker: Some("ADP"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "EASTMAN CHEMICAL CO", issuer_cik: 915389, ticker: Some("EMN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 7).unwrap(), relationship: "director" },
        Post { issuer: "SUNTRUST BANKS INC", issuer_cik: 750556, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 12, 6).unwrap(), relationship: "other: Former Director" },
    ],
};

pub static P1798757: Person = Person {
    cik: 1798757,
    names: &["Alexis Bjorlin"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 6, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 26).unwrap(), desc: "sold 25 shares at $1132.33", source: "https://www.sec.gov/Archives/edgar/data/723125/000179875726000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), desc: "awarded 29 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000179875726000008/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "Digital Realty Trust, Inc.", issuer_cik: 1297996, ticker: Some("DLR"), last: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(), relationship: "director" },
        Post { issuer: "Digital Realty Trust, L.P.", issuer_cik: 1494877, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(), relationship: "director" },
    ],
};

pub static P2058769: Person = Person {
    cik: 2058769,
    names: &["Teyin M Liu"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 5).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 13).unwrap(), desc: "bought 23,200 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000205876926000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(), desc: "awarded 97 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000205876926000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(), desc: "awarded 27 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000205876926000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), desc: "awarded 29 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000205876926000005/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
    ],
};

pub static P2058781: Person = Person {
    cik: 2058781,
    names: &["Anna C Simons"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2025, 3, 5).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "Autodesk, Inc.", issuer_cik: 769397, ticker: Some("ADSK"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 17).unwrap(), relationship: "director" },
    ],
};

pub static P1311079: Person = Person {
    cik: 1311079,
    names: &["Sumit Sadana"],
    roles: &[
        Role { title: "EVP and Chief Business Officer", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 8, 18).unwrap(), predecessor: None },
        Role { title: "EVP, Chief Business Officer", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 70,000 shares; gave 405,960 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021001287/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 19).unwrap(), desc: "sold 31,490 shares at $39.65", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021003680/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 6).unwrap(), desc: "sold 104,280 shares; exercised options for 100,177 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004837/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 1).unwrap(), desc: "sold 49,500 shares at $41.04", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023003838/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 4).unwrap(), desc: "sold 42,667 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006202/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 9).unwrap(), desc: "sold 60,031 shares; exercised options for 14,031 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003999/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 15).unwrap(), desc: "3,410 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003198/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 27).unwrap(), desc: "sold 92,638 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005208/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 15).unwrap(), desc: "3,410 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000131107925000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 3).unwrap(), desc: "gave 4,500 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000131107925000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(), desc: "sold 25,000 shares at $0.86", source: "https://www.sec.gov/Archives/edgar/data/723125/000131107926000001/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 10).unwrap(), desc: "sold 24,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000131107926000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 18).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000131107926000003/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 18).unwrap(), relationship: "officer: EVP and Chief Business Officer" },
        Post { issuer: "SANDISK CORP", issuer_cik: 1000180, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 5, 11).unwrap(), relationship: "officer: EVP, CSO & GM Enterprise" },
        Post { issuer: "FREESCALE SEMICONDUCTOR INC", issuer_cik: 1272547, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 8, 10).unwrap(), relationship: "officer: Sr. VP Strategy & Bus. Develop" },
    ],
};

pub static P1224905: Person = Person {
    cik: 1224905,
    names: &["Richard M. Beyer", "Richard M Beyer"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 9).unwrap(), desc: "sold 4,000 shares at $59.88", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023004051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 25).unwrap(), desc: "sold 5,552 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000122490525000004/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2025, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "MICROSEMI CORP", issuer_cik: 310568, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 5, 29).unwrap(), relationship: "director" },
        Post { issuer: "ANALOG DEVICES INC", issuer_cik: 6281, ticker: Some("ADI"), last: chrono::NaiveDate::from_ymd_opt(2017, 3, 8).unwrap(), relationship: "director" },
        Post { issuer: "Freescale Semiconductor, Ltd.", issuer_cik: 1392522, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2013, 4, 1).unwrap(), relationship: "director" },
        Post { issuer: "FREESCALE SEMICONDUCTOR INC", issuer_cik: 1272547, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 4, 7).unwrap(), relationship: "director, officer: Chairman & CEO" },
        Post { issuer: "CREDENCE SYSTEMS CORP", issuer_cik: 893162, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 1, 2).unwrap(), relationship: "director" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 8, 22).unwrap(), relationship: "director, officer: Chief Executive Officer" },
    ],
};

pub static P1565570: Person = Person {
    cik: 1565570,
    names: &["Mary Pat McCarthy", "Mary Pat Mccarthy"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(), desc: "sold 2,404 shares at $7.76 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025002125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 2).unwrap(), desc: "sold 2,404 shares at $80.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025003629/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "sold 2,404 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218025005326/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 2).unwrap(), desc: "sold 2,404 shares at $115.67 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/723125/000156557025000004/" },
    ],
    career: &[
        Post { issuer: "Palo Alto Networks Inc", issuer_cik: 1327567, ticker: Some("PANW"), last: chrono::NaiveDate::from_ymd_opt(2025, 12, 9).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2025, 10, 13).unwrap(), relationship: "director" },
    ],
};

pub static P1754666: Person = Person {
    cik: 1754666,
    names: &["Michael W Bokan"],
    roles: &[
        Role { title: "SVP, Worldwide Sales", from: chrono::NaiveDate::from_ymd_opt(2018, 10, 14).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(), predecessor: Some(&P1548545) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 14).unwrap(), desc: "exercised options for 5,775 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 19).unwrap(), desc: "exercised options for 8,831 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000123/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 24).unwrap(), desc: "exercised options for 2,842 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 19).unwrap(), desc: "sold 20,488 shares; exercised options for 20,488 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 1).unwrap(), desc: "sold 427 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000057/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 11).unwrap(), desc: "sold 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218022000464/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "sold 16,600 shares; exercised options for 16,600 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218022006202/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 10).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023003526/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 27).unwrap(), desc: "sold 45,456 shares; exercised options for 20,456 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006046/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "sold 17,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023006423/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 30).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024003744/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 14).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024004115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 21).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218024007438/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(), relationship: "officer: SVP, Worldwide Sales" },
    ],
};

pub static P1183792: Person = Person {
    cik: 1183792,
    names: &["Robert E Switz"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 10, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Marvell Technology, Inc.", issuer_cik: 1835632, ticker: Some("MRVL"), last: chrono::NaiveDate::from_ymd_opt(2025, 6, 13).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2024, 10, 13).unwrap(), relationship: "director" },
        Post { issuer: "MARVELL TECHNOLOGY GROUP LTD", issuer_cik: 1058057, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 4, 20).unwrap(), relationship: "director" },
        Post { issuer: "Gigamon Inc.", issuer_cik: 1484504, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 12, 27).unwrap(), relationship: "director" },
        Post { issuer: "BROADCOM CORP", issuer_cik: 1054374, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "CYAN INC", issuer_cik: 1391636, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 8, 3).unwrap(), relationship: "director" },
        Post { issuer: "PULSE ELECTRONICS CORP", issuer_cik: 96763, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 6, 13).unwrap(), relationship: "director" },
        Post { issuer: "GT Advanced Technologies Inc.", issuer_cik: 1394954, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 6, 3).unwrap(), relationship: "director" },
        Post { issuer: "LEAP WIRELESS INTERNATIONAL INC", issuer_cik: 1065049, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 3, 13).unwrap(), relationship: "director" },
        Post { issuer: "ADC TELECOMMUNICATIONS INC", issuer_cik: 61478, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 12, 8).unwrap(), relationship: "director, officer: President & CEO" },
    ],
};

pub static P1902257: Person = Person {
    cik: 1902257,
    names: &["Robert P Beard"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2022, 1, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 4, 15).unwrap(), predecessor: Some(&P1595382) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 23).unwrap(), desc: "sold 3,000 shares at $61.25", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218023000578/" },
    ],
    career: &[
        Post { issuer: "COHERENT CORP.", issuer_cik: 820318, ticker: Some("COHR"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(), relationship: "officer: Chief Strategy & Legal Officer" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2023, 4, 15).unwrap(), relationship: "officer: SVP, General Counsel&Secretary" },
    ],
};

pub static P1330891: Person = Person {
    cik: 1330891,
    names: &["David Zinsner"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2018, 2, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 10, 16).unwrap(), predecessor: Some(&P1227050) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), desc: "gave 4,341 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005063/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "sold 9,051 shares at $72.17; exercised options for 9,051 shares; gave 66,340 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320006533/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299321000439/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021001284/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 19).unwrap(), desc: "4,368 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021001406/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002293/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002850/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 17).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares; gave 15,298 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021003608/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004324/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004968/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021005428/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 15).unwrap(), desc: "sold 8,050 shares; exercised options for 8,050 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021005963/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 13).unwrap(), desc: "gave 4,349 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021006482/" },
    ],
    career: &[
        Post { issuer: "Albertsons Companies, Inc.", issuer_cik: 1646972, ticker: Some("ACI"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), relationship: "director" },
        Post { issuer: "INTEL CORP", issuer_cik: 50863, ticker: Some("INTC"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(), relationship: "officer: EVP, CFO" },
        Post { issuer: "Mobileye Global Inc.", issuer_cik: 1910139, ticker: Some("MBLY"), last: chrono::NaiveDate::from_ymd_opt(2025, 8, 25).unwrap(), relationship: "director" },
        Post { issuer: "Credo Technology Group Holding Ltd", issuer_cik: 1807794, ticker: Some("CRDO"), last: chrono::NaiveDate::from_ymd_opt(2024, 12, 18).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2021, 10, 16).unwrap(), relationship: "officer: EVP & Chief Financial Officer" },
        Post { issuer: "ANALOG DEVICES INC", issuer_cik: 6281, ticker: Some("ADI"), last: chrono::NaiveDate::from_ymd_opt(2017, 3, 17).unwrap(), relationship: "officer: SVP, Finance & CFO" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 11, 14).unwrap(), relationship: "officer: SVP & CFO" },
    ],
};

pub static P1595382: Person = Person {
    cik: 1595382,
    names: &["Joel L Poppen"],
    roles: &[
        Role { title: "SVP Legal Affairs Gen Counsel", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), predecessor: None },
        Role { title: "SVP, Legal Affairs, General", from: chrono::NaiveDate::from_ymd_opt(2017, 11, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 1, 7).unwrap(), predecessor: None },
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), desc: "exercised options for 6,804 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 11, 19).unwrap(), desc: "exercised options for 3,369 shares; 1,663 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), desc: "exercised options for 46,734 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000118/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 12).unwrap(), desc: "exercised options for 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 4, 15).unwrap(), desc: "sold 20,210 shares; exercised options for 20,210 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 1).unwrap(), desc: "sold 654 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000056/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 7).unwrap(), desc: "sold 20,000 shares at $56.97; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312520000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 9).unwrap(), desc: "sold 30,900 shares; exercised options for 30,900 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320005497/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 11).unwrap(), desc: "sold 4,985 shares at $1.60; exercised options for 4,985 shares; gave 2,740 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299321000350/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 11).unwrap(), desc: "sold 4,984 shares; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021001168/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 46,554 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021001286/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 11).unwrap(), desc: "sold 4,984 shares; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002238/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 12).unwrap(), desc: "sold 4,984 shares; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021002798/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 11).unwrap(), desc: "sold 4,984 shares at $1.54; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021003440/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 11).unwrap(), desc: "sold 4,984 shares; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004252/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 12).unwrap(), desc: "sold 4,984 shares at $78.76; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021004912/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 11).unwrap(), desc: "sold 4,984 shares at $76.00; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021005304/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 13).unwrap(), desc: "sold 4,984 shares at $74.39; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021005952/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 11).unwrap(), desc: "sold 4,984 shares; exercised options for 4,984 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000156218021006416/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2021, 10, 16).unwrap(), relationship: "officer: SVP, General Counsel&Secretary" },
    ],
};

pub static P1215807: Person = Person {
    cik: 1215807,
    names: &["Robert L Bailey"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), relationship: "director" },
        Post { issuer: "ENTROPIC COMMUNICATIONS INC", issuer_cik: 1227930, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 4, 30).unwrap(), relationship: "director" },
        Post { issuer: "PMC SIERRA INC", issuer_cik: 767920, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 5, 4).unwrap(), relationship: "director" },
        Post { issuer: "CRYSTAL DECISIONS INC", issuer_cik: 1126499, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2003, 12, 11).unwrap(), relationship: "director" },
    ],
};

pub static P1791731: Person = Person {
    cik: 1791731,
    names: &["Paul Marosvari"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2019, 12, 6).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 3).unwrap(), desc: "sold 308 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000106299320003715/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2020, 10, 16).unwrap(), relationship: "officer: VP, Chief Accounting Officer" },
    ],
};

pub static P1316476: Person = Person {
    cik: 1316476,
    names: &["Patrick J Byrne"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), desc: "sold 14,360 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 10).unwrap(), desc: "sold 23,264 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312519000080/" },
    ],
    career: &[
        Post { issuer: "GXO Logistics, Inc.", issuer_cik: 1852244, ticker: Some("GXO"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 20).unwrap(), relationship: "director" },
        Post { issuer: "VERRA MOBILITY Corp", issuer_cik: 1682745, ticker: Some("VRRM"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 18).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(), relationship: "director" },
        Post { issuer: "Fortive Corp", issuer_cik: 1659166, ticker: Some("FTV"), last: chrono::NaiveDate::from_ymd_opt(2019, 3, 29).unwrap(), relationship: "officer: Senior Vice President" },
        Post { issuer: "FLOW INTERNATIONAL CORP", issuer_cik: 713002, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 1, 31).unwrap(), relationship: "director" },
        Post { issuer: "Intermec, Inc.", issuer_cik: 1044590, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 4, 2).unwrap(), relationship: "director, officer: CEO" },
        Post { issuer: "AGILENT TECHNOLOGIES, INC.", issuer_cik: 1090872, ticker: Some("A"), last: chrono::NaiveDate::from_ymd_opt(2006, 11, 15).unwrap(), relationship: "officer: Senior Vice President" },
    ],
};

pub static P1225110: Person = Person {
    cik: 1225110,
    names: &["Mercedes Johnson"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 2).unwrap(), desc: "sold 25,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000040/" },
    ],
    career: &[
        Post { issuer: "TERADYNE, INC", issuer_cik: 97210, ticker: Some("TER"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(), relationship: "director" },
        Post { issuer: "SYNOPSYS INC", issuer_cik: 883241, ticker: Some("SNPS"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 16).unwrap(), relationship: "director" },
        Post { issuer: "ANALOG DEVICES INC", issuer_cik: 6281, ticker: Some("ADI"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 11).unwrap(), relationship: "director" },
        Post { issuer: "MAXIM INTEGRATED PRODUCTS INC", issuer_cik: 743316, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 8, 26).unwrap(), relationship: "director" },
        Post { issuer: "JUNIPER NETWORKS INC", issuer_cik: 1043604, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), relationship: "director" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director" },
        Post { issuer: "STORAGE TECHNOLOGY CORP", issuer_cik: 94673, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2005, 8, 31).unwrap(), relationship: "director" },
        Post { issuer: "LAM RESEARCH CORP", issuer_cik: 707549, ticker: Some("LRCX"), last: chrono::NaiveDate::from_ymd_opt(2003, 11, 12).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};

pub static P1323015: Person = Person {
    cik: 1323015,
    names: &["Lawrence N Mondry"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 2, 14).unwrap(), desc: "sold 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000019/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2018, 10, 16).unwrap(), relationship: "director" },
        Post { issuer: "CSK AUTO CORP", issuer_cik: 1051848, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 7, 11).unwrap(), relationship: "officer: President and CEO" },
    ],
};

pub static P1548545: Person = Person {
    cik: 1548545,
    names: &["Steven L. Thorsen Jr"],
    roles: &[
        Role { title: "SVP, Worldwide Sales", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 7, 20).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), desc: "exercised options for 7,452 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312517000137/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2017, 12, 28).unwrap(), desc: "sold 60,921 shares; exercised options for 40,175 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 5, 8).unwrap(), desc: "sold 28,089 shares; exercised options for 28,089 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000047/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 7, 20).unwrap(), desc: "sold 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/723125/000072312518000079/" },
    ],
    career: &[
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2018, 7, 20).unwrap(), relationship: "officer: SVP, WORLDWIDE SALES" },
    ],
};

pub static P1227050: Person = Person {
    cik: 1227050,
    names: &["Ernest E Maddock"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "AVNET INC", issuer_cik: 8858, ticker: Some("AVT"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(), relationship: "director" },
        Post { issuer: "TERADYNE, INC", issuer_cik: 97210, ticker: Some("TER"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(), relationship: "director" },
        Post { issuer: "Colonnade Acquisition Corp.", issuer_cik: 1816581, ticker: Some("OUST"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 17).unwrap(), relationship: "director" },
        Post { issuer: "Velodyne Lidar, Inc.", issuer_cik: 1745317, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2023, 2, 10).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2017, 10, 24).unwrap(), relationship: "officer: SVP & Chief Financial Officer" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director" },
        Post { issuer: "Riverbed Technology, Inc.", issuer_cik: 1357326, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 4, 24).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "LAM RESEARCH CORP", issuer_cik: 707549, ticker: Some("LRCX"), last: chrono::NaiveDate::from_ymd_opt(2013, 3, 4).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};
