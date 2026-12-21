//! The company's people from its insiders' Form 4s (perl/People.pm):
//! generated, regenerate rather than edit (perl/people_rs.pl).

use crate::person::{Deed, Person, Post, Role};

/// Its people, those in office most recently first.
pub static PEOPLE: &[&Person] = &[&P1627720, &P1738007, &P1201633, &P1218358, &P1359561, &P1432602, &P1415357, &P1687544, &P1692615, &P2103553, &P1211588, &P1608425, &P1670725, &P1142524, &P1106627, &P1670643, &P1469468, &P1594157, &P1225000, &P1213489, &P1418226, &P1215805];

pub static P1627720: Person = Person {
    cik: 1627720,
    names: &["Mark David Brazeal"],
    roles: &[
        Role { title: "General Counsel", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 11).unwrap(), desc: "sold 2,000 shares at $280.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000122/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 4, 7).unwrap(), desc: "sold 2,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 16).unwrap(), desc: "sold 3,000 shares at $310.62", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 16).unwrap(), desc: "sold 2,000 shares at $367.54", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000172/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "sold 4,000 shares at $415.46", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000207/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 23).unwrap(), desc: "sold 7,037 shares at $473.78", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000059/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 10).unwrap(), desc: "sold 9,453 shares at $502.38", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 27).unwrap(), desc: "sold 3,150 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000141/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 24).unwrap(), desc: "sold 11,214 shares at $610.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000046/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "10,962 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(), desc: "sold 4,032 shares at $565.02; 1,984 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000104/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 20).unwrap(), desc: "gave 850 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000108/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "10,419 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 25).unwrap(), desc: "sold 2,500 shares at $1352.35", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 28).unwrap(), desc: "sold 2,500 shares at $1318.97", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000037/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 3).unwrap(), desc: "sold 2,500 shares at $1367.52", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 10).unwrap(), desc: "sold 2,500 shares at $1316.46", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 7).unwrap(), desc: "sold 20,280 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 9).unwrap(), desc: "sold 18,900 shares at $182.88", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 11).unwrap(), desc: "sold 18,900 shares at $181.45", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000117/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 16).unwrap(), desc: "19,832 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000127/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 24).unwrap(), desc: "sold 20,168 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 15).unwrap(), desc: "123,204 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 24).unwrap(), desc: "sold 30,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000029/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 11).unwrap(), desc: "sold 25,000 shares at $180.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 23).unwrap(), desc: "sold 50,000 shares at $253.28", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000076/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 24).unwrap(), desc: "sold 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 25).unwrap(), desc: "gave 9,450 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 16).unwrap(), desc: "sold 76 shares at $394.70", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000062/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 25).unwrap(), desc: "sold 25,000 shares at $387.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(), desc: "8,059 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), desc: "8,059 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000096/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "officer: Chief Legal & Corp Affairs Ofc" },
        Post { issuer: "SANDISK CORP", issuer_cik: 1000180, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 5, 12).unwrap(), relationship: "officer: SVP, Chief Legal Officer & IP" },
    ],
};

pub static P1738007: Person = Person {
    cik: 1738007,
    names: &["Amie Thuener O'toole"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), predecessor: Some(&P1670725) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(), desc: "1,554 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), desc: "1,550 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000098/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(), relationship: "officer: Chief Financial Officer" },
        Post { issuer: "Alphabet Inc.", issuer_cik: 1652044, ticker: Some("GOOGL"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), relationship: "officer: VP, Chief Accounting Officer" },
        Post { issuer: "Keurig Dr Pepper Inc.", issuer_cik: 1418135, ticker: Some("KDP"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(), relationship: "director" },
        Post { issuer: "NORDSTROM INC", issuer_cik: 72333, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 5, 20).unwrap(), relationship: "director" },
    ],
};

