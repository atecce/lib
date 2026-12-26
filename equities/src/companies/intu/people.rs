//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1990298, &P1412321, &P2080571, &P2146098, &P1184753, &P1209974, &P1334944, &P1587289, &P1622864, &P1712627, &P1828813, &P1911779, &P1987166, &P1240169, &P1749067, &P1209832, &P1773298, &P1310264, &P1578544, &P1748034, &P938861, &P1784171, &P1987167, &P1992041, &P1286631, &P1762736, &P1730247, &P1931906, &P1231878, &P1234665, &P1284323, &P1503870, &P1240237];

pub static P1990298: Person = Person {
    cik: 1990298,
    names: &["Anton Hanebrink"],
    roles: &[
        Role { title: "EVP, Corp Strategy and Dev", from: chrono::NaiveDate::from_ymd_opt(2025, 8, 8).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), desc: "exercised options for 402 shares; 204 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000199029825000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(), desc: "exercised options for 10,749 shares; 5,573 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000199029825000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 824 shares; 427 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043850/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 825 shares; 428 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000556/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 824 shares; 418 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023696/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 1,587 shares; 791 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047334/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 11).unwrap(), desc: "exercised options for 388 shares; 197 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026056892/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 5,247 shares; 2,721 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060560/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 665 shares; 345 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(), desc: "sold 23,870 shares at $0.28 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026080136/" },
    ],
    career: &[
        Post { issuer: "PubMatic, Inc.", issuer_cik: 1422930, ticker: Some("PUBM"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(), relationship: "director" },
    ],
};

pub static P1412321: Person = Person {
    cik: 1412321,
    names: &["Sasan K. Goodarzi", "Sasan K Goodarzi"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 834 shares; 434 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000017/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 824 shares; 306 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 968 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000146/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 33,979 shares; 16,848 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000225/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 838 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000243/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 22).unwrap(), desc: "sold 35,994 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321011561/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 1,725 shares; 879 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000459/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 1,715 shares; 617 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009366/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 5,581 shares; 2,708 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 25).unwrap(), desc: "sold 22,250 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322018828/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 1,368 shares; 1,368 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019223/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 1,894 shares; 958 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020438/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,896 shares; 957 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000248/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 1,889 shares; 670 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008413/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 4,669 shares; 2,308 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014320/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 31,358 shares; 17,507 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017688/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 2,546 shares; 1,265 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018754/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 6).unwrap(), desc: "sold 93,641 shares at $2.45; exercised options for 78,170 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323022248/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 8).unwrap(), desc: "exercised options for 1,374 shares; 1,374 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323022419/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 2,621 shares; 1,338 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000077/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 2,611 shares; 1,085 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007861/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 5,979 shares; 2,906 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019296/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 43,870 shares; 20,831 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022850/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 2,539 shares; 1,255 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042243/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 12).unwrap(), desc: "exercised options for 930 shares; 930 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024051565/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 30).unwrap(), desc: "sold 74,700 shares at $0.84; exercised options for 13,628 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 30).unwrap(), desc: "sold 75,300 shares at $2.53; exercised options for 79,150 shares; 2,057 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000067/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 2).unwrap(), desc: "sold 26,562 shares at $9.42; exercised options for 26,562 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000631/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 3,343 shares; 1,656 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016534/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 3,346 shares; 1,658 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034350/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(), desc: "exercised options for 19,460 shares; 9,357 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141232125000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 2,382 shares; 1,186 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043864/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 11).unwrap(), desc: "exercised options for 907 shares; 907 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025057196/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 4,095 shares; 2,028 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000596/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 7).unwrap(), desc: "sold 41,000 shares at $0.64 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026001365/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 3,243 shares; 1,278 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023706/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 3,239 shares; 1,607 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047356/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 26,189 shares; 12,377 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060569/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 2,544 shares; 1,258 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), desc: "exercised options for 567 shares; 567 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026078942/" },
    ],
    career: &[
        Post { issuer: "Marvell Technology, Inc.", issuer_cik: 1835632, ticker: Some("MRVL"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 12).unwrap(), relationship: "director" },
        Post { issuer: "Atlassian Corp", issuer_cik: 1650372, ticker: Some("TEAM"), last: chrono::NaiveDate::from_ymd_opt(2025, 12, 2).unwrap(), relationship: "director" },
    ],
};

pub static P2080571: Person = Person {
    cik: 2080571,
    names: &["Caryl Lyn Hilliard"],
    roles: &[
        Role { title: "EVP, People and Places", from: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), predecessor: Some(&P1286631) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), desc: "exercised options for 217 shares; 105 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000208057125000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(), desc: "exercised options for 3,633 shares; 1,802 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000208057125000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 321 shares; 165 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043855/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 11).unwrap(), desc: "exercised options for 130 shares; 130 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025057198/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 620 shares; 318 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000561/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 469 shares; 212 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023698/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 470 shares; 209 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047342/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 11).unwrap(), desc: "exercised options for 213 shares; 90 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026056894/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 2,166 shares; 958 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060562/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 347 shares; 178 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), desc: "exercised options for 133 shares; 133 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026078930/" },
    ],
    career: &[
    ],
};

pub static P2146098: Person = Person {
    cik: 2146098,
    names: &["Tyler Ralph Cozzens"],
    roles: &[
        Role { title: "EVP, Gen. Counsel and Corp. Sec.", from: chrono::NaiveDate::from_ymd_opt(2026, 8, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), predecessor: Some(&P1749067) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 11).unwrap(), desc: "exercised options for 173 shares; 56 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026056890/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 1,859 shares; 768 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060567/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 251 shares; 124 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065126/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), desc: "exercised options for 106 shares; 106 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026078936/" },
    ],
    career: &[
    ],
};

