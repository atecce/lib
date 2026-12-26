//! A company's characteristics as a record: the fundamentals the factor
//! literature sorts companies by (Fama and French, 1993, 2015), its size,
//! book-to-market, profitability and investment, and the ones lib tries
//! beside them (revenue and interest per megawatt). Here the values and
//! their names; computing them from a company's filings, their
//! definitions and their distributions across companies are equities'
//! (equities::characteristics).

use std::collections::HashMap;

/// A company's characteristics at a date; None where its reports don't
/// give one (no book value yet, or book value negative for a ratio).
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Characteristics {
    /// Market value, in its listing's currency.
    pub size: Option<f64>,
    /// Book equity over market value: high is "value", low is "growth".
    pub book_to_market: Option<f64>,
    /// Operating income over the last year, over book equity: Fama and
    /// French's operating profitability, with operating income for revenue
    /// less its costs.
    pub profitability: Option<f64>,
    /// Total assets' growth over the year: how fast it's investing.
    pub investment: Option<f64>,
    /// The last year's revenue per megawatt of capacity it has active (a
    /// neocloud's, a miner's: CoreWeave's active power, IREN's): dollars a
    /// year per MW. Only where it states its power (power.rs).
    pub revenue_per_mw_capacity: Option<f64>,
    /// The last year's revenue per megawatt it drew on average (a year's
    /// MWh over its hours, as a sustainability report states them: the
    /// hyperscalers'). The draw serves all it does, so all its revenue.
    pub revenue_per_mw_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour it drew (interest.rs).
    pub interest_per_mwh_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour its active capacity could draw
    /// in a year (interest.rs).
    pub interest_per_mwh_capacity: Option<f64>,
    /// Interest per MWh over revenue per MWh (interest.rs).
    pub interest_share_of_revenue: Option<f64>,
    /// The characteristics defined after these, by key.
    pub others: HashMap<String, f64>,
}

impl Characteristics {
    /// The one named `key`, where it has it.
    pub fn value(&self, key: &str) -> Option<f64> {
        match key {
            "size" => self.size,
            "book_to_market" => self.book_to_market,
            "profitability" => self.profitability,
            "investment" => self.investment,
            "revenue_per_mw_capacity" => self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => self.interest_share_of_revenue,
            _ => self.others.get(key).copied(),
        }
    }

    /// Sets the one named `key` (None clears it).
    pub fn set(&mut self, key: &str, value: Option<f64>) {
        let named = match key {
            "size" => &mut self.size,
            "book_to_market" => &mut self.book_to_market,
            "profitability" => &mut self.profitability,
            "investment" => &mut self.investment,
            "revenue_per_mw_capacity" => &mut self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => &mut self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => &mut self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => &mut self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => &mut self.interest_share_of_revenue,
            _ => {
                match value { Some(v) => { self.others.insert(key.to_string(), v); } None => { self.others.remove(key); } }
                return;
            }
        };
        *named = value;
    }

    /// The one named, where it has it.
    pub fn get(&self, c: Characteristic) -> Option<f64> { self.value(c.key()) }
}

/// One of the first characteristics, by name: what a sort is on. (A later
/// one is its key: equities' `def`.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Characteristic {
    Size,
    BookToMarket,
    Profitability,
    Investment,
    RevenuePerMwCapacity,
    RevenuePerMwDrawn,
    InterestPerMwhDrawn,
    InterestPerMwhCapacity,
    InterestShareOfRevenue,
}

impl Characteristic {
    /// Its key (its definition's).
    pub fn key(self) -> &'static str {
        match self {
            Characteristic::Size => "size",
            Characteristic::BookToMarket => "book_to_market",
            Characteristic::Profitability => "profitability",
            Characteristic::Investment => "investment",
            Characteristic::RevenuePerMwCapacity => "revenue_per_mw_capacity",
            Characteristic::RevenuePerMwDrawn => "revenue_per_mw_drawn",
            Characteristic::InterestPerMwhDrawn => "interest_per_mwh_drawn",
            Characteristic::InterestPerMwhCapacity => "interest_per_mwh_capacity",
            Characteristic::InterestShareOfRevenue => "interest_share_of_revenue",
        }
    }

    /// Whether its factor is long the low end: investment's CMA, size's
    /// SMB, interest a megawatt-hour's; the others are long the high. Its
    /// definition in equities says the same (a test there holds them
    /// together).
    pub fn low_minus_high(self) -> bool {
        match self {
            Characteristic::Size | Characteristic::Investment
            | Characteristic::InterestPerMwhDrawn | Characteristic::InterestPerMwhCapacity
            | Characteristic::InterestShareOfRevenue => true,
            Characteristic::BookToMarket | Characteristic::Profitability
            | Characteristic::RevenuePerMwCapacity | Characteristic::RevenuePerMwDrawn => false,
        }
    }
}
