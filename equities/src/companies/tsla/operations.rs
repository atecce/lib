//! Tesla's quarterly update decks' operational summaries (8-K exhibits),
//! each quarter as the latest deck to show it states it. Generated:
//! regenerate rather than edit (perl/tsla_operations.pl).

/// A quarter's operations (None where no deck shows the line).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quarter {
    /// The quarter's last day.
    pub date: chrono::NaiveDate,
    /// Energy storage deployed (GWh): Megapacks and Powerwalls.
    pub storage_gwh: Option<f64>,
    /// Supercharger stations and connectors at the quarter's end.
    pub supercharger_stations: Option<f64>,
    pub supercharger_connectors: Option<f64>,
    /// Vehicles delivered, all time (millions; with Robotaxis in service).
    pub cumulative_deliveries_m: Option<f64>,
    /// Active FSD subscriptions (millions).
    pub fsd_subscriptions_m: Option<f64>,
}

/// Every quarter shown, oldest first.
pub static QUARTERS: &[Quarter] = &[
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2022, 6, 30).unwrap(), storage_gwh: Some(1.133_f64), supercharger_stations: Some(3971_f64), supercharger_connectors: Some(36165_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2022, 9, 30).unwrap(), storage_gwh: Some(2.1_f64), supercharger_stations: Some(4283_f64), supercharger_connectors: Some(38883_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(), storage_gwh: Some(2.462_f64), supercharger_stations: Some(4678_f64), supercharger_connectors: Some(42419_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2023, 3, 31).unwrap(), storage_gwh: Some(3.889_f64), supercharger_stations: Some(4947_f64), supercharger_connectors: Some(45169_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2023, 6, 30).unwrap(), storage_gwh: Some(3.7_f64), supercharger_stations: Some(5265_f64), supercharger_connectors: Some(48082_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(), storage_gwh: Some(4.0_f64), supercharger_stations: Some(5595_f64), supercharger_connectors: Some(51105_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(), storage_gwh: Some(3.2_f64), supercharger_stations: Some(5952_f64), supercharger_connectors: Some(54892_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2024, 3, 31).unwrap(), storage_gwh: Some(4.1_f64), supercharger_stations: Some(6249_f64), supercharger_connectors: Some(57579_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2024, 6, 30).unwrap(), storage_gwh: Some(9.4_f64), supercharger_stations: Some(6473_f64), supercharger_connectors: Some(59596_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2024, 9, 30).unwrap(), storage_gwh: Some(6.9_f64), supercharger_stations: Some(6706_f64), supercharger_connectors: Some(62421_f64), cumulative_deliveries_m: None, fsd_subscriptions_m: None },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(), storage_gwh: Some(11.0_f64), supercharger_stations: Some(6975_f64), supercharger_connectors: Some(65495_f64), cumulative_deliveries_m: Some(7.3_f64), fsd_subscriptions_m: Some(0.8_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2025, 3, 31).unwrap(), storage_gwh: Some(10.4_f64), supercharger_stations: Some(7131_f64), supercharger_connectors: Some(67316_f64), cumulative_deliveries_m: Some(7.6_f64), fsd_subscriptions_m: Some(0.85_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(), storage_gwh: Some(9.6_f64), supercharger_stations: Some(7377_f64), supercharger_connectors: Some(70228_f64), cumulative_deliveries_m: Some(8.0_f64), fsd_subscriptions_m: Some(0.95_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2025, 9, 30).unwrap(), storage_gwh: Some(12.5_f64), supercharger_stations: Some(7753_f64), supercharger_connectors: Some(73817_f64), cumulative_deliveries_m: Some(8.5_f64), fsd_subscriptions_m: Some(1.04_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(), storage_gwh: Some(14.2_f64), supercharger_stations: Some(8182_f64), supercharger_connectors: Some(77682_f64), cumulative_deliveries_m: Some(8.9_f64), fsd_subscriptions_m: Some(1.10_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(), storage_gwh: Some(8.8_f64), supercharger_stations: Some(8463_f64), supercharger_connectors: Some(79918_f64), cumulative_deliveries_m: Some(9.2_f64), fsd_subscriptions_m: Some(1.28_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(), storage_gwh: Some(13.5_f64), supercharger_stations: Some(8704_f64), supercharger_connectors: Some(82357_f64), cumulative_deliveries_m: Some(9.7_f64), fsd_subscriptions_m: Some(1.48_f64) },
    Quarter { date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), storage_gwh: Some(13.7_f64), supercharger_stations: Some(8904_f64), supercharger_connectors: Some(84465_f64), cumulative_deliveries_m: Some(10.2_f64), fsd_subscriptions_m: Some(1.74_f64) },
];