pub static P1184753: Person = Person {
    cik: 1184753,
    names: &["Richard L. Dalzell", "Richard L Dalzell"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), desc: "exercised options for 7,833 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322001497/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 19).unwrap(), desc: "exercised options for 1,710 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001265/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 20).unwrap(), desc: "exercised options for 3,925 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001299/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 4).unwrap(), desc: "exercised options for 141 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000120919123028011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 27).unwrap(), desc: "exercised options for 126 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323015528/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 1).unwrap(), desc: "exercised options for 126 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323020003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 18).unwrap(), desc: "exercised options for 1,358 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 3).unwrap(), desc: "exercised options for 123 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324009468/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 25).unwrap(), desc: "exercised options for 109 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924020272/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 31).unwrap(), desc: "exercised options for 119 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024045079/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 24).unwrap(), desc: "exercised options for 903 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025002796/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 8).unwrap(), desc: "sold 666 shares at $783.62 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034665/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 10).unwrap(), desc: "sold 333 shares at $768.43 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034744/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 9).unwrap(), desc: "sold 999 shares at $446.23 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000118475325000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 9).unwrap(), desc: "sold 666 shares at $653.68 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025056377/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 11).unwrap(), desc: "sold 333 shares at $659.95 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025056813/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 776 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003435/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(), desc: "sold 999 shares at $457.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026017427/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 7).unwrap(), desc: "exercised options for 77 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026033698/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 9).unwrap(), desc: "sold 1,004 shares at $288.29 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026042587/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 16).unwrap(), desc: "sold 284 shares at $282.20 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026044071/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 23).unwrap(), desc: "sold 284 shares at $262.32 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026045254/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 30).unwrap(), desc: "exercised options for 58 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026051432/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 8).unwrap(), desc: "sold 285 shares at $325.36 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026061198/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 22).unwrap(), desc: "exercised options for 52 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026067097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(), desc: "sold 110 shares at $271.89 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026075841/" },
    ],
    career: &[
        Post { issuer: "TWILIO INC", issuer_cik: 1447669, ticker: Some("TWLO"), last: chrono::NaiveDate::from_ymd_opt(2023, 6, 12).unwrap(), relationship: "director" },
        Post { issuer: "AOL Inc.", issuer_cik: 1468516, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 6, 23).unwrap(), relationship: "director" },
        Post { issuer: "AMAZON COM INC", issuer_cik: 1018724, ticker: Some("AMZN"), last: chrono::NaiveDate::from_ymd_opt(2007, 11, 8).unwrap(), relationship: "officer: Senior Vice President" },
    ],
};

pub static P1209974: Person = Person {
    cik: 1209974,
    names: &["Thomas Szkutak", "Thomas J Szkutak"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 19).unwrap(), desc: "exercised options for 1,676 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001266/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 4).unwrap(), desc: "exercised options for 112 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000120919123028015/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 27).unwrap(), desc: "exercised options for 100 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323015531/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 1).unwrap(), desc: "exercised options for 100 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323020004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 18).unwrap(), desc: "exercised options for 1,331 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 3).unwrap(), desc: "exercised options for 100 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324009472/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 25).unwrap(), desc: "exercised options for 89 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924020274/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 31).unwrap(), desc: "exercised options for 98 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024045081/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 24).unwrap(), desc: "exercised options for 990 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025002818/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 8).unwrap(), desc: "exercised options for 90 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025024751/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 31).unwrap(), desc: "exercised options for 82 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025037098/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 30).unwrap(), desc: "exercised options for 80 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025048454/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 761 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003456/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 7).unwrap(), desc: "exercised options for 63 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026033701/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 30).unwrap(), desc: "exercised options for 48 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026051443/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 22).unwrap(), desc: "exercised options for 43 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026067095/" },
    ],
    career: &[
        Post { issuer: "Zendesk, Inc.", issuer_cik: 1463172, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 8, 15).unwrap(), relationship: "director" },
        Post { issuer: "ATHENAHEALTH INC", issuer_cik: 1131096, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 2, 11).unwrap(), relationship: "director" },
        Post { issuer: "AMAZON COM INC", issuer_cik: 1018724, ticker: Some("AMZN"), last: chrono::NaiveDate::from_ymd_opt(2015, 5, 15).unwrap(), relationship: "officer: Senior Vice President and CFO" },
    ],
};

pub static P1334944: Person = Person {
    cik: 1334944,
    names: &["William R. McDermott", "William R Mcdermott"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 8, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ServiceNow, Inc.", issuer_cik: 1373715, ticker: Some("NOW"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(), relationship: "director, officer: Chairman & CEO" },
        Post { issuer: "Figma, Inc.", issuer_cik: 1579878, ticker: Some("FIG"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 2).unwrap(), relationship: "director" },
        Post { issuer: "Fisker Inc./DE", issuer_cik: 1720990, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), relationship: "director" },
        Post { issuer: "Under Armour, Inc.", issuer_cik: 1336917, ticker: Some("UAA"), last: chrono::NaiveDate::from_ymd_opt(2020, 1, 2).unwrap(), relationship: "director" },
        Post { issuer: "SecureWorks Corp", issuer_cik: 1468666, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(), relationship: "director" },
        Post { issuer: "ANSYS INC", issuer_cik: 1013462, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 10, 31).unwrap(), relationship: "director" },
        Post { issuer: "PAETEC Holding Corp.", issuer_cik: 1372041, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 11, 30).unwrap(), relationship: "director" },
    ],
};

pub static P1587289: Person = Person {
    cik: 1587289,
    names: &["Eve Burton", "Eve B Burton"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 20).unwrap(), desc: "exercised options for 4,539 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001300/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 7).unwrap(), desc: "sold 4,539 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323006313/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 19).unwrap(), desc: "exercised options for 2,988 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 19).unwrap(), desc: "sold 2,988 shares at $649.87", source: "https://www.sec.gov/Archives/edgar/data/896878/000158728924000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 19).unwrap(), desc: "exercised options for 1,702 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025002193/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 20).unwrap(), desc: "sold 1,702 shares at $600.00", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025014365/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 4).unwrap(), desc: "exercised options for 135 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025022768/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 25).unwrap(), desc: "exercised options for 120 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025036511/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 31).unwrap(), desc: "exercised options for 120 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025049047/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 18).unwrap(), desc: "exercised options for 1,352 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026002894/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 3).unwrap(), desc: "exercised options for 118 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026030785/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 24).unwrap(), desc: "exercised options for 105 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026050300/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 31).unwrap(), desc: "exercised options for 115 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026069557/" },
    ],
    career: &[
        Post { issuer: "AOL Inc.", issuer_cik: 1468516, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 6, 23).unwrap(), relationship: "director" },
    ],
};