pub static P1201633: Person = Person {
    cik: 1201633,
    names: &["Henry Samueli"],
    roles: &[
        Role { title: "Chief Technical Officer", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 9, 14).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), desc: "9,514,983 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000089924318009660/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), desc: "48,988 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000114420418020900/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 9, 14).unwrap(), desc: "gave 31,129 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000114420418049554/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 9).unwrap(), desc: "gave 118,560 shares; 374,808 shares (code J)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465920073473/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 18).unwrap(), desc: "bought 101,740 shares at $361.45; gave 169,912 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465920107002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 4).unwrap(), desc: "gave 183,600 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465921001916/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 23).unwrap(), desc: "gave 254,876 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465922003265/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 25).unwrap(), desc: "gave 538,414 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465922041855/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 28).unwrap(), desc: "gave 108,686 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465923001744/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 22).unwrap(), desc: "gave 26,601 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465923103979/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 10, 4).unwrap(), desc: "gave 3,520 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465923107624/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 13).unwrap(), desc: "gave 29,372 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465923126484/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(), desc: "gave 17,985 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465923127325/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 15).unwrap(), desc: "gave 18,601 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465924048357/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 26).unwrap(), desc: "gave 15,815 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465924075725/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 25).unwrap(), desc: "gave 142,988 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465924103762/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 16).unwrap(), desc: "gave 137,795 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465924129647/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 26).unwrap(), desc: "sold 663,976 shares; gave 136,248 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465925029438/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 25).unwrap(), desc: "sold 473,898 shares; gave 192,024 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465925063682/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 9).unwrap(), desc: "gave 49,670 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465925067440/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 24).unwrap(), desc: "sold 368,797 shares; gave 75,678 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465925093914/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 8).unwrap(), desc: "sold 320,316 shares; gave 68,933 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465925119782/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 25).unwrap(), desc: "sold 781,967 shares; gave 422,320 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465926036164/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 17).unwrap(), desc: "sold 654,241 shares; gave 340,385 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465926078348/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 23).unwrap(), desc: "sold 702,190 shares; gave 72,474 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465926110983/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(), desc: "sold 70,182 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465926137882/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(), desc: "sold 631,624 shares; gave 75,313 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000110465926137886/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(), relationship: "director" },
        Post { issuer: "BROADCOM CORP", issuer_cik: 1054374, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director, officer: Chairman of the Board and CTO" },
    ],
};

pub static P1218358: Person = Person {
    cik: 1218358,
    names: &["Gayla J. Delly", "Gayla J Delly"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 25).unwrap(), desc: "sold 200 shares at $624.67", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000050/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 13).unwrap(), desc: "sold 200 shares at $579.56", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 14).unwrap(), desc: "sold 300 shares at $626.91", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000019/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 25).unwrap(), desc: "sold 750 shares at $174.53", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000107/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 26).unwrap(), desc: "sold 3,000 shares at $265.13", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 9).unwrap(), desc: "sold 1,000 shares at $358.31", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000032/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 8).unwrap(), desc: "sold 1,890 shares at $385.38", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000068/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(), desc: "gave 500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000072/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(), relationship: "director" },
        Post { issuer: "MARTIN MARIETTA MATERIALS INC", issuer_cik: 916076, ticker: Some("MLM"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 14).unwrap(), relationship: "director" },
        Post { issuer: "LITTELFUSE INC /DE", issuer_cik: 889331, ticker: Some("LFUS"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(), relationship: "director" },
        Post { issuer: "FLOWSERVE CORP", issuer_cik: 30625, ticker: Some("FLS"), last: chrono::NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(), relationship: "director" },
        Post { issuer: "BENCHMARK ELECTRONICS INC", issuer_cik: 863436, ticker: Some("BHE"), last: chrono::NaiveDate::from_ymd_opt(2016, 8, 18).unwrap(), relationship: "director, officer: President & CEO" },
        Post { issuer: "POWER ONE INC", issuer_cik: 1042825, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 4, 22).unwrap(), relationship: "director" },
    ],
};

pub static P1359561: Person = Person {
    cik: 1359561,
    names: &["Justine F. Page", "Justine Page", "Justine Lien"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 6, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 6, 29).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 30).unwrap(), desc: "sold 260 shares at $309.95", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 13).unwrap(), desc: "sold 340 shares at $502.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 13).unwrap(), desc: "sold 170 shares at $574.86", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 14).unwrap(), desc: "sold 143 shares at $1094.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000100/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 10).unwrap(), desc: "sold 110 shares at $1323.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 17).unwrap(), desc: "sold 312 shares at $1800.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 20).unwrap(), desc: "sold 254 shares at $1750.26; gave 30 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 17).unwrap(), desc: "gave 1,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 14).unwrap(), desc: "sold 800 shares at $185.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 5, 14).unwrap(), desc: "sold 800 shares at $230.19 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000051/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 16).unwrap(), desc: "sold 800 shares at $250.35 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000072/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 7, 14).unwrap(), desc: "sold 800 shares at $274.30 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000091/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 8, 14).unwrap(), desc: "sold 800 shares at $307.46 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000135956125000003/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 15).unwrap(), desc: "sold 800 shares at $360.00 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000135956125000005/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 10, 14).unwrap(), desc: "sold 800 shares at $350.15 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000135956125000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 11, 14).unwrap(), desc: "sold 800 shares at $331.14 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 15).unwrap(), desc: "sold 800 shares at $361.89; gave 400 shares (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000118/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), desc: "sold 2,018 shares at $353.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000026/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 29).unwrap(), desc: "sold 1,602 shares at $373.86", source: "https://www.sec.gov/Archives/edgar/data/1730168/000135956126000004/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 29).unwrap(), relationship: "director" },
        Post { issuer: "SunEdison Semiconductor Ltd", issuer_cik: 1585854, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 12, 6).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "TECHWELL INC", issuer_cik: 1171529, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 4, 27).unwrap(), relationship: "director" },
    ],
};

