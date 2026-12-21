//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1053466, &P1228718, &P1233164, &P1284038, &P1759316, &P1867852, &P1897137, &P1971759, &P2018024, &P1965469, &P1737610, &P1658462, &P1506450, &P1219068, &P1665930, &P1184753, &P1899892, &P1779922, &P1665730, &P1386396, &P1771410];

pub static P1053466: Person = Person {
    cik: 1053466,
    names: &["Deval Patrick", "Deval L Patrick"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 16).unwrap(), desc: "awarded 318 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000159/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Toast, Inc.", issuer_cik: 1650164, ticker: Some("TOST"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 12).unwrap(), relationship: "director" },
        Post { issuer: "Cerevel Therapeutics Holdings, Inc.", issuer_cik: 1805387, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), relationship: "director" },
        Post { issuer: "GreenLight Biosciences Holdings, PBC", issuer_cik: 1822691, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2023, 7, 24).unwrap(), relationship: "other: See Remarks" },
        Post { issuer: "American Well Corp", issuer_cik: 1393584, ticker: Some("AMWL"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 22).unwrap(), relationship: "director" },
        Post { issuer: "Global Blood Therapeutics, Inc.", issuer_cik: 1629137, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 10, 5).unwrap(), relationship: "director" },
        Post { issuer: "SpringWorks Therapeutics, Inc.", issuer_cik: 1773427, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 9, 12).unwrap(), relationship: "director" },
        Post { issuer: "REEBOK INTERNATIONAL LTD", issuer_cik: 770949, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2005, 3, 31).unwrap(), relationship: "director" },
        Post { issuer: "COCA COLA CO", issuer_cik: 21344, ticker: Some("KO"), last: chrono::NaiveDate::from_ymd_opt(2004, 11, 19).unwrap(), relationship: "officer: Executive Vice President" },
    ],
};

pub static P1228718: Person = Person {
    cik: 1228718,
    names: &["Jeff Epstein", "Jeffrey E Epstein"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Autodesk, Inc.", issuer_cik: 769397, ticker: Some("ADSK"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 17).unwrap(), relationship: "director" },
        Post { issuer: "Okta, Inc.", issuer_cik: 1660134, ticker: Some("OKTA"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 17).unwrap(), relationship: "director" },
        Post { issuer: "Couchbase, Inc.", issuer_cik: 1845022, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 9, 24).unwrap(), relationship: "director" },
        Post { issuer: "Poshmark, Inc.", issuer_cik: 1825480, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2023, 1, 5).unwrap(), relationship: "director" },
        Post { issuer: "Shutterstock, Inc.", issuer_cik: 1549346, ticker: Some("SSTK"), last: chrono::NaiveDate::from_ymd_opt(2020, 6, 4).unwrap(), relationship: "director" },
        Post { issuer: "Booking Holdings Inc.", issuer_cik: 1075531, ticker: Some("BKNG"), last: chrono::NaiveDate::from_ymd_opt(2019, 6, 5).unwrap(), relationship: "director" },
        Post { issuer: "Global Eagle Entertainment Inc.", issuer_cik: 1512077, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 12, 21).unwrap(), relationship: "director" },
        Post { issuer: "ORACLE CORP", issuer_cik: 1341439, ticker: Some("ORCL"), last: chrono::NaiveDate::from_ymd_opt(2010, 9, 30).unwrap(), relationship: "officer: CFO and Executive VP-Ops" },
    ],
};

pub static P1233164: Person = Person {
    cik: 1233164,
    names: &["Jeffrey Immelt", "Jeffrey R Immelt"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), desc: "bought 3,400 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000270/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Bloom Energy Corp", issuer_cik: 1664703, ticker: Some("BE"), last: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), relationship: "director" },
        Post { issuer: "Desktop Metal, Inc.", issuer_cik: 1754820, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 4, 2).unwrap(), relationship: "director" },
        Post { issuer: "HENNESSY CAPITAL INVESTMENT CORP. V", issuer_cik: 1829455, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 1, 14).unwrap(), relationship: "director" },
        Post { issuer: "ATHENAHEALTH INC", issuer_cik: 1131096, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 2, 11).unwrap(), relationship: "director, other: Executive Chairman" },
        Post { issuer: "GENERAL ELECTRIC CO", issuer_cik: 40545, ticker: Some("GE"), last: chrono::NaiveDate::from_ymd_opt(2017, 5, 15).unwrap(), relationship: "officer: Chairman and CEO" },
    ],
};