pub static P1622864: Person = Person {
    cik: 1622864,
    names: &["Forrest Eugene Norrod"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2024, 7, 25).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ADVANCED MICRO DEVICES INC", issuer_cik: 2488, ticker: Some("AMD"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "officer: EVP,Networking & Systems Strat" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director" },
    ],
};

pub static P1712627: Person = Person {
    cik: 1712627,
    names: &["Deborah Liu"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 30).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 17).unwrap(), desc: "82 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000245/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 21).unwrap(), desc: "exercised options for 1,359 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016676/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 18).unwrap(), desc: "exercised options for 1,215 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001134/" },
    ],
    career: &[
    ],
};

pub static P1828813: Person = Person {
    cik: 1828813,
    names: &["Tekedra Mawakana"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 10, 19).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 19).unwrap(), desc: "exercised options for 194 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025045696/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 694 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003441/" },
    ],
    career: &[
    ],
};

pub static P1911779: Person = Person {
    cik: 1911779,
    names: &["Lauren Hotz", "Lauren D Hotz"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), predecessor: Some(&P1240237) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 256 shares; 95 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009367/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 535 shares; 188 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016103/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 40 shares; 14 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017687/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 238 shares; 85 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020433/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 1).unwrap(), desc: "sold 400 shares; exercised options for 387 shares; 134 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322023269/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 240 shares; 85 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000245/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 1).unwrap(), desc: "exercised options for 96 shares; 40 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323005640/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 7).unwrap(), desc: "sold 500 shares at $413.16", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323006312/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 239 shares; 85 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008419/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(), desc: "exercised options for 97 shares; 34 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323012871/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 824 shares; 289 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014321/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 14).unwrap(), desc: "exercised options for 38 shares; 14 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016565/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 96 shares; 56 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017698/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 6).unwrap(), desc: "sold 550 shares at $549.42", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017810/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 316 shares; 160 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018954/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(), desc: "exercised options for 97 shares; 49 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323021910/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 320 shares; 161 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000072/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 26).unwrap(), desc: "sold 745 shares at $655.13", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324004663/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), desc: "exercised options for 96 shares; 40 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324005275/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 318 shares; 113 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007830/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), desc: "exercised options for 97 shares; 34 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924015392/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 708 shares; 248 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019283/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 13).unwrap(), desc: "exercised options for 32 shares; 11 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924021359/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 96 shares; 45 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022839/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 311 shares; 154 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042239/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), desc: "exercised options for 97 shares; 48 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024049770/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 313 shares; 155 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000322/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 10).unwrap(), desc: "sold 1,078 shares at $619.28", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025001386/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(), desc: "exercised options for 96 shares; 39 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025009939/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 312 shares; 109 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016562/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(), desc: "exercised options for 97 shares; 34 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028927/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 27).unwrap(), desc: "sold 1,738 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025033393/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 664 shares; 230 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034298/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), desc: "exercised options for 70 shares; 34 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000191177925000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(), desc: "exercised options for 1,374 shares; 681 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000191177925000009/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 329 shares; 163 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043857/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(), desc: "exercised options for 97 shares; 48 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025054558/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 331 shares; 164 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000571/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 330 shares; 121 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023701/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 652 shares; 348 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047345/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 27).unwrap(), desc: "sold 907 shares at $322.72", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026059416/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 2,019 shares; 1,063 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060558/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 1,396 shares; 735 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065132/" },
    ],
    career: &[
    ],
};

pub static P1987166: Person = Person {
    cik: 1987166,
    names: &["Sandeep S. Aujla", "Sandeep Aujla"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), predecessor: Some(&P1730247) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), desc: "exercised options for 404 shares; 197 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016562/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), desc: "sold 10,836 shares at $4.98; exercised options for 10,732 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017292/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 4,950 shares; 2,407 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017689/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), desc: "sold 2,373 shares at $547.55 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017808/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 2,857 shares; 1,468 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018751/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 3).unwrap(), desc: "sold 696 shares at $511.29 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323019022/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(), desc: "sold 34 shares at $568.62; exercised options for 140 shares; 72 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323021905/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 20).unwrap(), desc: "gave 350 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323022983/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 2,857 shares; 1,372 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000069/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(), desc: "exercised options for 24 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000507/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), desc: "exercised options for 140 shares; 72 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324005273/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 2,857 shares; 1,468 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007831/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 28).unwrap(), desc: "sold 1,415 shares at $604.58 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924014813/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "sold 1,061 shares at $651.27; exercised options for 4,243 shares; 2,181 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019293/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 13).unwrap(), desc: "exercised options for 258 shares; 129 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924021355/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 26).unwrap(), desc: "sold 32 shares at $622.55 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022315/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "sold 862 shares at $621.03; exercised options for 2,615 shares; 1,343 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022824/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "sold 775 shares at $601.31; exercised options for 3,100 shares; 1,592 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042241/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 10).unwrap(), desc: "sold 4,000 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042748/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 3,100 shares; 1,499 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000356/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 3).unwrap(), desc: "sold 109 shares at $628.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000628/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 8).unwrap(), desc: "sold 1,300 shares at $626.42", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025001150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 3,100 shares; 1,592 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000198716625000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 27).unwrap(), desc: "sold 16,061 shares at $54.95; exercised options for 14,068 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028369/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "sold 1,618 shares at $773.90; exercised options for 4,499 shares; 2,310 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034279/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 3).unwrap(), desc: "sold 2,591 shares; exercised options for 2,591 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034527/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), desc: "exercised options for 210 shares; 105 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000198716625000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 25).unwrap(), desc: "sold 42 shares at $664.99 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588925023018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 3,360 shares; 1,725 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043853/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 3).unwrap(), desc: "sold 1,170 shares at $677.06 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025044547/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 19).unwrap(), desc: "sold 1,098 shares at $675.00", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025058347/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 3,361 shares; 1,688 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000521/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(), desc: "sold 1,335 shares at $629.46 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026001017/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 3,360 shares; 1,725 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023690/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 1,857 shares; 954 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047331/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 8, 11).unwrap(), desc: "exercised options for 240 shares; 120 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026056888/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), desc: "exercised options for 7,215 shares; 3,705 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026060564/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), desc: "exercised options for 985 shares; 506 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026065124/" },
    ],
    career: &[
    ],
};

