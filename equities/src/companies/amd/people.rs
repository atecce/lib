//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1405109, &P1622864, &P1768248, &P1267376, &P1449649, &P1452385, &P1979076, &P1985800, &P1418351, &P2024707, &P1232255, &P1180380, &P1232409, &P1316065, &P1361347, &P1764707, &P1331263, &P1182953, &P1202358, &P1273666, &P1558880, &P1321224, &P1378427, &P1561348, &P1704268, &P1644651, &P1602378, &P1180443];

pub static P1405109: Person = Person {
    cik: 1405109,
    names: &["Lisa Su", "Lisa T Su"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2018, 6, 7).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 6, 7).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 164,298 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000142/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 1,545,308 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000162/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 26).unwrap(), desc: "exercised options for 206,041 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 1,070,500 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 123,067 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 15).unwrap(), desc: "exercised options for 377,136 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 91,999 shares; 36,203 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 334,634 shares; 131,679 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000142/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 64,346 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 451,587 shares; 177,700 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 2).unwrap(), desc: "exercised options for 528,457 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000178/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 23).unwrap(), desc: "gave 100,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000102/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 6).unwrap(), desc: "exercised options for 777,214 shares; gave 61,266 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 50,456 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000151/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 273,615 shares; 107,668 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000167/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 27).unwrap(), desc: "gave 11,081 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000203/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 14).unwrap(), desc: "gave 27,280 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000020/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 5).unwrap(), desc: "gave 30,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 7).unwrap(), desc: "gave 41,411 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000098/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 32,215 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 15).unwrap(), desc: "exercised options for 191,928 shares; 75,524 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 16,221 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000122/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 15).unwrap(), desc: "exercised options for 125,663 shares; 49,449 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 25).unwrap(), desc: "gave 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000175/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 10).unwrap(), desc: "gave 1,155 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000179/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 10).unwrap(), desc: "gave 30,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000107/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 16,221 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 396,405 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 10).unwrap(), desc: "gave 35,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000178/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap(), desc: "gave 35,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000227/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director, officer: Chair, President & CEO" },
        Post { issuer: "CISCO SYSTEMS, INC.", issuer_cik: 858877, ticker: Some("CSCO"), last: chrono::NaiveDate::from_ymd_opt(2023, 12, 6).unwrap(), relationship: "director" },
        Post { issuer: "ANALOG DEVICES INC", issuer_cik: 6281, ticker: Some("ADI"), last: chrono::NaiveDate::from_ymd_opt(2020, 3, 11).unwrap(), relationship: "director" },
        Post { issuer: "Freescale Semiconductor, Ltd.", issuer_cik: 1392522, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 5, 25).unwrap(), relationship: "officer: SVP&GM, NMG" },
        Post { issuer: "FREESCALE SEMICONDUCTOR INC", issuer_cik: 1272547, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 8, 10).unwrap(), relationship: "officer: Sr. VP & Chief Tech. Officer" },
    ],
};

pub static P1622864: Person = Person {
    cik: 1622864,
    names: &["Forrest Eugene Norrod"],
    roles: &[
        Role { title: "SVP and GM Desg", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), predecessor: None },
        Role { title: "EVP and GM Desg", from: chrono::NaiveDate::from_ymd_opt(2023, 2, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), predecessor: None },
        Role { title: "EVP and GM Dsg", from: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), predecessor: None },
        Role { title: "Evp,networking and Systems Strat", from: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 45,181 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 515,103 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000154/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 26).unwrap(), desc: "exercised options for 68,681 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 301,324 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000118/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 27,971 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 15).unwrap(), desc: "exercised options for 94,284 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 18,936 shares; 7,453 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 74,363 shares; 29,262 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000140/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 5).unwrap(), desc: "sold 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 12,196 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "sold 824 shares at $99.31; exercised options for 91,244 shares; 35,079 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 25).unwrap(), desc: "sold 25,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000106/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 9,727 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 49,405 shares; 19,441 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000173/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 2).unwrap(), desc: "sold 59,293 shares; exercised options for 29,293 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000016/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 15).unwrap(), desc: "exercised options for 10,994 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000162828024005629/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 9,297 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000137/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 15).unwrap(), desc: "exercised options for 35,498 shares; 13,969 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(), desc: "sold 40,540 shares; exercised options for 40,540 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000167/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 15).unwrap(), desc: "exercised options for 10,995 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000024/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 8,605 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 15).unwrap(), desc: "exercised options for 26,927 shares; 10,596 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), desc: "exercised options for 76,966 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 8,605 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 88,332 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000159/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 611 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000211/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "officer: EVP,Networking & Systems Strat" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director" },
    ],
};