pub static P1432602: Person = Person {
    cik: 1432602,
    names: &["Harry L. You"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 1, 8).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 6, 11).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 9).unwrap(), desc: "sold 98 shares at $315.46", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000103/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 23).unwrap(), desc: "sold 100 shares at $427.57", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000236/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 29).unwrap(), desc: "sold 100 shares at $474.23", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000069/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 15).unwrap(), desc: "sold 149 shares at $500.81", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000135/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), desc: "sold 276 shares at $621.52", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000155/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 15).unwrap(), desc: "bought 1,000 shares at $858.96", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000083/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 17).unwrap(), desc: "sold 6,540 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000133/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 8).unwrap(), desc: "bought 3,550 shares at $345.88", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000100/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 18).unwrap(), desc: "bought 1,000 shares at $325.13", source: "https://www.sec.gov/Archives/edgar/data/1730168/000143260225000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 11).unwrap(), desc: "bought 1,000 shares at $373.57", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000056/" },
    ],
    career: &[
        Post { issuer: "Horizon Quantum Holdings Ltd.", issuer_cik: 2088256, ticker: Some("HQ"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 11).unwrap(), relationship: "director" },
        Post { issuer: "Rain Enhancement Technologies Holdco, Inc.", issuer_cik: 2028293, ticker: Some("RAIN"), last: chrono::NaiveDate::from_ymd_opt(2026, 6, 5).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Berto Acquisition Corp. II", issuer_cik: 2081515, ticker: Some("GUAC"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "dMY Squared Technology Group, Inc.", issuer_cik: 1915380, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2026, 3, 19).unwrap(), relationship: "director, 10 percent owner, officer: CEO, CFO & Chairman" },
        Post { issuer: "Berto Acquisition Corp.", issuer_cik: 2033122, ticker: Some("TACO"), last: chrono::NaiveDate::from_ymd_opt(2025, 4, 29).unwrap(), relationship: "director, 10 percent owner, officer: Interim CFO" },
        Post { issuer: "Coliseum Acquisition Corp.", issuer_cik: 1847440, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "GTY Technology Holdings Inc.", issuer_cik: 1682325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 7, 7).unwrap(), relationship: "director" },
        Post { issuer: "dMY Technology Group, Inc. VI", issuer_cik: 1858327, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 10, 4).unwrap(), relationship: "director, 10 percent owner, officer: Chairman" },
        Post { issuer: "Coupang, Inc.", issuer_cik: 1834584, ticker: Some("CPNG"), last: chrono::NaiveDate::from_ymd_opt(2021, 3, 15).unwrap(), relationship: "director" },
        Post { issuer: "dMY Technology Group, Inc. II", issuer_cik: 1816101, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 8, 13).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "EMC CORP", issuer_cik: 790070, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 9, 6).unwrap(), relationship: "officer: EVP, Office of the Chairman" },
    ],
};

pub static P1415357: Person = Person {
    cik: 1415357,
    names: &["Kenneth Y. Hao", "Kenneth Hao"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), desc: "awarded 807 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000089924318009664/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), desc: "bought 344,761 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000089924318010288/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 21).unwrap(), desc: "sold 9,160 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000095017024034971/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), relationship: "director" },
        Post { issuer: "SolarWinds Corp", issuer_cik: 1739942, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 4, 16).unwrap(), relationship: "director" },
        Post { issuer: "SPLUNK INC", issuer_cik: 1353283, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 3, 18).unwrap(), relationship: "director" },
        Post { issuer: "Gen Digital Inc.", issuer_cik: 849399, ticker: Some("GEN"), last: chrono::NaiveDate::from_ymd_opt(2022, 9, 13).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "NETSCOUT SYSTEMS INC", issuer_cik: 1078075, ticker: Some("NTCT"), last: chrono::NaiveDate::from_ymd_opt(2008, 2, 1).unwrap(), relationship: "director" },
    ],
};

pub static P1687544: Person = Person {
    cik: 1687544,
    names: &["Diane M. Bryant", "Diane M Bryant"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2019, 1, 11).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 8).unwrap(), desc: "sold 800 shares at $572.17", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 4, 4).unwrap(), desc: "sold 476 shares at $629.55", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000061/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 23).unwrap(), desc: "sold 15,000 shares at $226.68 (under a 10b5-1 plan)", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000141/" },
    ],
    career: &[
        Post { issuer: "HAEMONETICS CORP", issuer_cik: 313143, ticker: Some("HAE"), last: chrono::NaiveDate::from_ymd_opt(2026, 7, 24).unwrap(), relationship: "director" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), relationship: "director" },
        Post { issuer: "INTEL CORP", issuer_cik: 50863, ticker: Some("INTC"), last: chrono::NaiveDate::from_ymd_opt(2017, 11, 1).unwrap(), relationship: "officer: EVP and Group President" },
    ],
};