pub static P1284038: Person = Person {
    cik: 1284038,
    names: &["Erika Rottenberg"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 5, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 13).unwrap(), desc: "sold 2,500 shares at $8.78; 1,605 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 22).unwrap(), desc: "sold 2,500 shares at $200.17; 2,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), desc: "gave 2,966 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000101/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 19).unwrap(), desc: "sold 4,467 shares at $0.54; 874 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 3).unwrap(), desc: "sold 1,500 shares at $328.42; gave 3,190 shares; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 3).unwrap(), desc: "sold 1,500 shares at $328.42; gave 3,190 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 15).unwrap(), desc: "gave 442 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000231/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), desc: "gave 552 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000312/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 15).unwrap(), desc: "gave 906 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000067/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 15).unwrap(), desc: "gave 1,544 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 15).unwrap(), desc: "awarded 1,057 shares; gave 1,057 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000173/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 15).unwrap(), desc: "gave 3,292 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000224/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "gave 2,388 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000067/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 12).unwrap(), desc: "gave 2,842 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), desc: "15,300 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 15).unwrap(), desc: "gave 2,586 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000195/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(), desc: "gave 2,502 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000253/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "gave 2,592 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000048/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 5).unwrap(), desc: "gave 2,634 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 15).unwrap(), desc: "gave 2,566 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000148/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 15).unwrap(), desc: "gave 1,492 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000206/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 15).unwrap(), desc: "gave 1,260 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 2).unwrap(), desc: "sold 4,100 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000085/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 9).unwrap(), desc: "gave 1,408 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 15).unwrap(), desc: "gave 1,556 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 15).unwrap(), desc: "gave 1,278 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000128403825000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(), desc: "gave 1,372 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000128403826000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 21).unwrap(), desc: "sold 1,800 shares at $149.02 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000037/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 4).unwrap(), desc: "sold 1,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000128403826000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(), desc: "sold 2,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000128403826000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(), desc: "gave 796 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000069/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 10).unwrap(), desc: "sold 3,500 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(), desc: "gave 688 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000128403826000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), desc: "gave 834 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000124/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "LINKEDIN CORP", issuer_cik: 1271024, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 8, 18).unwrap(), relationship: "officer: VP, GC & Secretary" },
        Post { issuer: "SUMTOTAL SYSTEMS INC", issuer_cik: 1269132, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 2, 20).unwrap(), relationship: "officer: SVP-Gen. Counsel and Secretary" },
        Post { issuer: "DOCENT INC", issuer_cik: 1043134, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2004, 3, 18).unwrap(), relationship: "officer: V.P. & Co-General Counsel" },
    ],
};

pub static P1759316: Person = Person {
    cik: 1759316,
    names: &["Donna Dubinsky"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 3).unwrap(), desc: "sold 505 shares at $323.52", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000239/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 30).unwrap(), desc: "45 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 10).unwrap(), desc: "23 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000038/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 30).unwrap(), desc: "sold 461 shares at $400.18", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000175/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 15).unwrap(), desc: "gave 426 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000234/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 3).unwrap(), desc: "sold 505 shares at $265.80", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000292/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), desc: "gave 532 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000315/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 15).unwrap(), desc: "gave 9,296 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000059/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 15).unwrap(), desc: "awarded 743 shares; gave 743 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000117/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 15).unwrap(), desc: "awarded 1,018 shares; gave 1,018 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000165/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 15).unwrap(), desc: "awarded 1,584 shares; gave 1,584 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000216/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 24).unwrap(), desc: "bought 3,995 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000053/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "awarded 1,149 shares; gave 1,149 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000059/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 12).unwrap(), desc: "awarded 1,367 shares; gave 1,367 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000123/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 15).unwrap(), desc: "gave 2,488 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000187/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(), desc: "gave 2,408 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000245/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "gave 2,496 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000040/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 5).unwrap(), desc: "gave 2,490 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 15).unwrap(), desc: "gave 2,480 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000140/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 15).unwrap(), desc: "gave 1,464 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000198/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 15).unwrap(), desc: "gave 1,236 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000041/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 9).unwrap(), desc: "gave 1,382 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000090/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 15).unwrap(), desc: "gave 1,526 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 13).unwrap(), desc: "gave 4,063 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000175931625000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 15).unwrap(), desc: "gave 1,254 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000175931625000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(), desc: "gave 1,346 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000175931626000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(), desc: "gave 782 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000059/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(), desc: "gave 674 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000175931626000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), desc: "gave 818 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000175931626000006/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
    ],
};