pub static P1768248: Person = Person {
    cik: 1768248,
    names: &["Paul Darren Grasby"],
    roles: &[
        Role { title: "SVP and Cso, President Emea", from: chrono::NaiveDate::from_ymd_opt(2019, 3, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 11, 18).unwrap(), predecessor: None },
        Role { title: "EVP and Cso", from: chrono::NaiveDate::from_ymd_opt(2021, 2, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap(), predecessor: None },
        Role { title: "EVP Strategic Partnerships", from: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 2, 5).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 30,982 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 15).unwrap(), desc: "exercised options for 37,846 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 30,098 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 15).unwrap(), desc: "exercised options for 51,177 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 24,189 shares; 11,370 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 55,771 shares; 26,214 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000146/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 15).unwrap(), desc: "exercised options for 17,191 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000050/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 13,117 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 185,250 shares; 89,384 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 15).unwrap(), desc: "exercised options for 13,334 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000032/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 5).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 11,777 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000161/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 59,287 shares; 27,865 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000171/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 30).unwrap(), desc: "sold 14,942 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000181/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 7).unwrap(), desc: "sold 13,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000199/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 5).unwrap(), desc: "sold 40,289 shares; exercised options for 40,289 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "sold 10,000 shares; exercised options for 23,258 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000124/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 15).unwrap(), desc: "exercised options for 33,659 shares; 15,820 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000142/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 4).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000176824825000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), desc: "exercised options for 7,084 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000035/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 11).unwrap(), desc: "sold 7,500 shares at $204.87", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000056/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 8).unwrap(), desc: "sold 24,376 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000078/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 5,640 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "sold 15,000 shares; exercised options for 46,185 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000161/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 534 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap(), desc: "sold 7,500 shares at $422.79", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000225/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap(), relationship: "officer: EVP & CSO" },
    ],
};

pub static P1267376: Person = Person {
    cik: 1267376,
    names: &["Ava M. Hahn", "Ava Hahn"],
    roles: &[
        Role { title: "SVP, Gc and Corporate Secretary", from: chrono::NaiveDate::from_ymd_opt(2024, 2, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), predecessor: Some(&P1273666) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 15).unwrap(), desc: "exercised options for 6,047 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000157/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(), desc: "exercised options for 12,095 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 15).unwrap(), desc: "exercised options for 2,267 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 1,133 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000118/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(), desc: "exercised options for 18,142 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), desc: "exercised options for 2,268 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 1,133 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 23,747 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 267 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000205/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "officer: SVP, GC & Corporate Secretary" },
        Post { issuer: "LAM RESEARCH CORP", issuer_cik: 707549, ticker: Some("LRCX"), last: chrono::NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(), relationship: "officer: Chief Legal Officer & SVP" },
        Post { issuer: "ShoreTel Inc", issuer_cik: 1388133, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 8, 27).unwrap(), relationship: "officer: VP, Corp Dev & General Counsel" },
        Post { issuer: "GENESIS MICROCHIP INC /DE", issuer_cik: 1161396, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 5, 30).unwrap(), relationship: "officer: Assoc General Counsel & Sec'y" },
    ],
};

