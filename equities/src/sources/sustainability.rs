//! Companies' sustainability reports as a source: the electricity they say
//! they used, which their 10-Ks never break out. Each figure as the latest
//! report states it (a later report's restatement replaces an earlier
//! one's), with the report and page it's from. Read from the reports' PDFs
//! (kept beside the EDGAR cache, data/sustainability/<ticker>/), not EDGAR.
//!
//! What each company gives differs, and is said in its `scope`: Alphabet
//! its data centers' electricity and all of it; Microsoft all its
//! electricity (by region, and each data center's for fiscal 2025); Oracle
//! its total energy; Apple its corporate facilities' electricity (offices,
//! stores, data centers). Amazon gives no consumption at all, only its data
//! centers' power usage effectiveness (1.15 in 2024, 1.14 in 2025). Tesla's
//! impact report couldn't be fetched (its site refuses automated requests).
//! Meta its data centers' electricity and all of it; Equinix its
//! electricity (one year, rounded); Digital Realty its total energy, from
//! its 10-K (its report's site refuses automated requests too). The
//! chipmakers' total energy: Micron's, Texas Instruments', GlobalFoundries',
//! and TSMC's, whose report is filed with the Taiwan Stock Exchange (as the
//! exchange requires of it) and read from the exchange's copy, its own site
//! refusing automated requests. Intel's site refuses them too, and it isn't
//! required to publish one. The fabless designers: NVIDIA's total energy,
//! AMD's, Broadcom's; Qualcomm's electricity (its fuels in other units);
//! KLA's purchased electricity. Lam Research's site sends automated
//! requests round in redirects, so it isn't read.

use chrono::NaiveDate;

/// A year's (or other period's) energy, as a report states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reported {
    pub ticker: &'static str,
    /// What it covers: "data centers", "electricity", "total energy",
    /// "corporate facilities' electricity".
    pub scope: &'static str,
    /// The period, its first and last days.
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub mwh: f64,
    /// The report and page.
    pub source: &'static str,
}

const fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    match NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!("bad date") }
}

/// A calendar year's.
const fn cal(ticker: &'static str, scope: &'static str, y: i32, mwh: f64, source: &'static str) -> Reported {
    Reported { ticker, scope, from: d(y, 1, 1), to: d(y, 12, 31), mwh, source }
}

/// Microsoft's fiscal year (July to June), named by the year it ends.
const fn msft(scope: &'static str, fy: i32, mwh: f64) -> Reported {
    Reported { ticker: "MSFT", scope, from: d(fy - 1, 7, 1), to: d(fy, 6, 30), mwh, source: "2026 Microsoft Environmental Data Fact Sheet, p. 6 (table 5) and p. 24 (table 13)" }
}

/// Oracle's fiscal year (June to May), named by the year it ends.
const fn orcl(fy: i32, mwh: f64) -> Reported {
    Reported { ticker: "ORCL", scope: "total energy", from: d(fy - 1, 6, 1), to: d(fy, 5, 31), mwh, source: "Oracle FY26 Environmental and Social Impact Datasheet, p. 3" }
}

/// Apple's fiscal year (to late September), named by the year it ends.
const fn aapl(fy: i32, mwh: f64) -> Reported {
    Reported { ticker: "AAPL", scope: "corporate facilities' electricity", from: d(fy - 1, 10, 1), to: d(fy, 9, 30), mwh, source: "Apple Environmental Progress Report 2026, p. 80" }
}