pub static P1240169: Person = Person {
    cik: 1240169,
    names: &["Adena Friedman", "Adena T Friedman"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2026, 8, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 8, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
    ],
};

pub static P1749067: Person = Person {
    cik: 1749067,
    names: &["Kerry J Mclean"],
    roles: &[
        Role { title: "EVP, Gen. Counsel and Corp Sec.", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), predecessor: None },
        Role { title: "EVP, Gen. Counsel and Corp. Sec.", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 29).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), predecessor: None },
        Role { title: "EVP, Gen. Counsel and Corp.sec.", from: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "exercised options for 332 shares; 332 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000241/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 29).unwrap(), desc: "sold 4,093 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000247/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 923 shares; 459 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000013/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 663 shares; 229 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000085/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 663 shares; 230 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000148/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 347 shares; 166 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000189/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 8,924 shares; 4,282 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000227/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 665 shares; 331 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000245/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 17).unwrap(), desc: "exercised options for 357 shares; 357 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321013317/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 1,020 shares; 509 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000387/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 841 shares; 292 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009369/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 842 shares; 293 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016104/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 257 shares; 123 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017685/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 6,435 shares; 3,084 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 627 shares; 312 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020435/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 14).unwrap(), desc: "sold 9,000 shares at $428.00; exercised options for 9,000 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322023939/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 16).unwrap(), desc: "exercised options for 320 shares; 320 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322024232/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,113 shares; 554 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000244/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 869 shares; 302 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008421/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 870 shares; 303 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014318/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), desc: "exercised options for 265 shares; 127 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016567/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 11,610 shares; 6,052 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017693/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), desc: "sold 10,237 shares; exercised options for 10,237 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017811/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 680 shares; 338 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018755/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 8).unwrap(), desc: "exercised options for 228 shares; 228 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323022421/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 1,152 shares; 573 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000073/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 2, 27).unwrap(), desc: "sold 3,692 shares at $663.84; exercised options for 3,692 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324004664/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 915 shares; 456 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007827/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 916 shares; 457 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019287/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 26).unwrap(), desc: "gave 1,602 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022416/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "sold 11,079 shares; exercised options for 16,121 shares; 2,410 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022845/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 658 shares; 326 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042235/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 6).unwrap(), desc: "sold 17,141 shares at $19.04; exercised options for 13,350 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024050617/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 12).unwrap(), desc: "exercised options for 263 shares; 263 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024051563/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 1,058 shares; 525 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000315/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 857 shares; 298 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016555/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 27).unwrap(), desc: "sold 16,700 shares at $37.91; exercised options for 16,700 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028372/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 859 shares; 426 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034334/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 12).unwrap(), desc: "exercised options for 363 shares; 173 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000174906725000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(), desc: "exercised options for 7,267 shares; 3,478 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000174906725000009/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), desc: "exercised options for 679 shares; 337 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025043859/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 11).unwrap(), desc: "exercised options for 244 shares; 244 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025057194/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "exercised options for 1,021 shares; 507 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000581/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), desc: "exercised options for 849 shares; 302 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026023704/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(), desc: "exercised options for 850 shares; 294 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026047350/" },
    ],
    career: &[
    ],
};

pub static P1209832: Person = Person {
    cik: 1209832,
    names: &["Vasant Prabhu", "Vasant M Prabhu"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2024, 5, 3).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 5, 22).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 5, 22).unwrap(), desc: "bought 1,750 shares at $309.52", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026038218/" },
    ],
    career: &[
        Post { issuer: "Kenvue Inc.", issuer_cik: 1944048, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(), relationship: "director" },
        Post { issuer: "VISA INC.", issuer_cik: 1403161, ticker: Some("V"), last: chrono::NaiveDate::from_ymd_opt(2023, 4, 27).unwrap(), relationship: "officer: VICE CHAIR, CFO" },
        Post { issuer: "MATTEL INC /DE/", issuer_cik: 63276, ticker: Some("MAT"), last: chrono::NaiveDate::from_ymd_opt(2020, 5, 19).unwrap(), relationship: "director" },
        Post { issuer: "KNIGHT RIDDER INC", issuer_cik: 205520, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 6, 27).unwrap(), relationship: "director" },
    ],
};

pub static P1773298: Person = Person {
    cik: 1773298,
    names: &["Eric S. Yuan"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2023, 5, 5).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 23).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "ServiceNow, Inc.", issuer_cik: 1373715, ticker: Some("NOW"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(), relationship: "director" },
    ],
};

pub static P1310264: Person = Person {
    cik: 1310264,
    names: &["Suzanne Nora Johnson", "Johnson Suzanne M Nora"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), desc: "exercised options for 2,777 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000036/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), desc: "exercised options for 2,220 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322001495/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 19).unwrap(), desc: "exercised options for 1,550 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001267/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 18).unwrap(), desc: "exercised options for 1,215 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 24).unwrap(), desc: "exercised options for 903 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025002801/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 3,419 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003444/" },
    ],
    career: &[
        Post { issuer: "NVIDIA CORP", issuer_cik: 1045810, ticker: Some("NVDA"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 10).unwrap(), relationship: "director" },
        Post { issuer: "PFIZER INC", issuer_cik: 78003, ticker: Some("PFE"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 23).unwrap(), relationship: "director" },
        Post { issuer: "VISA INC.", issuer_cik: 1403161, ticker: Some("V"), last: chrono::NaiveDate::from_ymd_opt(2022, 1, 25).unwrap(), relationship: "director" },
    ],
};