pub static P1449649: Person = Person {
    cik: 1449649,
    names: &["Mark Papermaster", "Mark D Papermaster"],
    roles: &[
        Role { title: "CTO", from: chrono::NaiveDate::from_ymd_opt(2018, 3, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 46,722 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000140/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 515,103 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000158/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 26).unwrap(), desc: "exercised options for 68,681 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000203/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 307,715 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 37,462 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000118/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 14).unwrap(), desc: "exercised options for 106,069 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000140/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 28,338 shares; 11,152 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000124/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 111,544 shares; 43,893 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 18,791 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 135,657 shares; 53,382 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 6).unwrap(), desc: "gave 3,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 5).unwrap(), desc: "gave 3,700 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000078/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 15,178 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 71,145 shares; 27,996 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000175/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 3).unwrap(), desc: "gave 11,829 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000197/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 4).unwrap(), desc: "gave 1,875 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000092/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 6).unwrap(), desc: "gave 6,500 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000096/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 14,398 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 15).unwrap(), desc: "exercised options for 60,032 shares; 23,623 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), desc: "gave 9,300 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000165/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 12,633 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 15).unwrap(), desc: "exercised options for 42,075 shares; 16,557 shares withheld for taxes; gave 32,383 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 2).unwrap(), desc: "gave 500 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000177/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap(), desc: "gave 2,350 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 12,633 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 14).unwrap(), desc: "exercised options for 121,976 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 19).unwrap(), desc: "gave 25,052 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000174/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 10).unwrap(), desc: "gave 29,666 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000195/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 764 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000207/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), relationship: "officer: Chief Technology Officer & EVP" },
        Post { issuer: "Apple Inc.", issuer_cik: 320193, ticker: Some("AAPL"), last: chrono::NaiveDate::from_ymd_opt(2010, 7, 30).unwrap(), relationship: "officer: Senior Vice President" },
    ],
};

pub static P1452385: Person = Person {
    cik: 1452385,
    names: &["Jean Hu", "Jean X. Hu"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2023, 2, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), predecessor: Some(&P1558880) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 15).unwrap(), desc: "exercised options for 96,757 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000162828024005612/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 3,303 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 15).unwrap(), desc: "exercised options for 30,786 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000020/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 5,893 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), desc: "exercised options for 30,788 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000039/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), desc: "exercised options for 131,942 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000050/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 5,893 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000137/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 101,698 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000151/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 649 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000201/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), relationship: "officer: EVP, CFO and Treasurer" },
        Post { issuer: "Marvell Technology, Inc.", issuer_cik: 1835632, ticker: Some("MRVL"), last: chrono::NaiveDate::from_ymd_opt(2023, 1, 15).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "MARVELL TECHNOLOGY GROUP LTD", issuer_cik: 1058057, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 4, 20).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "QLOGIC CORP", issuer_cik: 918386, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 8, 16).unwrap(), relationship: "officer: Acting CEO, Senior VP and CFO" },
        Post { issuer: "CONEXANT SYSTEMS INC", issuer_cik: 1069353, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 4, 19).unwrap(), relationship: "officer: CFO and Sr. VP Bus. Devel." },
    ],
};

pub static P1979076: Person = Person {
    cik: 1979076,
    names: &["Jack Huynh", "Jack M Huynh"],
    roles: &[
        Role { title: "SVP and GM, Computing and Graphics", from: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 6,759 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000159/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 4,940 shares; 1,820 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000169/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(), desc: "exercised options for 1,772 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 15).unwrap(), desc: "exercised options for 2,473 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000162828024005617/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "exercised options for 1,970 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000042/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 6,544 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 15).unwrap(), desc: "exercised options for 8,764 shares; 3,450 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000151/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(), desc: "exercised options for 1,773 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 15).unwrap(), desc: "exercised options for 2,474 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000022/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 5,553 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000116/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 15).unwrap(), desc: "exercised options for 2,804 shares; 1,104 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), desc: "exercised options for 39,044 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000037/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 5,554 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 54,686 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 458 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000199/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), relationship: "officer: SVP & GM, Computing & Graphics" },
    ],
};