pub static P1692615: Person = Person {
    cik: 1692615,
    names: &["Check Kian Low"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 4, 3).unwrap(), desc: "29 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 6).unwrap(), desc: "bought 11,000 shares at $872.03", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000079/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 3).unwrap(), desc: "35 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 6).unwrap(), desc: "sold 48,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 4, 21).unwrap(), desc: "152 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), desc: "117 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000169261526000002/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(), relationship: "director" },
    ],
};

pub static P2103553: Person = Person {
    cik: 2103553,
    names: &["S. Ram Velaga"],
    roles: &[
        Role { title: "President, Isg", from: chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 10).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 10).unwrap(), desc: "sold 8,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000034/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 10).unwrap(), relationship: "officer: President, ISG" },
    ],
};

pub static P1211588: Person = Person {
    cik: 1211588,
    names: &["Hock E. Tan", "Hock E Tan"],
    roles: &[
        Role { title: "CEO", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), predecessor: None },
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 16).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 16).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 5, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000009/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 15).unwrap(), desc: "sold 20,000 shares at $0.01; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000025/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 7, 16).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 8, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 9, 17).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000041/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 10, 15).unwrap(), desc: "sold 20,000 shares at $231.03; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000045/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 11, 15).unwrap(), desc: "sold 20,000 shares at $0.70; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000049/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 17).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000079/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 1, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000012/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 2, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000016/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 15).unwrap(), desc: "sold 20,000 shares at $4.39; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000050/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 4, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 5, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000092/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 6, 17).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000103/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 6, 19).unwrap(), desc: "awarded 233,568 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000107/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 7, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 8, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000113/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 9, 16).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 10, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000124/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 11, 15).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000128/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 12, 16).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 8).unwrap(), desc: "sold 75,000 shares; exercised options for 75,000 shares; gave 56,065 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 15).unwrap(), desc: "sold 73,646 shares; exercised options for 73,646 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000008/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 22).unwrap(), desc: "sold 62,500 shares at $0.51; exercised options for 62,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000010/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 10).unwrap(), desc: "sold 75,000 shares; exercised options for 75,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000013/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 18).unwrap(), desc: "sold 73,646 shares; exercised options for 73,646 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000024/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 2, 24).unwrap(), desc: "sold 62,500 shares; exercised options for 62,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000026/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 9).unwrap(), desc: "sold 75,000 shares at $0.35; exercised options for 75,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000028/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 16).unwrap(), desc: "sold 73,646 shares at $0.54; exercised options for 73,646 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000065/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 16).unwrap(), desc: "sold 57,171 shares at $0.53; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000115/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 23).unwrap(), desc: "sold 57,171 shares at $2.77; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000121/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 30).unwrap(), desc: "sold 57,171 shares; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000130/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 7).unwrap(), desc: "sold 57,171 shares; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000132/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 14).unwrap(), desc: "sold 57,171 shares; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000136/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 21).unwrap(), desc: "sold 57,171 shares at $5.57; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000138/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 28).unwrap(), desc: "sold 57,171 shares; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000141/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 4).unwrap(), desc: "sold 57,171 shares; exercised options for 57,171 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 11).unwrap(), desc: "sold 57,172 shares; exercised options for 57,172 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000145/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 18).unwrap(), desc: "sold 57,172 shares; exercised options for 57,172 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 8, 25).unwrap(), desc: "sold 57,172 shares at $0.59; exercised options for 57,172 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000149/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 1).unwrap(), desc: "sold 57,172 shares; exercised options for 57,172 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000156/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 8).unwrap(), desc: "sold 57,172 shares; exercised options for 57,172 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000158/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 15).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000170/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 29).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000176/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 9).unwrap(), desc: "sold 14,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000182/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 13).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000184/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 27).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000186/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 10).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000188/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 11, 24).unwrap(), desc: "sold 78,125 shares; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000192/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 8).unwrap(), desc: "sold 78,125 shares at $0.55; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000203/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 17).unwrap(), desc: "sold 14,025 shares at $424.90", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000228/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 22).unwrap(), desc: "sold 78,125 shares at $0.55; exercised options for 78,125 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000234/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 10, 31).unwrap(), desc: "gave 84,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 16).unwrap(), desc: "gave 16,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000029/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 27).unwrap(), desc: "gave 43,800 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000070/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 3).unwrap(), desc: "84,561 shares withheld for taxes; gave 15,757 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 21).unwrap(), desc: "sold 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000112/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 4).unwrap(), desc: "gave 32,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 28).unwrap(), desc: "gave 7,700 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000039/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 2).unwrap(), desc: "sold 2,000 shares at $1312.25", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000041/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 21).unwrap(), desc: "gave 3,450 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 7, 5).unwrap(), desc: "gave 8,200 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000090/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 17).unwrap(), desc: "sold 50,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000101/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000109/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 3).unwrap(), desc: "sold 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 11, 6).unwrap(), desc: "696,804 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000121/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 24).unwrap(), desc: "sold 45,000 shares at $239.96; gave 130,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000147/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 23).unwrap(), desc: "sold 40,000 shares; gave 190,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000078/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 26).unwrap(), desc: "sold 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000088/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 23).unwrap(), desc: "sold 100,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), desc: "gave 22,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000028/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), relationship: "director, officer: President and CEO" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director, officer: President and CEO" },
        Post { issuer: "INTEGRATED CIRCUIT SYSTEMS INC", issuer_cik: 874689, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2005, 9, 16).unwrap(), relationship: "other: Former CEO, Pres. & Director" },
    ],
};