pub static P1578544: Person = Person {
    cik: 1578544,
    names: &["Raul Vazquez"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 5).unwrap(), desc: "exercised options for 2,689 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 25).unwrap(), desc: "sold 1,100 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), desc: "exercised options for 2,220 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322001499/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 23).unwrap(), desc: "sold 1,790 shares at $390.37", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322015469/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 19).unwrap(), desc: "exercised options for 1,550 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001268/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 5).unwrap(), desc: "sold 1,938 shares at $516.52", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323019115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 22).unwrap(), desc: "sold 1,631 shares at $622.92", source: "https://www.sec.gov/Archives/edgar/data/896878/000120919123059632/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 18).unwrap(), desc: "exercised options for 1,215 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324001128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 24).unwrap(), desc: "exercised options for 903 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025002822/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 347 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003463/" },
    ],
    career: &[
        Post { issuer: "Oportun Financial Corp", issuer_cik: 1538716, ticker: Some("OPRT"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "STAPLES INC", issuer_cik: 791519, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 6, 3).unwrap(), relationship: "director" },
    ],
};

pub static P1748034: Person = Person {
    cik: 1748034,
    names: &["Ryan Roslansky"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2023, 5, 5).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 22).unwrap(), desc: "exercised options for 1,294 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026003454/" },
    ],
    career: &[
        Post { issuer: "GoDaddy Inc.", issuer_cik: 1609711, ticker: Some("GDDY"), last: chrono::NaiveDate::from_ymd_opt(2022, 6, 1).unwrap(), relationship: "director" },
    ],
};

pub static P938861: Person = Person {
    cik: 938861,
    names: &["Scott D. Cook", "Scott D Cook"],
    roles: &[
        Role { title: "Chair of Exec. Committee", from: chrono::NaiveDate::from_ymd_opt(2021, 3, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 3, 9).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 3, 9).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 1, 8).unwrap(), predecessor: None },
        Role { title: "Chair of The Exec. Committee", from: chrono::NaiveDate::from_ymd_opt(2022, 11, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 5, 30).unwrap(), predecessor: None },
        Role { title: "Founder", from: chrono::NaiveDate::from_ymd_opt(2024, 6, 10).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 6, 9).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 9).unwrap(), desc: "gave 250,000 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000068/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 28).unwrap(), desc: "sold 150,000 shares at $13.58 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924014954/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 30).unwrap(), desc: "sold 14,748 shares at $19.82 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924015097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 10).unwrap(), desc: "sold 177,309 shares at $0.67 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924016588/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 26).unwrap(), desc: "sold 81,449 shares at $1.54 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022418/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 17).unwrap(), desc: "sold 77,461 shares at $1.66 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024040961/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 25).unwrap(), desc: "sold 78,164 shares at $0.81 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024049408/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 18).unwrap(), desc: "sold 73,655 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024052216/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 27).unwrap(), desc: "sold 75,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025009519/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 2, 28).unwrap(), desc: "sold 6,446 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025009522/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 10).unwrap(), desc: "sold 75,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025012371/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 11).unwrap(), desc: "sold 8,963 shares at $6.63 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025012376/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 27).unwrap(), desc: "sold 72,442 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028385/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 9).unwrap(), desc: "sold 62,816 shares at $1.23 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025030583/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 25).unwrap(), desc: "sold 529 shares at $664.99 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588925023021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 3).unwrap(), desc: "sold 43,868 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025055638/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 4).unwrap(), desc: "sold 150,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025055643/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 8).unwrap(), desc: "sold 149,095 shares at $1.44 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025056339/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 29).unwrap(), desc: "sold 75,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025059105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 30).unwrap(), desc: "sold 75,000 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025059252/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "sold 1,402 shares at $668.02 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026000183/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 1, 8).unwrap(), desc: "gave 30,750 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828026001647/" },
    ],
    career: &[
        Post { issuer: "EBAY INC", issuer_cik: 1065088, ticker: Some("EBAY"), last: chrono::NaiveDate::from_ymd_opt(2015, 6, 30).unwrap(), relationship: "director" },
    ],
};

pub static P1784171: Person = Person {
    cik: 1784171,
    names: &["Marianna Tessel"],
    roles: &[
        Role { title: "CTO", from: chrono::NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), predecessor: None },
        Role { title: "EVP, Sbseg", from: chrono::NaiveDate::from_ymd_opt(2023, 9, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap(), predecessor: Some(&P1762736) },
        Role { title: "EVP, Gbsg", from: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 7, 24).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(), desc: "exercised options for 402 shares; 200 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000216/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 607 shares; 302 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000014/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 1).unwrap(), desc: "exercised options for 402 shares; 152 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 608 shares; 211 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 1).unwrap(), desc: "exercised options for 401 shares; 139 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000095/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 2,561 shares; 1,138 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 29).unwrap(), desc: "exercised options for 402 shares; 200 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000171/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 542 shares; 263 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000194/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 4,631 shares; 2,297 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000230/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 1,096 shares; 544 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000249/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 1).unwrap(), desc: "exercised options for 402 shares; 200 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321010201/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "sold 4,992 shares; exercised options for 1,095 shares; 544 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000390/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 1).unwrap(), desc: "exercised options for 402 shares; 148 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322002446/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 1,096 shares; 381 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009371/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 5, 1).unwrap(), desc: "exercised options for 401 shares; 139 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322011474/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 2,406 shares; 1,172 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 1).unwrap(), desc: "exercised options for 402 shares; 200 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 520 shares; 252 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017695/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 17,262 shares; 8,560 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 1,315 shares; 654 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020436/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 11, 1).unwrap(), desc: "exercised options for 402 shares; 200 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322021484/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,315 shares; 653 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000234/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 1).unwrap(), desc: "exercised options for 402 shares; 152 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323002087/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 3).unwrap(), desc: "sold 1,744 shares; exercised options for 1,744 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323006106/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 1,314 shares; 537 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008422/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 3,058 shares; 1,518 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014319/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), desc: "exercised options for 688 shares; 356 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016568/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 29).unwrap(), desc: "sold 7,310 shares at $24.10; exercised options for 6,978 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017295/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 22,852 shares; 10,819 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017696/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 11).unwrap(), desc: "sold 8,702 shares at $552.63", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017985/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 1,250 shares; 660 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018757/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 1,251 shares; 661 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000075/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 1,251 shares; 473 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007820/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 3,077 shares; 1,581 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019289/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 9,589 shares; 5,049 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022836/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 1,219 shares; 642 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042229/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 1,218 shares; 641 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000319/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 21).unwrap(), desc: "sold 7,385 shares; exercised options for 7,385 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025014584/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 1,218 shares; 641 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016530/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 3).unwrap(), desc: "sold 34,329 shares; exercised options for 34,329 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025029731/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 2,868 shares; 1,510 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034342/" },
    ],
    career: &[
        Post { issuer: "CISCO SYSTEMS, INC.", issuer_cik: 858877, ticker: Some("CSCO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "director" },
    ],
};

pub static P1987167: Person = Person {
    cik: 1987167,
    names: &["Mark Notarainni", "Mark P. Notarainni"],
    roles: &[
        Role { title: "EVP, Consumer Group", from: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 7, 24).unwrap(), predecessor: Some(&P1931906) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), desc: "sold 7,849 shares at $1.33; exercised options for 6,876 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017294/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 14,433 shares; 7,274 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017695/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), desc: "sold 7,274 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017812/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 713 shares; 355 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018756/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 3).unwrap(), desc: "sold 358 shares at $511.29 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323019023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 713 shares; 356 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000074/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(), desc: "exercised options for 357 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000508/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 713 shares; 248 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007817/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 5, 28).unwrap(), desc: "sold 465 shares at $604.58 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924014815/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "sold 1,431 shares at $651.09; exercised options for 1,973 shares; 857 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019281/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 5,230 shares; 2,594 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022848/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 719 shares; 357 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042237/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 5).unwrap(), desc: "sold 9,810 shares at $45.88; exercised options for 9,810 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024050513/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 5).unwrap(), desc: "sold 3,649 shares at $104.87 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024050516/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 720 shares; 357 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000317/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 3).unwrap(), desc: "sold 363 shares at $628.50 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000626/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 719 shares; 250 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016540/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 27).unwrap(), desc: "sold 469 shares at $725.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028365/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "sold 1,147 shares; exercised options for 2,068 shares; 921 shares withheld for taxes (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034346/" },
    ],
    career: &[
    ],
};