pub static P1867852: Person = Person {
    cik: 1867852,
    names: &["Miyuki Suzuki"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2022, 8, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "MITSUBISHI UFJ FINANCIAL GROUP INC", issuer_cik: 67088, ticker: Some("MUFG"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 18).unwrap(), relationship: "director" },
        Post { issuer: "WESTERN DIGITAL CORP", issuer_cik: 106040, ticker: Some("WDC"), last: chrono::NaiveDate::from_ymd_opt(2024, 11, 20).unwrap(), relationship: "director" },
    ],
};

pub static P1897137: Person = Person {
    cik: 1897137,
    names: &["Douglas Robinson", "Douglas A. Robinson"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 3, 24).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Workday, Inc.", issuer_cik: 1327811, ticker: Some("WDAY"), last: chrono::NaiveDate::from_ymd_opt(2024, 10, 5).unwrap(), relationship: "officer: Co-President" },
    ],
};

pub static P1971759: Person = Person {
    cik: 1971759,
    names: &["Charles Bell", "Charles H Bell"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2023, 3, 28).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
        Post { issuer: "Tenable Holdings, Inc.", issuer_cik: 1660280, ticker: Some("TENB"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), relationship: "director" },
    ],
};

pub static P2018024: Person = Person {
    cik: 2018024,
    names: &["Andrew Stafman"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2024, 3, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 2).unwrap(), desc: "sold 1,000,000 shares at $129.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000110465925117847/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 12).unwrap(), desc: "sold 675,000 shares at $193.54", source: "https://www.sec.gov/Archives/edgar/data/1447669/000110465926059611/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 27).unwrap(), desc: "sold 1,000,000 shares at $184.14", source: "https://www.sec.gov/Archives/edgar/data/1447669/000110465926067095/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 12).unwrap(), desc: "sold 500,000 shares at $247.08", source: "https://www.sec.gov/Archives/edgar/data/1447669/000110465926095185/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
    ],
};

pub static P1965469: Person = Person {
    cik: 1965469,
    names: &["Aidan Viggiano"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2023, 3, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap(), predecessor: Some(&P1737610) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 9).unwrap(), desc: "sold 8,456 shares at $63.43 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 6).unwrap(), desc: "sold 3,223 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 18).unwrap(), desc: "sold 1,259 shares at $57.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000179/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 5).unwrap(), desc: "sold 3,147 shares at $55.67 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 20).unwrap(), desc: "sold 1,121 shares at $62.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000236/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), desc: "sold 3,025 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 21).unwrap(), desc: "sold 1,200 shares at $55.71 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000028/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 4).unwrap(), desc: "sold 3,375 shares at $60.79 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000058/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 20).unwrap(), desc: "sold 956 shares at $61.69 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 10).unwrap(), desc: "sold 26,918 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000100/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 5).unwrap(), desc: "sold 6,586 shares at $56.26 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 20).unwrap(), desc: "sold 1,931 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 3).unwrap(), desc: "sold 6,682 shares at $65.54 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000163/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 20).unwrap(), desc: "sold 1,912 shares at $95.60 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000190/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 6).unwrap(), desc: "sold 6,552 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 21).unwrap(), desc: "sold 2,500 shares at $117.45 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 3).unwrap(), desc: "sold 8,735 shares at $5.40 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000077/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 20).unwrap(), desc: "sold 2,156 shares at $115.86 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000083/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 3).unwrap(), desc: "sold 8,297 shares at $0.76 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000109/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 9).unwrap(), desc: "sold 8,035 shares at $115.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000196546925000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 19).unwrap(), desc: "sold 546 shares at $120.70 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000196546925000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(), desc: "sold 7,213 shares at $135.97 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(), desc: "sold 806 shares at $125.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000196546926000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 2).unwrap(), desc: "sold 9,389 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 19).unwrap(), desc: "sold 1,828 shares at $200.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000196546926000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 2).unwrap(), desc: "sold 8,528 shares at $205.43 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000075/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap(), desc: "sold 9,473 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000112/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};