pub static P1608425: Person = Person {
    cik: 1608425,
    names: &["Charlie B. Kawwas", "Charlie B Kawwas"],
    roles: &[
        Role { title: "SVP and Chief Sales Officer", from: chrono::NaiveDate::from_ymd_opt(2018, 5, 29).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 9, 30).unwrap(), predecessor: None },
        Role { title: "COO", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 3, 24).unwrap(), predecessor: None },
        Role { title: "President, Semi Solutions Grp", from: chrono::NaiveDate::from_ymd_opt(2022, 10, 31).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 12, 16).unwrap(), predecessor: None },
        Role { title: "President, Ssg", from: chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 5, 29).unwrap(), desc: "sold 10,000 shares; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000011/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 13).unwrap(), desc: "sold 10,000 shares; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000063/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 19).unwrap(), desc: "sold 9,330 shares; exercised options for 9,330 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000064/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 21).unwrap(), desc: "sold 10,000 shares at $295.05; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000068/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 4, 2).unwrap(), desc: "sold 10,000 shares; exercised options for 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000084/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 4, 7).unwrap(), desc: "sold 1,348 shares at $264.39", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 9).unwrap(), desc: "sold 33,192 shares at $188.00; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000101/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 22).unwrap(), desc: "sold 5,000 shares at $309.20", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000119/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 7, 9).unwrap(), desc: "sold 5,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000134/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 9).unwrap(), desc: "sold 9,364 shares at $359.22", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000168/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 28).unwrap(), desc: "sold 6,142 shares at $362.99", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000174/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 30).unwrap(), desc: "sold 2,636 shares at $370.01", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000178/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 22).unwrap(), desc: "sold 1,260 shares at $428.70", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000232/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 26).unwrap(), desc: "sold 1,890 shares at $469.29", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000065/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 8).unwrap(), desc: "sold 1,000 shares at $495.10", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000125/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 10).unwrap(), desc: "sold 3,000 shares at $500.83", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000131/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 22).unwrap(), desc: "sold 2,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000169/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 24).unwrap(), desc: "sold 2,520 shares at $619.89", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000048/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "14,691 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000025/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 8).unwrap(), desc: "sold 1,645 shares at $801.33", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 11, 3).unwrap(), desc: "17,790 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000086/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 14).unwrap(), desc: "sold 2,000 shares at $1116.00; 2,965 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000098/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "12,277 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000029/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 25).unwrap(), desc: "sold 5,000 shares at $1344.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000035/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 17).unwrap(), desc: "sold 2,520 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 19).unwrap(), desc: "sold 25,200 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000103/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 10, 11).unwrap(), desc: "sold 15,950 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000119/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 17).unwrap(), desc: "98,396 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 11).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), desc: "sold 10,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000024/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 4, 8).unwrap(), relationship: "officer: President, SSG" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "officer: SVP & Chief Sales Officer" },
    ],
};

pub static P1670725: Person = Person {
    cik: 1670725,
    names: &["Kirsten M. Spears"],
    roles: &[
        Role { title: "Chief Accounting Officer", from: chrono::NaiveDate::from_ymd_opt(2018, 6, 12).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 10, 5).unwrap(), predecessor: None },
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 8).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2026, 3, 16).unwrap(), predecessor: Some(&P1670643) },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 9, 28).unwrap(), desc: "sold 1,194 shares at $246.52", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000043/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 4, 1).unwrap(), desc: "sold 4,000 shares at $306.31", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000080/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 3, 30).unwrap(), desc: "sold 5,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000081/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 10).unwrap(), desc: "sold 20,750 shares; exercised options for 15,750 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000111/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 10, 5).unwrap(), desc: "sold 5,000 shares at $364.06", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000180/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 18).unwrap(), desc: "sold 972 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000230/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 24).unwrap(), desc: "sold 6,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000063/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 26).unwrap(), desc: "sold 4,000 shares at $470.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000067/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 21).unwrap(), desc: "sold 2,000 shares at $648.10", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000167/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 28).unwrap(), desc: "sold 5,000 shares at $630.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000052/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 15).unwrap(), desc: "9,099 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 28).unwrap(), desc: "sold 7,000 shares at $619.72", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 8).unwrap(), desc: "sold 6,000 shares at $264.20", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000068/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(), desc: "sold 2,500 shares at $1140.87; 3,224 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000106/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), desc: "sold 2,500 shares at $1043.14", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), desc: "8,872 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000031/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 4, 5).unwrap(), desc: "sold 3,000 shares at $1343.14", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000047/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 16).unwrap(), desc: "96,682 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 20).unwrap(), desc: "sold 12,570 shares at $229.62", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 15).unwrap(), desc: "86,024 shares withheld for taxes", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000025/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 18).unwrap(), desc: "sold 56,310 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000074/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 24).unwrap(), desc: "sold 36,350 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000082/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), desc: "sold 23 shares at $346.64", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016826000002/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2026, 3, 16).unwrap(), relationship: "officer: CFO & Chief Accounting Officer" },
    ],
};