const G26: &str = "Google 2026 Environmental Report, p. 93";
const G25: &str = "Google 2025 Environmental Report, p. 107";
const M26: &str = "2026 Meta Sustainability Report, p. 74 (2.1 Electricity)";
const MU26: &str = "Micron Technology 2026 Sustainability Report, Performance at a glance: Energy";
const TI25: &str = "Texas Instruments 2025 Corporate Citizenship Report, p. 43 (Energy use by type)";
const NV26: &str = "NVIDIA Sustainability Report Fiscal Year 2026, p. 31 (Sustainability Indicators, energy consumption)";
const AMD26: &str = "AMD Corporate Responsibility data tables (amd.com, cr-data-tables), Energy: Total Absolute Energy Use";
const QC25: &str = "Qualcomm 2025 Corporate Responsibility Report, pp. 47-48 (Performance Summary: energy by primary source)";
const KLA25: &str = "KLA 2025 Global Impact Report, p. 46 (KLA Purchased Electricity), as posted on its SPTS subsidiary's site";

/// Every figure read, by company, oldest first.
pub static ALL: &[Reported] = &[
    // Alphabet: its data centers' electricity, and all its electricity (the
    // 2026 report's, restating 2021 to 2024; 2020 from the 2025 report's).
    cal("GOOGL", "data centers", 2020, 14_426_600.0, G25),
    cal("GOOGL", "data centers", 2021, 17_429_800.0, G26),
    cal("GOOGL", "data centers", 2022, 20_616_500.0, G26),
    cal("GOOGL", "data centers", 2023, 23_980_800.0, G26),
    cal("GOOGL", "data centers", 2024, 30_637_100.0, G26),
    cal("GOOGL", "data centers", 2025, 42_415_800.0, G26),
    cal("GOOGL", "electricity", 2021, 18_058_300.0, G26),
    cal("GOOGL", "electricity", 2022, 21_586_400.0, G26),
    cal("GOOGL", "electricity", 2023, 24_994_000.0, G26),
    cal("GOOGL", "electricity", 2024, 31_713_900.0, G26),
    cal("GOOGL", "electricity", 2025, 43_586_600.0, G26),
    // Microsoft: all its electricity, fiscal 2020 to 2025.
    msft("electricity", 2020, 10_770_714.0),
    msft("electricity", 2021, 13_621_517.0),
    msft("electricity", 2022, 18_153_454.0),
    msft("electricity", 2023, 23_567_502.0),
    msft("electricity", 2024, 29_829_540.0),
    msft("electricity", 2025, 37_026_353.0),
    // Oracle: its total energy, fiscal 2024 to 2026.
    orcl(2024, 3_899_503.0),
    orcl(2025, 5_155_385.0),
    orcl(2026, 8_789_499.0),
    // Apple: its corporate facilities' electricity, fiscal 2021 to 2025.
    aapl(2021, 2_854_000.0),
    aapl(2022, 3_199_000.0),
    aapl(2023, 3_487_000.0),
    aapl(2024, 3_777_000.0),
    aapl(2025, 3_737_000.0),
    // Meta: its data centers' electricity, and all of it, 2021 to 2025.
    cal("META", "data centers", 2021, 9_117_122.0, M26),
    cal("META", "data centers", 2022, 11_167_416.0, M26),
    cal("META", "data centers", 2023, 14_975_435.0, M26),
    cal("META", "data centers", 2024, 18_061_781.0, M26),
    cal("META", "data centers", 2025, 24_523_035.0, M26),
    cal("META", "electricity", 2021, 9_420_839.0, M26),
    cal("META", "electricity", 2022, 11_508_131.0, M26),
    cal("META", "electricity", 2023, 15_325_314.0, M26),
    cal("META", "electricity", 2024, 18_423_634.0, M26),
    cal("META", "electricity", 2025, 24_849_122.0, M26),
    // Equinix: its electricity, 2025 (8,300 GWh, as rounded there).
    cal("EQIX", "electricity", 2025, 8_300_000.0, "Equinix 2025 Sustainability Report, p. 15"),
    // Digital Realty: its portfolio's total energy, 2024, the latest year
    // it gives (97% of it grid electricity); its own report's site refuses
    // automated requests, its 10-K states it.
    cal("DLR", "total energy", 2024, 11_649_837.0, "Digital Realty 10-K for 2025, Energy Management (accession 0001104659-26-015365)"),
    // The chipmakers: fabs, the most power-hungry plants there are.
    // Micron: its total energy (79% grid electricity in fiscal 2025),
    // calendar 2022 and 2023, then its fiscal years (to late August).
    cal("MU", "total energy", 2022, 11_140_042.0, MU26),
    cal("MU", "total energy", 2023, 11_388_860.0, MU26),
    Reported { ticker: "MU", scope: "total energy", from: d(2023, 9, 1), to: d(2024, 8, 29), mwh: 11_792_797.0, source: MU26 },
    Reported { ticker: "MU", scope: "total energy", from: d(2024, 8, 30), to: d(2025, 8, 28), mwh: 12_428_550.0, source: MU26 },
    // Texas Instruments: its total energy use (83% grid electricity in 2025).
    cal("TXN", "total energy", 2021, 3_185_664.0, TI25),
    cal("TXN", "total energy", 2022, 3_746_755.0, TI25),
    cal("TXN", "total energy", 2023, 3_892_188.0, TI25),
    cal("TXN", "total energy", 2024, 4_042_565.0, TI25),
    cal("TXN", "total energy", 2025, 4_291_895.0, TI25),
    // TSMC: its total energy, 2025 (92.8% purchased electricity), from its
    // report as filed with the Taiwan Stock Exchange (ESG GenPlus, where
    // MOPS sends a sustainability report query: the exchange's copy).
    cal("TSM", "total energy", 2025, 30_990_000.0, "TSMC 2025 Sustainability Report, p. 101, as filed with TWSE (ESG GenPlus MopsSustainReport, file 1cfb24a6-f0b0-4f5d-8bb1-d86c3d5c1204)"),
    // GlobalFoundries: its total energy, 13,864,993 GJ in 2025 (3.6 GJ a MWh).
    cal("GFS", "total energy", 2025, 13_864_993.0 / 3.6, "GlobalFoundries 2026 Sustainability Report, GRI index (302-1), p. 65"),
    // The designers, fabless: their offices, labs and data centers.
    // NVIDIA: its energy consumption by fiscal year (to late January), all
    // of it renewable electricity but its fuel; each year's rows add to it.
    Reported { ticker: "NVDA", scope: "total energy", from: d(2023, 1, 30), to: d(2024, 1, 28), mwh: 593_953.0, source: NV26 },
    Reported { ticker: "NVDA", scope: "total energy", from: d(2024, 1, 29), to: d(2025, 1, 26), mwh: 815_864.0, source: NV26 },
    Reported { ticker: "NVDA", scope: "total energy", from: d(2025, 1, 27), to: d(2026, 1, 25), mwh: 1_053_479.0, source: NV26 },
    // AMD: its total absolute energy use, in GWh as its data tables give it
    // (its fiscal year ends in the last days of December).
    cal("AMD", "total energy", 2022, 208_000.0, AMD26),
    cal("AMD", "total energy", 2023, 233_000.0, AMD26),
    cal("AMD", "total energy", 2024, 264_000.0, AMD26),
    cal("AMD", "total energy", 2025, 299_000.0, AMD26),
    // Broadcom: its total energy, fiscal 2025 (to November 2), 640,515,091
    // kWh: electricity 507.8 GWh, natural gas 120.2, other fuels 12.5.
    Reported { ticker: "AVGO", scope: "total energy", from: d(2024, 11, 4), to: d(2025, 11, 2), mwh: 640_515.091,
               source: "Broadcom 2025 Corporate Responsibility Report, p. 18 (Fuel and Energy Consumption)" },
    // Qualcomm: its electricity by fiscal year (to late September): what it
    // bought (non-renewable, under PPAs, with certificates) and generated
    // on site; its fuels are in other units (MMBtu, gallons), not summed.
    Reported { ticker: "QCOM", scope: "electricity", from: d(2022, 9, 26), to: d(2023, 9, 24), mwh: 252_727.0 + 226_681.0 + 84_860.0 + 572.0, source: QC25 },
    Reported { ticker: "QCOM", scope: "electricity", from: d(2023, 9, 25), to: d(2024, 9, 29), mwh: 227_623.0 + 282_361.0 + 192_818.0 + 1_766.0, source: QC25 },
    Reported { ticker: "QCOM", scope: "electricity", from: d(2024, 9, 30), to: d(2025, 9, 28), mwh: 224_178.0 + 321_572.0 + 225_941.0 + 2_513.0, source: QC25 },
    // KLA: its purchased grid electricity, calendar years.
    cal("KLAC", "purchased electricity", 2023, 228_402.0, KLA25),
    cal("KLAC", "purchased electricity", 2024, 244_472.0, KLA25),
    cal("KLAC", "purchased electricity", 2025, 277_346.0, KLA25),
];