pub static P1737610: Person = Person {
    cik: 1737610,
    names: &["Khozema Shipchandler"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2019, 11, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 10, 14).unwrap(), predecessor: None },
        Role { title: "COO", from: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), predecessor: Some(&P1386396) },
        Role { title: "President, Communications", from: chrono::NaiveDate::from_ymd_opt(2023, 3, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(), predecessor: None },
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2024, 2, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), predecessor: Some(&P1665930) },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2024, 2, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 20).unwrap(), desc: "sold 15,347 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000036/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "sold 2,433 shares at $0.26", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000022/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 20).unwrap(), desc: "sold 4,497 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 13).unwrap(), desc: "sold 54,928 shares; exercised options for 54,928 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 20).unwrap(), desc: "sold 6,669 shares; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 5).unwrap(), desc: "sold 3,224 shares at $17.31; exercised options for 5,180 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 6).unwrap(), desc: "sold 3,225 shares at $7.22; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000137/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 20).unwrap(), desc: "sold 6,808 shares; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000174/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 8).unwrap(), desc: "sold 3,224 shares; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000180/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 5).unwrap(), desc: "sold 3,225 shares; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000192/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 20).unwrap(), desc: "sold 6,815 shares at $296.50; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000227/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 1).unwrap(), desc: "sold 3,224 shares at $319.72; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000237/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 4).unwrap(), desc: "sold 3,225 shares; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 19).unwrap(), desc: "sold 6,756 shares at $425.00; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 1).unwrap(), desc: "sold 3,224 shares at $405.03; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000081/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 31).unwrap(), desc: "sold 8,066 shares at $337.93; exercised options for 8,066 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000096/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 5).unwrap(), desc: "sold 1,297 shares at $355.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000102/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 7).unwrap(), desc: "sold 3,225 shares at $315.99; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 20).unwrap(), desc: "sold 3,485 shares at $300.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000146/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 1).unwrap(), desc: "sold 3,224 shares at $339.19; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 30).unwrap(), desc: "sold 8,066 shares at $398.51; exercised options for 8,066 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000177/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 6).unwrap(), desc: "sold 1,200 shares at $386.08", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000179/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 4).unwrap(), desc: "sold 3,225 shares at $368.79; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000202/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 19).unwrap(), desc: "sold 3,424 shares at $334.25", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000216/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "sold 3,224 shares at $356.83; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000218/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 30).unwrap(), desc: "sold 3,225 shares at $319.75; exercised options for 3,225 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000246/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 5).unwrap(), desc: "sold 1,223 shares at $312.38", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000250/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 14).unwrap(), desc: "sold 4,841 shares at $353.00; exercised options for 4,841 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000254/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 22).unwrap(), desc: "sold 3,504 shares at $284.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000284/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 1).unwrap(), desc: "sold 3,224 shares at $284.61; exercised options for 3,224 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000286/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "sold 3,215 shares at $264.00; exercised options for 3,215 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 6).unwrap(), desc: "sold 1,236 shares at $232.71", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 1).unwrap(), desc: "sold 3,215 shares at $210.00; exercised options for 3,215 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000020/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 22).unwrap(), desc: "sold 3,550 shares at $156.78", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 5).unwrap(), desc: "sold 1,614 shares at $174.71", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 5, 19).unwrap(), desc: "sold 3,330 shares at $97.61", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000107/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 6).unwrap(), desc: "sold 1,454 shares at $90.21", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 18).unwrap(), desc: "sold 3,503 shares at $80.93", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000161/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 5).unwrap(), desc: "sold 1,652 shares at $75.66", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000182/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 11, 18).unwrap(), desc: "sold 3,642 shares at $51.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 7).unwrap(), desc: "sold 24,657 shares at $57.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000098/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 5).unwrap(), desc: "sold 10,877 shares at $56.26 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 3).unwrap(), desc: "sold 11,044 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000161/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 6).unwrap(), desc: "sold 10,834 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 3).unwrap(), desc: "sold 14,545 shares at $5.19 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000079/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(), desc: "sold 7,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000103/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 3).unwrap(), desc: "sold 13,595 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766925000107/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 3).unwrap(), desc: "sold 12,922 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000173761025000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 6).unwrap(), desc: "sold 13,336 shares at $0.32 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000173761026000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 6).unwrap(), desc: "sold 15,715 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000035/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 26).unwrap(), desc: "sold 32,158 shares at $26.13; exercised options for 32,158 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000173761026000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 4).unwrap(), desc: "sold 44,158 shares; exercised options for 44,158 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000173761026000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 6).unwrap(), desc: "sold 14,458 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000077/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), desc: "sold 14,442 shares at $52.03 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766926000098/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "Ethos Technologies Inc.", issuer_cik: 1788451, ticker: Some("LIFE"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 8).unwrap(), relationship: "director" },
        Post { issuer: "SMARTSHEET INC", issuer_cik: 1366561, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 1, 22).unwrap(), relationship: "director" },
        Post { issuer: "Pivotal Software, Inc.", issuer_cik: 1574135, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 4, 19).unwrap(), relationship: "director" },
    ],
};