pub static P1142524: Person = Person {
    cik: 1142524,
    names: &["Eddy Hartenstein", "Eddy W Hartenstein"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2025, 4, 21).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "sold 1,060 shares at $416.73", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000211/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 29).unwrap(), desc: "sold 1,060 shares at $433.75", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000238/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 12).unwrap(), desc: "sold 1,060 shares at $25.62", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000002/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 1, 26).unwrap(), desc: "sold 1,060 shares at $13.19", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000004/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 9).unwrap(), desc: "sold 1,060 shares at $27.19", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000007/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 2, 23).unwrap(), desc: "sold 1,060 shares at $26.91", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 9).unwrap(), desc: "sold 1,060 shares at $91.42", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000039/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 23).unwrap(), desc: "sold 1,060 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000061/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 6).unwrap(), desc: "sold 1,060 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000091/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 4, 20).unwrap(), desc: "sold 1,060 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000095/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 4).unwrap(), desc: "sold 1,060 shares at $25.37", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000097/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 5, 18).unwrap(), desc: "sold 1,060 shares at $36.44", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000099/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 6, 8).unwrap(), desc: "sold 1,060 shares at $13.19", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000114/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 10).unwrap(), desc: "sold 4,811 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000129/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 23).unwrap(), desc: "sold 4,517 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000139/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 14).unwrap(), desc: "sold 3,175 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 12).unwrap(), desc: "sold 1,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000081/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 20).unwrap(), desc: "sold 800 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000110/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 12).unwrap(), desc: "sold 3,150 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016824000025/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2025, 1, 8).unwrap(), desc: "sold 4,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016825000006/" },
    ],
    career: &[
        Post { issuer: "SIRIUS SATELLITE RADIO INC", issuer_cik: 908937, ticker: Some("SIRI"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 23).unwrap(), relationship: "director" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2025, 4, 21).unwrap(), relationship: "director" },
        Post { issuer: "TiVo Corp", issuer_cik: 1675820, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 6, 1).unwrap(), relationship: "director" },
        Post { issuer: "Tribune Publishing Co", issuer_cik: 1593195, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2019, 5, 15).unwrap(), relationship: "director" },
        Post { issuer: "ALTABA INC.", issuer_cik: 1011006, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 12, 31).unwrap(), relationship: "director" },
        Post { issuer: "Rovi Corp", issuer_cik: 1424454, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 9, 7).unwrap(), relationship: "director" },
        Post { issuer: "SANDISK CORP", issuer_cik: 1000180, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 5, 12).unwrap(), relationship: "director" },
        Post { issuer: "BROADCOM CORP", issuer_cik: 1054374, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "XM SATELLITE RADIO HOLDINGS INC", issuer_cik: 1091530, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2008, 7, 28).unwrap(), relationship: "director" },
        Post { issuer: "HD Partners Acquisition CORP", issuer_cik: 1347006, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2006, 6, 1).unwrap(), relationship: "director, 10 percent owner, officer: President and CEO" },
    ],
};

pub static P1106627: Person = Person {
    cik: 1106627,
    names: &["Raul J Fernandez"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2020, 1, 10).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2023, 4, 3).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 1, 10).unwrap(), desc: "awarded 115 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000006/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 9, 9).unwrap(), desc: "bought 167 shares at $360.54", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000166/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "bought 120 shares at $416.80", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000209/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 10).unwrap(), desc: "bought 91 shares at $436.84", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000047/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 21).unwrap(), desc: "bought 151 shares at $493.49", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000137/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 9, 29).unwrap(), desc: "bought 152 shares at $489.54", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000143/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 14).unwrap(), desc: "bought 162 shares at $613.81", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000150/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 16).unwrap(), desc: "bought 159 shares at $626.99", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000163/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 8).unwrap(), desc: "bought 100 shares at $585.64", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000033/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 10).unwrap(), desc: "bought 68 shares at $582.50", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000036/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 14).unwrap(), desc: "sold 1,170 shares at $575.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000120/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 27).unwrap(), desc: "sold 740 shares at $639.00", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016823000031/" },
    ],
    career: &[
        Post { issuer: "DXC Technology Co", issuer_cik: 1688568, ticker: Some("DXC"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 21).unwrap(), relationship: "director, officer: President and CEO" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2023, 4, 3).unwrap(), relationship: "director" },
        Post { issuer: "GameStop Corp.", issuer_cik: 1326380, ticker: Some("GME"), last: chrono::NaiveDate::from_ymd_opt(2021, 1, 15).unwrap(), relationship: "director" },
        Post { issuer: "Doma Holdings, Inc.", issuer_cik: 1722438, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2020, 12, 4).unwrap(), relationship: "director" },
        Post { issuer: "Capitol Acquisition Corp", issuer_cik: 1406982, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2009, 10, 28).unwrap(), relationship: "director" },
    ],
};