pub static P1985800: Person = Person {
    cik: 1985800,
    names: &["Philip Guido"],
    roles: &[
        Role { title: "EVP and Chief Commercial Officer", from: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 15).unwrap(), desc: "exercised options for 43,464 shares; 16,316 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000106/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 2,642 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 7).unwrap(), desc: "bought 4,645 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 20).unwrap(), desc: "bought 8,800 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 15).unwrap(), desc: "exercised options for 7,494 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000096/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 9).unwrap(), desc: "exercised options for 4,584 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), desc: "exercised options for 44,964 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000052/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(), desc: "exercised options for 7,495 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 9).unwrap(), desc: "exercised options for 4,586 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(), desc: "exercised options for 81,114 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000153/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), desc: "exercised options for 458 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000203/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), relationship: "officer: EVP & Chief Commercial Officer" },
    ],
};

pub static P1418351: Person = Person {
    cik: 1418351,
    names: &["Nora M. Denzel", "Nora Denzel"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), desc: "exercised options for 13,653 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 5, 2).unwrap(), desc: "exercised options for 18,084 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "sold 31,737 shares at $34.29", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 5, 15).unwrap(), desc: "exercised options for 6,661 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000076/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 31).unwrap(), desc: "sold 75,000 shares at $78.75", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 7).unwrap(), desc: "exercised options for 3,994 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 18).unwrap(), desc: "exercised options for 2,197 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 18).unwrap(), desc: "exercised options for 2,709 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 1,547 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000054/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), desc: "exercised options for 2,613 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(), desc: "sold 10,447 shares at $522.00", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), desc: "sold 9,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000193/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "director" },
        Post { issuer: "Gen Digital Inc.", issuer_cik: 849399, ticker: Some("GEN"), last: chrono::NaiveDate::from_ymd_opt(2026, 9, 9).unwrap(), relationship: "director" },
        Post { issuer: "Sony Group Corp", issuer_cik: 313838, ticker: Some("SONY"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 24).unwrap(), relationship: "director" },
        Post { issuer: "Talend S.A.", issuer_cik: 1668105, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 7, 29).unwrap(), relationship: "director" },
        Post { issuer: "OUTERWALL INC", issuer_cik: 941604, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 9, 23).unwrap(), relationship: "director" },
        Post { issuer: "OVERLAND STORAGE INC", issuer_cik: 889930, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 8, 23).unwrap(), relationship: "director" },
        Post { issuer: "SABA SOFTWARE INC", issuer_cik: 1070380, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 9, 21).unwrap(), relationship: "director" },
    ],
};

pub static P2024707: Person = Person {
    cik: 2024707,
    names: &["Timothy Ryan"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 8, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 8, 19).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 19).unwrap(), relationship: "director" },
        Post { issuer: "CITIGROUP INC", issuer_cik: 831001, ticker: Some("C"), last: chrono::NaiveDate::from_ymd_opt(2026, 2, 11).unwrap(), relationship: "officer: Hd. of Tech. & Bus. Enablement" },
    ],
};

pub static P1232255: Person = Person {
    cik: 1232255,
    names: &["Elizabeth W. Vanderslice", "Elizabeth W Vanderslice"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 8, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 14).unwrap(), desc: "exercised options for 1,636 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000028/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 11).unwrap(), desc: "gave 9,141 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000102/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 1,547 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 11).unwrap(), desc: "gave 15,859 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000092/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 16).unwrap(), desc: "3,014 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000060/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), desc: "exercised options for 2,613 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 13).unwrap(), desc: "gave 30,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000143/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 13).unwrap(), relationship: "director" },
        Post { issuer: "XILINX INC", issuer_cik: 743988, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), relationship: "director" },
    ],
};