pub static P1658462: Person = Person {
    cik: 1658462,
    names: &["Dana Wagner"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), predecessor: Some(&P1665730) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 11, 18).unwrap(), desc: "sold 250 shares at $51.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000205/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), desc: "sold 7,062 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000183/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 5).unwrap(), desc: "sold 785 shares at $55.67 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 20).unwrap(), desc: "sold 402 shares at $62.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000238/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), desc: "sold 754 shares at $68.05 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 21).unwrap(), desc: "sold 458 shares at $55.71 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000030/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 4).unwrap(), desc: "sold 841 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000060/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 20).unwrap(), desc: "sold 796 shares at $61.69 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 5).unwrap(), desc: "sold 820 shares at $56.26 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 21).unwrap(), desc: "sold 591 shares at $60.87 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 3).unwrap(), desc: "sold 1,248 shares at $65.54 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000165/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 7).unwrap(), desc: "sold 4,512 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000167/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 31).unwrap(), desc: "sold 4,512 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000180/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 6).unwrap(), desc: "sold 4,512 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000182/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 14).unwrap(), desc: "sold 4,512 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000184/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 20).unwrap(), desc: "sold 1,052 shares at $96.09 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000192/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 4).unwrap(), desc: "sold 4,629 shares at $110.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766924000194/" },
    ],
    career: &[
        Post { issuer: "SUI Group Holdings Ltd.", issuer_cik: 1425355, ticker: Some("SUIG"), last: chrono::NaiveDate::from_ymd_opt(2025, 7, 31).unwrap(), relationship: "director" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), relationship: "officer: Chief Legal Officer, Secretary" },
    ],
};

pub static P1506450: Person = Person {
    cik: 1506450,
    names: &["Byron B Deeter"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 11, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 6, 5).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ServiceTitan, Inc.", issuer_cik: 1638826, ticker: Some("TTAN"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 16).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2024, 6, 5).unwrap(), relationship: "director" },
        Post { issuer: "SendGrid, Inc.", issuer_cik: 1477425, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "INSTRUCTURE INC", issuer_cik: 1355754, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 9, 15).unwrap(), relationship: "director" },
        Post { issuer: "Cornerstone OnDemand Inc", issuer_cik: 1401680, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 6, 4).unwrap(), relationship: "director" },
        Post { issuer: "Eloqua, Inc.", issuer_cik: 1375271, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2013, 2, 8).unwrap(), relationship: "director" },
    ],
};

pub static P1219068: Person = Person {
    cik: 1219068,
    names: &["Elena Donio", "Elena A. Donio"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 8, 15).unwrap(), predecessor: None },
        Role { title: "President of Revenue", from: chrono::NaiveDate::from_ymd_opt(2022, 6, 21).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), predecessor: None },
        Role { title: "President, Data and Applications", from: chrono::NaiveDate::from_ymd_opt(2023, 3, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 11, 20).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 4).unwrap(), desc: "sold 500 shares at $313.70; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000153/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 5).unwrap(), desc: "sold 6,485 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000109/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), desc: "18,252 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 6).unwrap(), desc: "sold 2,642 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 18).unwrap(), desc: "sold 3,807 shares at $57.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000181/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 5).unwrap(), desc: "sold 2,597 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 20).unwrap(), desc: "sold 3,869 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000234/" },
    ],
    career: &[
        Post { issuer: "Cerebras Systems Inc.", issuer_cik: 2021728, ticker: Some("CBRS"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(), relationship: "director" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2023, 11, 20).unwrap(), relationship: "officer: President, Data & Applications" },
        Post { issuer: "CONCUR TECHNOLOGIES INC", issuer_cik: 1066026, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 12, 4).unwrap(), relationship: "officer: EVP & GM, SMB" },
    ],
};