pub static P1992041: Person = Person {
    cik: 1992041,
    names: &["Alex G. Balazs"],
    roles: &[
        Role { title: "CTO", from: chrono::NaiveDate::from_ymd_opt(2023, 9, 29).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 7, 24).unwrap(), predecessor: Some(&P1784171) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 29).unwrap(), desc: "sold 2,307 shares at $523.58; exercised options for 401 shares; 213 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018752/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(), desc: "exercised options for 84 shares; 45 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323021908/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 401 shares; 213 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000070/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 9).unwrap(), desc: "sold 3,964 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000749/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), desc: "exercised options for 84 shares; 48 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324005274/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 20).unwrap(), desc: "sold 280 shares at $636.38", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324006939/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 401 shares; 205 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007825/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 1,284 shares; 657 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019285/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 4,474 shares; 2,356 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022847/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 10).unwrap(), desc: "sold 2,941 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000199204124000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 518 shares; 273 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042231/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), desc: "exercised options for 464 shares; 244 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024049772/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 12).unwrap(), desc: "sold 23,810 shares; exercised options for 23,810 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024051269/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 518 shares; 273 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000336/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(), desc: "exercised options for 465 shares; 242 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025009931/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 518 shares; 262 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016568/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(), desc: "exercised options for 464 shares; 235 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028925/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 5).unwrap(), desc: "sold 1,459 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025029719/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 1,818 shares; 956 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034288/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 8).unwrap(), desc: "sold 882 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034651/" },
    ],
    career: &[
    ],
};

pub static P1286631: Person = Person {
    cik: 1286631,
    names: &["Laura A. Fennell", "Laura A Fennell"],
    roles: &[
        Role { title: "EVP, People and Places", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "exercised options for 642 shares; 642 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000240/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 1,592 shares; 791 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 1,207 shares; 418 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000077/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 1,207 shares; 443 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000144/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 999 shares; 476 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000185/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 17,832 shares; 8,557 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000219/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 1,206 shares; 599 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000252/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 17).unwrap(), desc: "exercised options for 610 shares; 610 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321013308/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 1,713 shares; 851 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000377/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 5).unwrap(), desc: "sold 15,000 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000726/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 2).unwrap(), desc: "sold 59,286 shares at $1.61; exercised options for 51,786 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322006925/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 1,458 shares; 724 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009359/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 23).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322015468/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 1,461 shares; 726 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 772 shares; 368 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017692/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 12,872 shares; 6,168 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019224/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 1,026 shares; 510 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020432/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 16).unwrap(), desc: "exercised options for 492 shares; 492 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322024231/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,898 shares; 942 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000241/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 1,461 shares; 507 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008412/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 1,463 shares; 618 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014316/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 3).unwrap(), desc: "sold 53,741 shares; exercised options for 53,741 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014547/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), desc: "exercised options for 674 shares; 321 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016564/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 17,417 shares; 9,080 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017691/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), desc: "exercised options for 1,074 shares; 534 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323018753/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 8).unwrap(), desc: "exercised options for 370 shares; 370 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323022420/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), desc: "exercised options for 1,797 shares; 893 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000071/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), desc: "sold 29,543 shares; exercised options for 29,543 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324000717/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), desc: "exercised options for 1,435 shares; 714 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299324007826/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), desc: "exercised options for 1,436 shares; 714 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924019291/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 8, 13).unwrap(), desc: "exercised options for 476 shares; 226 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924021357/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), desc: "exercised options for 7,143 shares; 3,414 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000141588924022849/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 20).unwrap(), desc: "sold 30,159 shares; exercised options for 26,700 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024041239/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "exercised options for 1,050 shares; 521 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024042233/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 10).unwrap(), desc: "sold 7,700 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024050826/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 12).unwrap(), desc: "exercised options for 438 shares; 438 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828024051567/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), desc: "exercised options for 1,749 shares; 867 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025000325/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 7).unwrap(), desc: "sold 4,788 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025001012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 24).unwrap(), desc: "sold 8,163 shares at $612.46", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025014823/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), desc: "exercised options for 1,399 shares; 485 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025016575/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 27).unwrap(), desc: "sold 41,234 shares at $23.92; exercised options for 41,234 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028360/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 29).unwrap(), desc: "sold 25,648 shares at $44.36; exercised options for 25,648 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025028608/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(), desc: "exercised options for 1,400 shares; 694 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000162828025034296/" },
    ],
    career: &[
    ],
};