pub static P1180380: Person = Person {
    cik: 1180380,
    names: &["John W. Marren", "John W Marren"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "Poshmark, Inc.", issuer_cik: 1825480, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 1, 13).unwrap(), relationship: "director" },
        Post { issuer: "SUNEDISON, INC.", issuer_cik: 945436, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 5, 25).unwrap(), relationship: "director" },
        Post { issuer: "SUNGARD CAPITAL CORP II", issuer_cik: 1337274, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2009, 6, 29).unwrap(), relationship: "director" },
        Post { issuer: "CONEXANT SYSTEMS INC", issuer_cik: 1069353, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 8, 21).unwrap(), relationship: "director" },
        Post { issuer: "ON SEMICONDUCTOR CORP", issuer_cik: 1097864, ticker: Some("ON"), last: chrono::NaiveDate::from_ymd_opt(2007, 3, 5).unwrap(), relationship: "director" },
        Post { issuer: "SMART Modular Technologies (WWH), Inc.", issuer_cik: 1326973, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 2, 2).unwrap(), relationship: "director" },
        Post { issuer: "GLOBESPANVIRATA INC", issuer_cik: 1081197, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2004, 2, 24).unwrap(), relationship: "director" },
    ],
};

pub static P1232409: Person = Person {
    cik: 1232409,
    names: &["Michael P. Gregoire", "Michael P Gregoire"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 12, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "SMARTSHEET INC", issuer_cik: 1366561, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 1, 22).unwrap(), relationship: "director" },
        Post { issuer: "AUTOMATIC DATA PROCESSING INC", issuer_cik: 8670, ticker: Some("ADP"), last: chrono::NaiveDate::from_ymd_opt(2018, 11, 6).unwrap(), relationship: "director" },
        Post { issuer: "ShoreTel Inc", issuer_cik: 1388133, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2014, 3, 31).unwrap(), relationship: "director" },
        Post { issuer: "TALEO CORP", issuer_cik: 1134203, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 4, 5).unwrap(), relationship: "director, officer: Chairman & CEO" },
        Post { issuer: "PEOPLESOFT INC", issuer_cik: 875570, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2004, 12, 29).unwrap(), relationship: "officer: Executive Vice President" },
    ],
};

pub static P1316065: Person = Person {
    cik: 1316065,
    names: &["Abhijit Y Talwalkar"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 30).unwrap(), desc: "exercised options for 15,301 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 18).unwrap(), desc: "exercised options for 2,197 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000092/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 18).unwrap(), desc: "exercised options for 2,709 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 1,547 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000060/" },
    ],
    career: &[
        Post { issuer: "LAM RESEARCH CORP", issuer_cik: 707549, ticker: Some("LRCX"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "INTEL CORP", issuer_cik: 50863, ticker: Some("INTC"), last: chrono::NaiveDate::from_ymd_opt(2005, 4, 21).unwrap(), relationship: "officer: VICE PRESIDENT" },
    ],
};

pub static P1361347: Person = Person {
    cik: 1361347,
    names: &["Joseph A. Householder", "Joseph A Householder"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 7).unwrap(), desc: "exercised options for 3,994 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 5, 18).unwrap(), desc: "exercised options for 2,578 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000093/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 18).unwrap(), desc: "exercised options for 2,197 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000096/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 18).unwrap(), desc: "exercised options for 2,709 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 1,547 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000056/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), desc: "exercised options for 2,613 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248826000086/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "PACIFIC ENTERPRISES INC", issuer_cik: 75527, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 4, 3).unwrap(), relationship: "director" },
        Post { issuer: "SAN DIEGO GAS & ELECTRIC CO", issuer_cik: 86521, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 4, 3).unwrap(), relationship: "director" },
        Post { issuer: "SOUTHERN CALIFORNIA GAS CO", issuer_cik: 92108, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 4, 3).unwrap(), relationship: "director" },
    ],
};