pub static P1665930: Person = Person {
    cik: 1665930,
    names: &["Jeff Lawson"],
    roles: &[
        Role { title: "10% owner", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), predecessor: None },
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 18).unwrap(), desc: "sold 35,000 shares; 19,388 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000110465919050934/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 18).unwrap(), desc: "sold 35,000 shares; 26,787 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219030928/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 15).unwrap(), desc: "sold 35,000 shares; gave 11,914 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219033299/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 2).unwrap(), desc: "gave 119,811 shares; 119,811 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000040/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 18).unwrap(), desc: "sold 25,000 shares; 25,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000044/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 21).unwrap(), desc: "sold 35,000 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "sold 35,000 shares; gave 11,912 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000020/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 18).unwrap(), desc: "sold 25,000 shares at $0.31; 25,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000047/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 4, 20).unwrap(), desc: "sold 35,000 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000053/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 15).unwrap(), desc: "sold 35,000 shares; gave 11,914 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000076/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), desc: "gave 125,000 shares; 125,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000095/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 18).unwrap(), desc: "sold 35,000 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 20).unwrap(), desc: "sold 35,000 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 17).unwrap(), desc: "sold 35,000 shares; gave 11,912 shares; 35,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000160/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 21).unwrap(), desc: "sold 27,000 shares; 27,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000186/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 2).unwrap(), desc: "sold 22,500 shares at $275.00; 22,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000190/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 19).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000198/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 9).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000213/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 16).unwrap(), desc: "gave 11,916 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000221/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 20).unwrap(), desc: "gave 30,170 shares; 30,170 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000229/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 21).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000245/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "8,419 shares withheld for taxes; gave 17,122 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 19).unwrap(), desc: "sold 49,500 shares at $1.58; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000025/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 49,500 shares; 4,633 shares withheld for taxes; gave 10,736 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000054/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 19).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 31).unwrap(), desc: "2,342 shares withheld for taxes; gave 4,762 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 19).unwrap(), desc: "sold 49,500 shares; 12,534 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 10).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 17).unwrap(), desc: "3,155 shares withheld for taxes; gave 6,414 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 21).unwrap(), desc: "sold 49,500 shares at $19.30; 43,543 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000165/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 30).unwrap(), desc: "2,343 shares withheld for taxes; gave 4,762 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000173/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 21).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000187/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "sold 49,500 shares; 49,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000204/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "3,155 shares withheld for taxes; gave 6,414 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000210/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 3).unwrap(), desc: "gave 150,000 shares; 150,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000220/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 7).unwrap(), desc: "sold 28,000 shares at $39.21; 28,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000222/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 30).unwrap(), desc: "2,343 shares withheld for taxes; gave 4,762 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000244/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 4).unwrap(), desc: "sold 14,000 shares at $36.71; 14,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000248/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 14).unwrap(), desc: "sold 14,000 shares at $353.00; 14,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000252/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 15).unwrap(), desc: "sold 14,000 shares at $32.63; 3,155 shares withheld for taxes; gave 6,414 shares; 14,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000276/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 13).unwrap(), desc: "sold 14,000 shares at $28.22; 14,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000298/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "sold 14,000 shares at $264.00; 10,763 shares withheld for taxes; gave 21,884 shares; 14,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 15).unwrap(), desc: "2,430 shares withheld for taxes; gave 7,866 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000038/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 31).unwrap(), desc: "3,093 shares withheld for taxes; gave 6,286 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 24).unwrap(), desc: "bought 158,081 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), desc: "5,603,527 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000141/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), relationship: "director, 10 percent owner, officer: Chief Executive Officer" },
    ],
};

pub static P1184753: Person = Person {
    cik: 1184753,
    names: &["Richard L Dalzell"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 6, 12).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 16).unwrap(), desc: "sold 500 shares at $108.40; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219028764/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 15).unwrap(), desc: "sold 500 shares at $23.60; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219030770/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 18).unwrap(), desc: "sold 500 shares at $100.00; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000032/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 16).unwrap(), desc: "sold 500 shares; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000042/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 15).unwrap(), desc: "sold 500 shares at $24.33; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "sold 500 shares at $0.26; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000030/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 25).unwrap(), desc: "sold 500 shares; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 4, 15).unwrap(), desc: "sold 500 shares; 500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 13).unwrap(), desc: "sold 9,000 shares; 9,000 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 15).unwrap(), desc: "sold 1,500 shares at $25.76; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000068/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 15).unwrap(), desc: "sold 1,500 shares at $13.53; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000119/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 15).unwrap(), desc: "sold 1,500 shares at $44.27; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000141/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 17).unwrap(), desc: "sold 1,500 shares at $243.54; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000164/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 16).unwrap(), desc: "sold 1,500 shares at $226.10; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000184/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 15).unwrap(), desc: "sold 1,500 shares at $313.02; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000194/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 16).unwrap(), desc: "sold 1,500 shares at $272.16; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000223/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "sold 1,500 shares at $349.75; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000241/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 15).unwrap(), desc: "sold 1,500 shares at $385.00; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 1,500 shares at $433.92; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000055/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 15).unwrap(), desc: "sold 1,500 shares at $366.68; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000085/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 15).unwrap(), desc: "sold 1,500 shares at $377.60; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000108/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 14).unwrap(), desc: "sold 1,500 shares at $285.46; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 15).unwrap(), desc: "sold 1,500 shares at $340.28; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000161/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 15).unwrap(), desc: "sold 1,500 shares at $372.45; exercised options for 1,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000185/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 17).unwrap(), desc: "sold 1,500 shares at $344.00; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000214/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 16).unwrap(), desc: "sold 1,500 shares at $340.69; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000238/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 15).unwrap(), desc: "sold 1,500 shares at $357.22; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000256/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 16).unwrap(), desc: "sold 1,500 shares at $308.50; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000274/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), desc: "sold 1,500 shares at $260.58; 1,500 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000310/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 12).unwrap(), relationship: "director" },
        Post { issuer: "AOL Inc.", issuer_cik: 1468516, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 6, 23).unwrap(), relationship: "director" },
        Post { issuer: "AMAZON COM INC", issuer_cik: 1018724, ticker: Some("AMZN"), last: chrono::NaiveDate::from_ymd_opt(2007, 11, 8).unwrap(), relationship: "officer: Senior Vice President" },
    ],
};