pub static P1670643: Person = Person {
    cik: 1670643,
    names: &["Thomas H. Krause"],
    roles: &[
        Role { title: "CFO", from: chrono::NaiveDate::from_ymd_opt(2018, 11, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2020, 11, 15).unwrap(), predecessor: None },
        Role { title: "President,infrastructure Sw Gp", from: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2021, 4, 5).unwrap(), predecessor: None },
        Role { title: "President of Broadcom Sw Group", from: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2022, 3, 15).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 13).unwrap(), desc: "sold 22,500 shares; exercised options for 22,500 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000065/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 3, 20).unwrap(), desc: "sold 14,494 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000066/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 6, 9).unwrap(), desc: "sold 40,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 15).unwrap(), desc: "sold 3,810 shares at $416.37", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000215/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2020, 12, 29).unwrap(), desc: "sold 461 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016820000240/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 3, 15).unwrap(), desc: "sold 16,827 shares at $0.84", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000053/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2021, 12, 15).unwrap(), desc: "sold 3,645 shares at $632.84", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016821000159/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2022, 3, 15).unwrap(), desc: "sold 13,863 shares at $2.75", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016822000042/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2022, 3, 15).unwrap(), relationship: "officer: President of Broadcom SW Group" },
    ],
};

pub static P1469468: Person = Person {
    cik: 1469468,
    names: &["Bryan Ingram"],
    roles: &[
        Role { title: "SVP and GM, Wireless Semicon Div", from: chrono::NaiveDate::from_ymd_opt(2018, 6, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 6, 26).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 13).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000021/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 15).unwrap(), desc: "sold 10,604 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000023/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 6, 27).unwrap(), desc: "sold 20,000 shares; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000027/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 7, 11).unwrap(), desc: "sold 20,000 shares at $1.67; exercised options for 20,000 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000029/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 6, 19).unwrap(), desc: "sold 13,466 shares at $278.78", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000105/" },
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 6, 26).unwrap(), desc: "sold 11,922 shares at $278.58", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000109/" },
    ],
    career: &[
        Post { issuer: "AVIAT NETWORKS, INC.", issuer_cik: 1377789, ticker: Some("AVNW"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "director" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2019, 6, 26).unwrap(), relationship: "officer: SVP & GM, Wireless Semicon Div" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "officer: SVP & GM, Wireless Semicon Div" },
    ],
};

pub static P1594157: Person = Person {
    cik: 1594157,
    names: &["Peter J Marks"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 4, 1).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2019, 4, 1).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
    ],
};

pub static P1225000: Person = Person {
    cik: 1225000,
    names: &["Donald Macleod"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2019, 1, 7).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2019, 1, 7).unwrap(), desc: "sold 5,223 shares at $233.65; exercised options for 5,223 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016819000002/" },
    ],
    career: &[
        Post { issuer: "Knowles Corp", issuer_cik: 1587523, ticker: Some("KN"), last: chrono::NaiveDate::from_ymd_opt(2024, 4, 30).unwrap(), relationship: "director" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2019, 1, 7).unwrap(), relationship: "director" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2017, 2, 24).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "NATIONAL SEMICONDUCTOR CORP", issuer_cik: 70530, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2011, 9, 23).unwrap(), relationship: "director, officer: Chief Executive Officer" },
    ],
};

pub static P1213489: Person = Person {
    cik: 1213489,
    names: &["Lewis C Eggebrecht"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 12, 14).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 12, 14).unwrap(), desc: "sold 2,000 shares at $260.81; exercised options for 5,121 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000173016818000067/" },
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2018, 12, 14).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "INTEGRATED CIRCUIT SYSTEMS INC", issuer_cik: 874689, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2005, 9, 16).unwrap(), relationship: "other: Former Director" },
    ],
};