pub static P1764707: Person = Person {
    cik: 1764707,
    names: &["Kathleen R Mcclure"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 1, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap(), relationship: "director" },
        Post { issuer: "Accenture plc", issuer_cik: 1467373, ticker: Some("ACN"), last: chrono::NaiveDate::from_ymd_opt(2024, 11, 15).unwrap(), relationship: "officer: Chief Financial Officer" },
    ],
};

pub static P1331263: Person = Person {
    cik: 1331263,
    names: &["Jon A. Olson", "Jon A Olson"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 8, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 14).unwrap(), desc: "exercised options for 1,636 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000026/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 18).unwrap(), desc: "exercised options for 732 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 18).unwrap(), desc: "exercised options for 2,709 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 1,547 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248825000058/" },
    ],
    career: &[
        Post { issuer: "KULICKE & SOFFA INDUSTRIES INC", issuer_cik: 56978, ticker: Some("KLIC"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2025, 8, 13).unwrap(), relationship: "director" },
        Post { issuer: "XILINX INC", issuer_cik: 743988, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), relationship: "director" },
        Post { issuer: "Mellanox Technologies, Ltd.", issuer_cik: 1356104, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 4, 27).unwrap(), relationship: "director" },
        Post { issuer: "InvenSense Inc", issuer_cik: 1294924, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 5, 18).unwrap(), relationship: "director" },
    ],
};

pub static P1182953: Person = Person {
    cik: 1182953,
    names: &["Victor Peng"],
    roles: &[
        Role { title: "President, Aecg", from: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), predecessor: None },
        Role { title: "President, Amd", from: chrono::NaiveDate::from_ymd_opt(2023, 5, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 18).unwrap(), desc: "exercised options for 148,923 shares; 73,838 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 22).unwrap(), desc: "exercised options for 104,001 shares; 51,565 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 25).unwrap(), desc: "27,728 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000076/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 12).unwrap(), desc: "exercised options for 30,489 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000116/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 22).unwrap(), desc: "exercised options for 28,839 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000060/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 12).unwrap(), desc: "exercised options for 30,491 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 6,517 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "exercised options for 28,840 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000044/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 12).unwrap(), desc: "exercised options for 30,490 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), desc: "exercised options for 10,921 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000141/" },
    ],
    career: &[
        Post { issuer: "MICROCHIP TECHNOLOGY INC", issuer_cik: 827054, ticker: Some("MCHP"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 17).unwrap(), relationship: "director" },
        Post { issuer: "RAMBUS INC", issuer_cik: 917273, ticker: Some("RMBS"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), relationship: "officer: President, AMD" },
        Post { issuer: "XILINX INC", issuer_cik: 743988, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 2, 14).unwrap(), relationship: "officer: Chief Executive Officer" },
        Post { issuer: "MIPS TECHNOLOGIES INC", issuer_cik: 1059786, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2004, 4, 30).unwrap(), relationship: "officer: Vice President of Engineering" },
    ],
};

pub static P1202358: Person = Person {
    cik: 1202358,
    names: &["Dermot Mark Durcan"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 5, 8).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2024, 5, 8).unwrap(), relationship: "director" },
        Post { issuer: "MICRON TECHNOLOGY INC", issuer_cik: 723125, ticker: Some("MU"), last: chrono::NaiveDate::from_ymd_opt(2016, 10, 19).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "Freescale Semiconductor, Ltd.", issuer_cik: 1392522, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 12, 7).unwrap(), relationship: "director" },
        Post { issuer: "MWI Veterinary Supply, Inc.", issuer_cik: 1323974, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 2, 23).unwrap(), relationship: "director" },
    ],
};