pub static P1899892: Person = Person {
    cik: 1899892,
    names: &["Eyal Manor"],
    roles: &[
        Role { title: "Chief Product Officer", from: chrono::NaiveDate::from_ymd_opt(2021, 12, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), predecessor: Some(&P1771410) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 15).unwrap(), desc: "sold 853 shares at $83.25", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000121/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 15).unwrap(), desc: "sold 853 shares at $82.69", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 15).unwrap(), desc: "sold 397 shares at $76.34", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000175/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 17).unwrap(), desc: "sold 397 shares at $66.27", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000184/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 15).unwrap(), desc: "sold 414 shares at $49.48", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000228/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 17).unwrap(), desc: "sold 414 shares at $53.80", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766923000004/" },
    ],
    career: &[
        Post { issuer: "KALTURA INC", issuer_cik: 1432133, ticker: Some("KLTR"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 27).unwrap(), relationship: "director" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), relationship: "officer: Chief Product Officer" },
    ],
};

pub static P1779922: Person = Person {
    cik: 1779922,
    names: &["Marc Boroditsky"],
    roles: &[
        Role { title: "Chief Revenue Officer", from: chrono::NaiveDate::from_ymd_opt(2021, 12, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 3, 21).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 20).unwrap(), desc: "sold 1,000 shares at $267.40", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000319/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 19).unwrap(), desc: "sold 1,000 shares at $208.21", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000016/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 15).unwrap(), desc: "119 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766922000078/" },
    ],
    career: &[
        Post { issuer: "Nebius Group N.V.", issuer_cik: 1513845, ticker: Some("NBIS"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "officer: Chief Revenue Officer" },
        Post { issuer: "Asana, Inc.", issuer_cik: 1477720, ticker: Some("ASAN"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 8).unwrap(), relationship: "director" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2022, 3, 21).unwrap(), relationship: "officer: Chief Revenue Officer" },
    ],
};

pub static P1665730: Person = Person {
    cik: 1665730,
    names: &["Karyn Smith"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 20).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 12, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 20).unwrap(), desc: "sold 19,083 shares; exercised options for 2,512 shares; 16,571 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219029061/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 15).unwrap(), desc: "gave 1,884 shares; 1,879 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219030761/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 21).unwrap(), desc: "sold 17,620 shares; exercised options for 2,512 shares; 14,166 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219030977/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 15).unwrap(), desc: "gave 3,870 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219033296/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 20).unwrap(), desc: "sold 17,896 shares; exercised options for 2,511 shares; 13,450 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000034/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 20).unwrap(), desc: "sold 15,327 shares; exercised options for 2,512 shares; 12,815 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000046/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 10).unwrap(), desc: "sold 4,523 shares; 4,523 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 15).unwrap(), desc: "gave 2,504 shares; 1,880 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "gave 4,560 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000026/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 15).unwrap(), desc: "sold 4,052 shares at $188.41; exercised options for 2,800 shares; gave 3,158 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000078/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 20).unwrap(), desc: "sold 1,579 shares at $187.12", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 15).unwrap(), desc: "sold 2,800 shares at $195.05; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000121/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 15).unwrap(), desc: "sold 2,800 shares at $226.28; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 17).unwrap(), desc: "sold 2,800 shares at $243.54; exercised options for 2,800 shares; gave 3,418 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000162/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 20).unwrap(), desc: "sold 1,709 shares at $248.02", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000172/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 15).unwrap(), desc: "sold 2,800 shares at $228.29; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000182/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 15).unwrap(), desc: "sold 2,800 shares at $313.02; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000196/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 16).unwrap(), desc: "sold 2,800 shares at $272.16; exercised options for 2,800 shares; gave 3,432 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000215/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 19).unwrap(), desc: "sold 1,716 shares at $284.50", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000233/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "sold 2,800 shares at $349.75; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000243/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "sold 2,321 shares; gave 3,660 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 6).unwrap(), desc: "sold 1,830 shares at $329.09", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 15).unwrap(), desc: "sold 2,800 shares at $385.00; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 16).unwrap(), desc: "sold 2,800 shares at $433.92; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000058/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 19).unwrap(), desc: "sold 1,488 shares at $425.00; gave 2,976 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 15).unwrap(), desc: "sold 2,800 shares at $366.68; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 5).unwrap(), desc: "sold 502 shares at $355.00; gave 1,004 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000104/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 15).unwrap(), desc: "sold 2,800 shares at $377.60; exercised options for 2,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000106/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 30).unwrap(), desc: "gave 2,652 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000169/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "gave 1,698 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000208/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 30).unwrap(), desc: "gave 958 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000242/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 15).unwrap(), desc: "gave 1,762 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000280/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 18).unwrap(), desc: "sold 3,535 shares at $290.16", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000282/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 1).unwrap(), desc: "sold 39,648 shares; exercised options for 26,581 shares; 22,977 shares (code C)", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000288/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 3).unwrap(), desc: "gave 3,483 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000290/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2021, 12, 3).unwrap(), relationship: "officer: General Counsel and Secretary" },
    ],
};