pub static P1762736: Person = Person {
    cik: 1762736,
    names: &["James Alexander Chriss"],
    roles: &[
        Role { title: "EVP, Sbseg", from: chrono::NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), predecessor: None },
        Role { title: "Executive Vice President", from: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(), desc: "exercised options for 576 shares; 286 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000215/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 23).unwrap(), desc: "sold 587 shares at $348.07", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000226/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "sold 298 shares at $379.23; exercised options for 593 shares; 295 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 1).unwrap(), desc: "exercised options for 576 shares; 212 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000042/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 25).unwrap(), desc: "sold 364 shares at $407.38", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000061/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 594 shares; 206 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000075/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 1).unwrap(), desc: "exercised options for 575 shares; 199 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000094/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 27).unwrap(), desc: "sold 764 shares at $435.69", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000119/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 2,033 shares; 917 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 29).unwrap(), desc: "exercised options for 576 shares; 286 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000156/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 574 shares; 279 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000181/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 26).unwrap(), desc: "sold 1,701 shares at $553.10", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 31).unwrap(), desc: "sold 33,509 shares at $20.70; exercised options for 35,501 shares; 1,992 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000215/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 952 shares; 473 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000237/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 1).unwrap(), desc: "exercised options for 576 shares; 286 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321010199/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 22).unwrap(), desc: "sold 769 shares at $669.88", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321011557/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "sold 479 shares at $631.47; exercised options for 953 shares; 474 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000373/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 1).unwrap(), desc: "exercised options for 576 shares; 208 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322002442/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 2, 28).unwrap(), desc: "sold 368 shares at $478.84", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322006212/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 953 shares; 331 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009356/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 5, 1).unwrap(), desc: "exercised options for 576 shares; 214 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322011464/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 5, 26).unwrap(), desc: "sold 984 shares at $386.29", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322013763/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 2,263 shares; 1,124 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016102/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 1).unwrap(), desc: "exercised options for 576 shares; 286 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 586 shares; 285 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017694/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 25).unwrap(), desc: "sold 1,071 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322018824/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 17,262 shares; 8,560 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 2).unwrap(), desc: "sold 8,702 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019272/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 1,186 shares; 590 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020430/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 11, 1).unwrap(), desc: "exercised options for 576 shares; 286 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322021483/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 1).unwrap(), desc: "sold 1,545 shares at $407.89", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322023270/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,187 shares; 590 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000212/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 9).unwrap(), desc: "sold 597 shares at $400.00", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000765/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 1).unwrap(), desc: "exercised options for 576 shares; 314 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323002086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 27).unwrap(), desc: "sold 262 shares at $421.38", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323005175/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 1,185 shares; 622 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008407/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 25).unwrap(), desc: "sold 563 shares at $418.40 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323012419/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 2,929 shares; 1,535 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014314/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 3).unwrap(), desc: "sold 1,394 shares at $452.74 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014544/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 11).unwrap(), desc: "exercised options for 688 shares; 354 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323016563/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 8, 28).unwrap(), desc: "sold 334 shares at $519.05 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017293/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), desc: "exercised options for 16,837 shares; 8,022 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017690/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 5).unwrap(), desc: "sold 8,022 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323017809/" },
    ],
    career: &[
        Post { issuer: "PayPal Holdings, Inc.", issuer_cik: 1633917, ticker: Some("PYPL"), last: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(), relationship: "director, officer: President and CEO" },
    ],
};

pub static P1730247: Person = Person {
    cik: 1730247,
    names: &["Michelle M. Clatterbuck", "Michelle M Clatterbuck"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2020, 11, 23).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 7, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 23).unwrap(), desc: "sold 413 shares at $348.07", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000227/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "sold 412 shares at $379.23; exercised options for 820 shares; 408 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 1).unwrap(), desc: "sold 2,253 shares at $57.73; exercised options for 3,747 shares; 1,494 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 822 shares; 408 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000076/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 27).unwrap(), desc: "sold 414 shares at $436.21", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000121/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 2,467 shares; 1,225 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 796 shares; 386 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000183/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 26).unwrap(), desc: "sold 1,652 shares at $549.26", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "sold 9,343 shares; exercised options for 18,533 shares; 9,190 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000217/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 1,232 shares; 612 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000239/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 11, 22).unwrap(), desc: "sold 620 shares at $691.96", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321011559/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "sold 620 shares at $640.03; exercised options for 1,232 shares; 612 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000374/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 1,232 shares; 428 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009358/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 2,364 shares; 1,023 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 874 shares; 424 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017693/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 25).unwrap(), desc: "sold 1,791 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322018826/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 13,427 shares; 6,659 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019213/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 9).unwrap(), desc: "sold 6,768 shares at $450.00", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019503/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 1,081 shares; 537 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020431/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 1).unwrap(), desc: "sold 544 shares at $410.00", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322023271/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 1,083 shares; 538 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000228/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 2, 27).unwrap(), desc: "sold 545 shares at $421.38", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323005177/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 1,081 shares; 375 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008411/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 5, 25).unwrap(), desc: "sold 706 shares at $418.40 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323012420/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 2,478 shares; 1,066 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014315/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 3).unwrap(), desc: "sold 1,412 shares at $452.74 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014545/" },
    ],
    career: &[
    ],
};

pub static P1931906: Person = Person {
    cik: 1931906,
    names: &["Varun Krishna"],
    roles: &[
        Role { title: "EVP, Consumer Group", from: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), predecessor: Some(&P1503870) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 744 shares; 259 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 298 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019501/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 2,760 shares; 1,302 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019217/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 9).unwrap(), desc: "sold 7,438 shares; exercised options for 4,986 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019505/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 231 shares; 116 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020434/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 231 shares; 116 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000231/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), desc: "exercised options for 232 shares; 80 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323008420/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), desc: "exercised options for 1,764 shares; 612 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323014317/" },
    ],
    career: &[
        Post { issuer: "Rocket Companies, Inc.", issuer_cik: 1805284, ticker: Some("RKT"), last: chrono::NaiveDate::from_ymd_opt(2026, 9, 7).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "SOUTHWEST AIRLINES CO", issuer_cik: 92380, ticker: Some("LUV"), last: chrono::NaiveDate::from_ymd_opt(2026, 8, 10).unwrap(), relationship: "director" },
    ],
};