pub static P1273666: Person = Person {
    cik: 1273666,
    names: &["Harry A Wolin"],
    roles: &[
        Role { title: "SVP, Gc and Corporate Secretary", from: chrono::NaiveDate::from_ymd_opt(2018, 6, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), predecessor: None },
        Role { title: "SVP", from: chrono::NaiveDate::from_ymd_opt(2024, 3, 7).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 3, 7).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 1).unwrap(), desc: "sold 184,050 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000100/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 33,885 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000146/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 334,817 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 29).unwrap(), desc: "sold 391,046 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000169/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 26).unwrap(), desc: "exercised options for 44,642 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 6, 6).unwrap(), desc: "sold 202,667 shares; exercised options for 202,667 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 225,994 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 19).unwrap(), desc: "sold 57,325 shares; exercised options for 57,325 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000173/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 10).unwrap(), desc: "sold 153,984 shares; exercised options for 153,984 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 20,913 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000116/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 15).unwrap(), desc: "exercised options for 70,713 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 14,106 shares; 5,227 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000122/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 55,772 shares; 21,947 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000144/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 15).unwrap(), desc: "exercised options for 325,143 shares; 232,169 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 8,570 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000141/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 65,890 shares; 25,928 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "exercised options for 4,326 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 9).unwrap(), desc: "sold 74,473 shares; exercised options for 74,473 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 9).unwrap(), desc: "exercised options for 6,350 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 16).unwrap(), desc: "exercised options for 36,560 shares; 14,301 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000165/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), desc: "gave 18,330 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248823000179/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 7).unwrap(), desc: "sold 32,789 shares; exercised options for 32,789 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248824000036/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2024, 3, 7).unwrap(), relationship: "officer: SVP" },
    ],
};

pub static P1558880: Person = Person {
    cik: 1558880,
    names: &["Devinder Kumar"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 7).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), predecessor: None },
        Role { title: "EVP", from: chrono::NaiveDate::from_ymd_opt(2023, 2, 14).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 3, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 45,181 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000144/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 515,103 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000160/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 26).unwrap(), desc: "exercised options for 68,681 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000205/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), desc: "exercised options for 301,809 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000124/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 28,456 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000122/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 15).unwrap(), desc: "exercised options for 94,284 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 19,816 shares; 9,827 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 16).unwrap(), desc: "exercised options for 78,081 shares; 38,713 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000148/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 12,765 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 89,145 shares; 44,199 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000153/" },
    ],
    career: &[
        Post { issuer: "Sandisk Corp", issuer_cik: 2023554, ticker: Some("SNDK"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director" },
        Post { issuer: "CIENA CORP", issuer_cik: 936395, ticker: Some("CIEN"), last: chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2023, 3, 16).unwrap(), relationship: "officer: EVP" },
    ],
};

pub static P1321224: Person = Person {
    cik: 1321224,
    names: &["Rick Bergman"],
    roles: &[
        Role { title: "EVP, Computing and Graphics", from: chrono::NaiveDate::from_ymd_opt(2019, 8, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 2, 9).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 9).unwrap(), desc: "exercised options for 47,798 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248820000126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 9).unwrap(), desc: "exercised options for 51,355 shares; 25,258 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 54,327 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 16).unwrap(), desc: "exercised options for 96,897 shares; 48,042 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248822000151/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2023, 2, 9).unwrap(), relationship: "officer: EVP, Computing & Graphics" },
        Post { issuer: "MAXWELL TECHNOLOGIES INC", issuer_cik: 319815, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 5, 16).unwrap(), relationship: "director" },
        Post { issuer: "SYNAPTICS Inc", issuer_cik: 817720, ticker: Some("SYNA"), last: chrono::NaiveDate::from_ymd_opt(2019, 1, 31).unwrap(), relationship: "director, officer: President and CEO" },
    ],
};

pub static P1378427: Person = Person {
    cik: 1378427,
    names: &["John Edward Caldwell"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 5, 18).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 30).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248821000120/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2022, 5, 18).unwrap(), relationship: "director" },
    ],
};

pub static P1561348: Person = Person {
    cik: 1561348,
    names: &["Ahmed Yahia"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 5, 2).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), desc: "exercised options for 13,653 shares; 3,368 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 2, 20).unwrap(), desc: "sold 51,000 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 5, 2).unwrap(), desc: "exercised options for 18,084 shares; 6,692 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248819000051/" },
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2019, 5, 2).unwrap(), relationship: "director" },
    ],
};