/// A company's figures, oldest first.
pub fn of(ticker: &str) -> Vec<Reported> {
    let t = ticker.to_uppercase();
    ALL.iter().filter(|r| r.ticker == t).copied().collect()
}

/// Microsoft's data centers' electricity in fiscal 2025, each site's (the
/// fact sheet's table 15, p. 25), in MWh: the largest of them.
pub static MSFT_SITES_FY2025: &[(&str, &str, f64)] = &[
    ("Boydton (VA)", "United States", 3_113_847.0),
    ("Dublin", "Ireland", 1_308_581.0),
    ("Hollands Kroon", "Netherlands", 1_291_170.0),
    ("Cheyenne (WY)", "United States", 1_091_460.0),
    ("Ashburn (VA)", "United States", 828_925.0),
    ("Gävle – Sandviken", "Sweden", 704_549.0),
    ("Singapore", "Singapore", 338_845.0),
    ("Busan", "South Korea", 196_701.0),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each company's figures are in order and each year's under the next
    /// but one's (the growth the reports show), and Alphabet's data centers
    /// are most of its electricity.
    #[test]
    fn in_order_and_consistent() {
        for t in ["GOOGL", "MSFT", "ORCL", "AAPL"] {
            let r = of(t);
            assert!(!r.is_empty(), "{t}");
            assert!(r.windows(2).all(|w| w[0].scope != w[1].scope || w[0].to < w[1].to), "{t}");
        }
        for y in 2021..=2025 {
            let dc = of("GOOGL").into_iter().find(|r| r.scope == "data centers" && r.from.year_ce().1 == y as u32).unwrap();
            let all = of("GOOGL").into_iter().find(|r| r.scope == "electricity" && r.from.year_ce().1 == y as u32).unwrap();
            assert!(dc.mwh < all.mwh && dc.mwh > 0.9 * all.mwh, "{y}");
        }
        assert!(of("AMZN").is_empty());
    }

    /// The designers' reports, as read: NVIDIA's fiscal 2026 energy (its
    /// rows add up: 1,004,842 renewable electricity, 622 solar, 46,258
    /// fuel, 862 heating, 895 cooling), Broadcom's fiscal 2025, AMD's 2025,
    /// Qualcomm's fiscal 2025 electricity, KLA's 2025 grid electricity; and
    /// the power each draws on average, a few tens to a hundred megawatts.
    #[test]
    fn chip_designers() {
        let last = |t: &str| of(t).last().copied().unwrap();
        assert_eq!(last("NVDA").mwh, 1_004_842.0 + 622.0 + 46_258.0 + 862.0 + 895.0);
        assert_eq!(last("AVGO").mwh, 640_515.091);
        assert_eq!(last("AMD").mwh, 299_000.0);
        assert_eq!(last("QCOM").mwh, 774_204.0);
        assert_eq!(last("KLAC").mwh, 277_346.0);
        for t in ["NVDA", "AVGO", "AMD", "QCOM", "KLAC"] {
            let r = last(t);
            let mw = r.mwh / ((r.to - r.from).num_days() + 1) as f64 / 24.0;
            assert!((20.0..200.0).contains(&mw), "{t} {mw}");
        }
    }
    use chrono::Datelike;
}