pub static P1386396: Person = Person {
    cik: 1386396,
    names: &["George Hu"],
    roles: &[
        Role { title: "COO", from: chrono::NaiveDate::from_ymd_opt(2019, 9, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 9, 30).unwrap(), predecessor: None },
        Role { title: "Strategic Advisor", from: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 4).unwrap(), desc: "sold 1,000 shares at $0.39", source: "https://www.sec.gov/Archives/edgar/data/1447669/000112760219028053/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 18).unwrap(), desc: "sold 620 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000019/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 20).unwrap(), desc: "sold 7,600 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766919000038/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "sold 8,824 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000024/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 20).unwrap(), desc: "sold 7,577 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 22).unwrap(), desc: "sold 12,142 shares at $4.09; exercised options for 12,142 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 1).unwrap(), desc: "sold 70,000 shares at $156.24; exercised options for 70,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000091/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 3).unwrap(), desc: "sold 70,000 shares at $0.01; exercised options for 70,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 5).unwrap(), desc: "sold 30,000 shares at $5.99; exercised options for 30,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 9).unwrap(), desc: "sold 50,000 shares at $99.25; exercised options for 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 11).unwrap(), desc: "sold 50,000 shares; exercised options for 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000117/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 15).unwrap(), desc: "sold 70,000 shares at $57.14; exercised options for 70,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000123/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 17).unwrap(), desc: "sold 70,000 shares; exercised options for 70,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 19).unwrap(), desc: "sold 70,000 shares; exercised options for 70,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 23).unwrap(), desc: "sold 17,891 shares at $1.90; exercised options for 17,891 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 30).unwrap(), desc: "sold 18,487 shares; exercised options for 18,487 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 5).unwrap(), desc: "sold 18,488 shares; exercised options for 18,488 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000158/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 20).unwrap(), desc: "sold 7,889 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000176/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 31).unwrap(), desc: "sold 18,487 shares; exercised options for 18,487 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000178/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 30).unwrap(), desc: "sold 18,487 shares at $246.41; exercised options for 18,487 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000188/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 3).unwrap(), desc: "sold 18,488 shares; exercised options for 18,488 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 19).unwrap(), desc: "sold 7,912 shares at $284.50", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000231/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 30).unwrap(), desc: "sold 18,487 shares at $105.84; exercised options for 18,487 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766920000235/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "sold 15,725 shares at $1.08; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 5).unwrap(), desc: "sold 14,082 shares at $329.57; exercised options for 8,487 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 8).unwrap(), desc: "sold 10,000 shares at $405.50; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000035/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 10).unwrap(), desc: "sold 7,174 shares at $417.37; exercised options for 7,174 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000040/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 19).unwrap(), desc: "sold 7,652 shares at $425.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000065/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 1).unwrap(), desc: "sold 9,316 shares at $410.11; exercised options for 9,316 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 5).unwrap(), desc: "sold 1,294 shares at $355.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000100/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 20).unwrap(), desc: "sold 4,534 shares at $300.00", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), desc: "exercised options for 12,608 shares", source: "https://www.sec.gov/Archives/edgar/data/1447669/000144766921000272/" },
    ],
    career: &[
        Post { issuer: "YELP INC", issuer_cik: 1345016, ticker: Some("YELP"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 9).unwrap(), relationship: "director" },
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2021, 11, 11).unwrap(), relationship: "officer: Strategic Advisor" },
    ],
};

pub static P1771410: Person = Person {
    cik: 1771410,
    names: &["Chee Chew"],
    roles: &[
        Role { title: "Chief Product Officer", from: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 5, 17).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2021, 5, 17).unwrap(), relationship: "officer: Chief Product Officer" },
    ],
};