pub static P1704268: Person = Person {
    cik: 1704268,
    names: &["Investment Co Pjsc Mubadala"],
    roles: &[
        Role { title: "10% owner", from: chrono::NaiveDate::from_ymd_opt(2018, 7, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 7, 30).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 7, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 2, 5).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 7, 30).unwrap(), desc: "sold 22,000,000 shares at $19.32", source: "https://www.sec.gov/Archives/edgar/data/2488/000094787118000617/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 2, 5).unwrap(), desc: "sold 34,906,166 shares at $23.43; 75,000,000 shares (code X)", source: "https://www.sec.gov/Archives/edgar/data/2488/000094787119000080/" },
    ],
    career: &[
        Post { issuer: "Endeavor Group Holdings, Inc.", issuer_cik: 1766363, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 3, 24).unwrap(), relationship: "other: See Remarks" },
        Post { issuer: "RECURSION PHARMACEUTICALS, INC.", issuer_cik: 1601830, ticker: Some("RXRX"), last: chrono::NaiveDate::from_ymd_opt(2023, 3, 2).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "Virgin Orbit Holdings, Inc.", issuer_cik: 1843388, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 12, 30).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2019, 2, 5).unwrap(), relationship: "director" },
    ],
};

pub static P1644651: Person = Person {
    cik: 1644651,
    names: &["James Robert Anderson"],
    roles: &[
        Role { title: "SVP and GM, Cg", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 8, 22).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 19).unwrap(), desc: "exercised options for 322,152 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000108/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 9).unwrap(), desc: "exercised options for 45,181 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "exercised options for 589,345 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000156/" },
    ],
    career: &[
        Post { issuer: "COHERENT CORP.", issuer_cik: 820318, ticker: Some("COHR"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap(), relationship: "director, officer: CEO" },
        Post { issuer: "APPLIED MATERIALS INC /DE", issuer_cik: 6951, ticker: Some("AMAT"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 12).unwrap(), relationship: "director" },
        Post { issuer: "ENTEGRIS INC", issuer_cik: 1101302, ticker: Some("ENTG"), last: chrono::NaiveDate::from_ymd_opt(2024, 7, 7).unwrap(), relationship: "director" },
        Post { issuer: "LATTICE SEMICONDUCTOR CORP", issuer_cik: 855658, ticker: Some("LSCC"), last: chrono::NaiveDate::from_ymd_opt(2024, 5, 22).unwrap(), relationship: "director, officer: President, CEO" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2018, 8, 22).unwrap(), relationship: "officer: SVP & GM, CG" },
    ],
};

pub static P1602378: Person = Person {
    cik: 1602378,
    names: &["Michael J Inglis"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2018, 5, 2).unwrap(), relationship: "director" },
    ],
};

pub static P1180443: Person = Person {
    cik: 1180443,
    names: &["Nicholas M Donofrio"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), desc: "exercised options for 13,653 shares", source: "https://www.sec.gov/Archives/edgar/data/2488/000000248818000060/" },
    ],
    career: &[
        Post { issuer: "Aptiv PLC", issuer_cik: 1521332, ticker: Some("APTV"), last: chrono::NaiveDate::from_ymd_opt(2022, 4, 26).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2018, 4, 26).unwrap(), relationship: "director" },
        Post { issuer: "INTERNATIONAL BUSINESS MACHINES CORP", issuer_cik: 51143, ticker: Some("IBM"), last: chrono::NaiveDate::from_ymd_opt(2008, 8, 6).unwrap(), relationship: "officer: Executive Vice President" },
        Post { issuer: "BANK OF NEW YORK CO INC", issuer_cik: 9626, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2007, 7, 1).unwrap(), relationship: "director" },
    ],
};