pub static P1418226: Person = Person {
    cik: 1418226,
    names: &["Lake Group, L.l.c. Silver"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), predecessor: None },
    ],
    deeds: &[
        Deed { date: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), desc: "bought 344,761 shares", source: "https://www.sec.gov/Archives/edgar/data/1730168/000089924318010288/" },
    ],
    career: &[
        Post { issuer: "Unity Software Inc.", issuer_cik: 1810806, ticker: Some("U"), last: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(), relationship: "director" },
        Post { issuer: "FIRST ADVANTAGE CORP", issuer_cik: 1210677, ticker: Some("FA"), last: chrono::NaiveDate::from_ymd_opt(2026, 11, 11).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "N-able, Inc.", issuer_cik: 1834488, ticker: Some("NABL"), last: chrono::NaiveDate::from_ymd_opt(2026, 5, 28).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Vacasa, Inc.", issuer_cik: 1874944, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 4, 30).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "SolarWinds Corp", issuer_cik: 1739942, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 4, 16).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "ZUORA INC", issuer_cik: 1423774, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2025, 2, 14).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "SoFi Technologies, Inc.", issuer_cik: 1818874, ticker: Some("SOFI"), last: chrono::NaiveDate::from_ymd_opt(2024, 12, 2).unwrap(), relationship: "director" },
        Post { issuer: "SPLUNK INC", issuer_cik: 1353283, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2024, 3, 18).unwrap(), relationship: "director" },
        Post { issuer: "Motorola Solutions, Inc.", issuer_cik: 68505, ticker: Some("MSI"), last: chrono::NaiveDate::from_ymd_opt(2024, 2, 14).unwrap(), relationship: "director" },
        Post { issuer: "Qualtrics International Inc.", issuer_cik: 1747748, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2023, 6, 28).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "GLOBAL PAYMENTS INC", issuer_cik: 1123360, ticker: Some("GPN"), last: chrono::NaiveDate::from_ymd_opt(2022, 10, 27).unwrap(), relationship: "director" },
        Post { issuer: "TWITTER, INC.", issuer_cik: 1418091, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2022, 10, 27).unwrap(), relationship: "director" },
        Post { issuer: "Cornerstone OnDemand Inc", issuer_cik: 1401680, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 10, 15).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Endeavor Group Holdings, Inc.", issuer_cik: 1766363, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2021, 7, 22).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "EverCommerce Inc.", issuer_cik: 1853145, ticker: Some("EVCM"), last: chrono::NaiveDate::from_ymd_opt(2021, 7, 1).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "GoodRx Holdings, Inc.", issuer_cik: 1809519, ticker: Some("GDRX"), last: chrono::NaiveDate::from_ymd_opt(2021, 5, 24).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "AMC ENTERTAINMENT HOLDINGS, INC.", issuer_cik: 1411579, ticker: Some("AMC"), last: chrono::NaiveDate::from_ymd_opt(2021, 1, 27).unwrap(), relationship: "director, 10 percent owner" },
        Post { issuer: "Root, Inc.", issuer_cik: 1788882, ticker: Some("ROOT"), last: chrono::NaiveDate::from_ymd_opt(2020, 10, 30).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "BLACKLINE, INC.", issuer_cik: 1666134, ticker: Some("BL"), last: chrono::NaiveDate::from_ymd_opt(2019, 3, 7).unwrap(), relationship: "director" },
        Post { issuer: "GoDaddy Inc.", issuer_cik: 1609711, ticker: Some("GDDY"), last: chrono::NaiveDate::from_ymd_opt(2018, 8, 17).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "Sabre Corp", issuer_cik: 1597033, ticker: Some("SABR"), last: chrono::NaiveDate::from_ymd_opt(2018, 8, 10).unwrap(), relationship: "other: Former 10% Owner" },
        Post { issuer: "Pivotal Software, Inc.", issuer_cik: 1574135, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 4, 19).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2018, 4, 13).unwrap(), relationship: "director" },
        Post { issuer: "Tintri, Inc.", issuer_cik: 1554875, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2018, 2, 27).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "SecureWorks Corp", issuer_cik: 1468666, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 4, 21).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "Virtu Financial, Inc.", issuer_cik: 1592386, ticker: Some("VIRT"), last: chrono::NaiveDate::from_ymd_opt(2015, 11, 18).unwrap(), relationship: "10 percent owner" },
        Post { issuer: "INTERACTIVE DATA CORP/MA/", issuer_cik: 888165, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2010, 5, 3).unwrap(), relationship: "10 percent owner" },
    ],
};

pub static P1215805: Person = Person {
    cik: 1215805,
    names: &["James Diller"],
    roles: &[
        Role { title: "Director", from: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), to: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), predecessor: None },
    ],
    deeds: &[
    ],
    career: &[
        Post { issuer: "Broadcom Inc.", issuer_cik: 1730168, ticker: Some("AVGO"), last: chrono::NaiveDate::from_ymd_opt(2018, 4, 4).unwrap(), relationship: "director" },
        Post { issuer: "Avago Technologies LTD", issuer_cik: 1441634, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2016, 2, 1).unwrap(), relationship: "director" },
        Post { issuer: "INTERSIL CORP/DE", issuer_cik: 1096325, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2015, 4, 23).unwrap(), relationship: "director" },
        Post { issuer: "PMC SIERRA INC", issuer_cik: 767920, ticker: None, last: chrono::NaiveDate::from_ymd_opt(2013, 8, 19).unwrap(), relationship: "other: Former Director" },
    ],
};