pub static P1231878: Person = Person {
    cik: 1231878,
    names: &["Dennis D Powell"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), desc: "exercised options for 2,777 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000037/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 27).unwrap(), desc: "sold 5,000 shares at $431.67", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000123/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), desc: "exercised options for 2,220 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322001496/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), desc: "exercised options for 4,854 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001171/" },
    ],
    career: &[
        Post { issuer: "APPLIED MATERIALS INC /DE", issuer_cik: 6951, ticker: Some("AMAT"), last: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(), relationship: "director" },
        Post { issuer: "CISCO SYSTEMS, INC.", issuer_cik: 858877, ticker: Some("CSCO"), last: chrono::NaiveDate::from_ymd_opt(2007, 9, 21).unwrap(), relationship: "officer: EVP, CFO" },
    ],
};

pub static P1234665: Person = Person {
    cik: 1234665,
    names: &["Jeff Weiner"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 22).unwrap(), desc: "exercised options for 3,685 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000040/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 1, 20).unwrap(), desc: "exercised options for 2,945 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322001498/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), desc: "exercised options for 5,292 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001172/" },
    ],
    career: &[
        Post { issuer: "LINKEDIN CORP", issuer_cik: 1271024, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 12, 7).unwrap(), relationship: "director, officer: Chief Executive Officer" },
        Post { issuer: "ALTABA INC.", issuer_cik: 1011006, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2003, 12, 10).unwrap(), relationship: "officer: SVP Search & Marketplace" },
    ],
};

pub static P1284323: Person = Person {
    cik: 1284323,
    names: &["Brad D Smith"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), predecessor: None },
        Role { title: "Executive Chairman", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "exercised options for 1,376 shares; 1,376 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000242/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 5,448 shares; 2,649 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000018/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 26).unwrap(), desc: "gave 6,380 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000063/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 752 shares; 1,046 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000087/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 27).unwrap(), desc: "sold 163,061 shares; exercised options for 163,061 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 9,032 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 2,882 shares; 1,369 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000191/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 83,899 shares; 40,024 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000228/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 752 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000247/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 17).unwrap(), desc: "exercised options for 547 shares; 547 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321013320/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 2,889 shares; 1,461 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000460/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 1).unwrap(), desc: "gave 8,327 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322006214/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 11).unwrap(), desc: "88,622 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322007790/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 2,743 shares; 643 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009370/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 30).unwrap(), desc: "exercised options for 2,076 shares; 982 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322015973/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), desc: "exercised options for 2,744 shares; 942 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322016115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 8, 9).unwrap(), desc: "exercised options for 704 shares; 268 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322017683/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), desc: "exercised options for 67,061 shares; 29,976 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322019218/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), desc: "exercised options for 2,743 shares; 941 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322020437/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), desc: "exercised options for 2,743 shares; 941 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323000246/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 1, 18).unwrap(), desc: "exercised options for 6,270 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299323001225/" },
    ],
    career: &[
        Post { issuer: "AMAZON COM INC", issuer_cik: 1018724, ticker: Some("AMZN"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(), relationship: "director" },
        Post { issuer: "J P MORGAN CHASE & CO", issuer_cik: 19617, ticker: Some("JPM"), last: chrono::NaiveDate::from_ymd_opt(2026, 1, 20).unwrap(), relationship: "director" },
        Post { issuer: "HUMANA INC", issuer_cik: 49071, ticker: Some("HUM"), last: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), relationship: "director" },
        Post { issuer: "NORDSTROM INC", issuer_cik: 72333, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 5, 27).unwrap(), relationship: "director" },
        Post { issuer: "ALTABA INC.", issuer_cik: 1011006, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2012, 7, 12).unwrap(), relationship: "director" },
    ],
};

pub static P1503870: Person = Person {
    cik: 1503870,
    names: &["Gregory N Johnson"],
    roles: &[
        Role { title: "EVP, Consumer Group", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 859 shares; 427 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 861 shares; 298 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 2,813 shares; 1,197 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 26).unwrap(), desc: "sold 14,843 shares; exercised options for 6,955 shares", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 1).unwrap(), desc: "exercised options for 15,443 shares; 7,659 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000226/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 1,349 shares; 669 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000253/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 1,347 shares; 669 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000385/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), desc: "exercised options for 1,349 shares; 468 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322009368/" },
    ],
    career: &[
        Post { issuer: "QUALCOMM INC/DE", issuer_cik: 804328, ticker: Some("QCOM"), last: chrono::NaiveDate::from_ymd_opt(2025, 3, 9).unwrap(), relationship: "director" },
        Post { issuer: "ADVANCE AUTO PARTS INC", issuer_cik: 1158449, ticker: Some("AAP"), last: chrono::NaiveDate::from_ymd_opt(2012, 6, 7).unwrap(), relationship: "officer: SVP, Business Development" },
    ],
};

pub static P1240237: Person = Person {
    cik: 1240237,
    names: &["Mark J Flournoy"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2019, 10, 1).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "exercised options for 15 shares; 15 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687820000239/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(), desc: "exercised options for 458 shares; 229 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 1).unwrap(), desc: "exercised options for 404 shares; 145 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000078/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 17).unwrap(), desc: "sold 665 shares at $475.27", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), desc: "exercised options for 406 shares; 142 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 8, 10).unwrap(), desc: "exercised options for 186 shares; 61 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000187/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 29).unwrap(), desc: "sold 389 shares at $551.33", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000235/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 10, 1).unwrap(), desc: "exercised options for 405 shares; 141 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000089687821000242/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 17).unwrap(), desc: "exercised options for 36 shares; 36 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299321013312/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(), desc: "exercised options for 502 shares; 232 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/896878/000106299322000378/" },
    ],
    career: &[
    ],
};
