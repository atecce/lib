//! The vocabulary companies' accounts are written in: a value's period,
//! ticker and currency, the items and the values reported for them
//! (item), a filed statement's lines as data (lines), the disclosures the
//! generated filings fill (disclosures), a company's characteristics
//! (characteristics) and French's factors (factors). Types and their data
//! methods only: equities computes, reads and values with them, and
//! re-exports them at their old paths.

uniffi::setup_scaffolding!();

/// Counts its arguments, for the array `impl_reported!` returns.
#[macro_export]
#[doc(hidden)]
macro_rules! count_items {
    () => { 0 };
    ($head:ident $($tail:ident)*) => { 1 + $crate::count_items!($($tail)*) };
}

/// A statement's line items as `Reported` values, each from a field or a
/// method (a total computed from its parts). Used by the company modules.
#[macro_export]
#[doc(hidden)]
macro_rules! impl_reported {
    ($name:ident, [ $($variant:ident => $kind:ident $source:ident),* $(,)? ]) => {
        impl $name {
            /// Each item it reports: a field's or method's value, an
            /// Option's where the filing has the line.
            pub fn reported(&self) -> Vec<$crate::item::Reported> {
                let mut out = Vec::new();
                $(
                    if let Some(val) = $crate::impl_reported!(@val self, $kind $source) {
                        out.push($crate::item::Reported {
                            ticker: $crate::Statement::ticker(self),
                            date: self.date,
                            p: $crate::Statement::period(self),
                            item: $crate::item::Item::$variant,
                            currency: $crate::Currency::USD,
                            val,
                            filing: None,
                            derived: false,
                        });
                    }
                )*
                out
            }
        }
    };

    (@val $self:ident, field $source:ident) => { Some($self.$source) };
    (@val $self:ident, method $source:ident) => { Some($self.$source()) };
    (@val $self:ident, option $source:ident) => { $self.$source };
    (@val $self:ident, optional $source:ident) => { $self.$source() };
}

/// A company's characteristics, the fundamentals a factor sorts on.
pub mod characteristics;
/// The disclosures beside the statements that the generated filings fill.
pub mod disclosures;
/// French's factors, a month's returns.
pub mod factors;
pub mod item;
/// A filed statement's figures as data: element, member, wording, value.
pub mod lines;

use std::str::FromStr;

/// The currency a value is reported in. Filers outside the US report in their
/// own currency (TSMC in New Taiwan dollars), sometimes with a US dollar
/// convenience translation of the latest year alongside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, uniffi::Enum)]
pub enum Currency {
    USD,
    TWD,
    EUR,
    GBP,
    JPY,
    CNY,
}

impl FromStr for Currency {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "USD" => Ok(Currency::USD),
            "TWD" => Ok(Currency::TWD),
            "EUR" => Ok(Currency::EUR),
            "GBP" => Ok(Currency::GBP),
            "JPY" => Ok(Currency::JPY),
            "CNY" => Ok(Currency::CNY),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// A listing's ticker symbol, e.g. "NVDA", "BRK-B", "7203.T". Any symbol is
/// accepted. A ticker is a listing, not a company: which company it lists is
/// its issuer (`Issuer`: a CIK, from the SEC's ticker map, `edgar::Cache::cik`;
/// an EDINET or MOPS code), and the company modules are found by issuer.
///
/// Stored inline so it stays `Copy`; `Ticker::new` for constants.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ticker {
    len: u8,
    bytes: [u8; Ticker::MAX_LEN],
}

impl Ticker {
    const MAX_LEN: usize = 10;

    /// For constants. Panics (at compile time, in a const) on anything that
    /// `from_str` would reject.
    pub const fn new(symbol: &str) -> Ticker {
        match Ticker::parse(symbol) {
            Some(t) => t,
            None => panic!("invalid ticker symbol"),
        }
    }

    /// Up to 10 letters, digits, '.' or '-', stored upper case.
    const fn parse(symbol: &str) -> Option<Ticker> {
        let s = symbol.as_bytes();
        if s.is_empty() || s.len() > Ticker::MAX_LEN {
            return None;
        }
        let mut bytes = [0u8; Ticker::MAX_LEN];
        let mut i = 0;
        while i < s.len() {
            let b = s[i].to_ascii_uppercase();
            if !(b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'.' || b == b'-') {
                return None;
            }
            bytes[i] = b;
            i += 1;
        }
        Some(Ticker { len: s.len() as u8, bytes })
    }

    pub fn as_str(&self) -> &str {
        // Only ASCII is ever stored.
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()
    }

}

// Across the FFI (uniffi), so the records the apps and the server share
// can hold them as they are: a ticker as its symbol. (A date's, as days
// since 1970-01-01, is equities'.)
uniffi::custom_type!(Ticker, String, {
    lower: |t| t.as_str().to_string(),
    try_lift: |s| Ticker::parse(&s).ok_or_else(|| uniffi::deps::anyhow::anyhow!("not a ticker: {}", s)),
});

impl FromStr for Ticker {
    type Err = TickerError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ticker::parse(s.trim()).ok_or(TickerError::InvalidSymbol)
    }
}

#[derive(Debug)]
pub enum TickerError {
    InvalidSymbol,
}

impl std::fmt::Display for Ticker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Debug for Ticker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl serde::Serialize for Ticker {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, uniffi::Enum)]
pub enum Period {
    ThreeMonths,
    SixMonths,
    NineMonths,
    TwelveMonths,
    PointInTime,
}

impl std::fmt::Display for Period {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Period::ThreeMonths => "3m",
            Period::SixMonths => "6m",
            Period::NineMonths => "9m",
            Period::TwelveMonths => "12m",
            Period::PointInTime => "pit",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Period {
    type Err = PeriodError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();

        let lower = trimmed.to_lowercase();
        // EDGAR writes "3 Months Ended", company reports write "Three Months Ended".
        // For fiscal calendars counted in weeks, EDGAR rounds to whole months:
        // PepsiCo's 36-week year to date is "8 Months Ended", so any count of
        // months maps to the nearest quarter boundary.
        if let Some(months) = MONTHS.captures(&lower).and_then(|c| c[1].parse::<u32>().ok()) {
            // Only lengths a quarter, half or year rounds to; anything else
            // (a one-month stub period after an acquisition) is not a quarter.
            match months {
                3 => Ok(Period::ThreeMonths),
                5..=6 => Ok(Period::SixMonths),
                8..=9 => Ok(Period::NineMonths),
                12..=13 => Ok(Period::TwelveMonths),
                _ => Err(PeriodError::InvalidPeriod),
            }
        }
        else if lower.contains("three months") { Ok(Period::ThreeMonths) }
        else if lower.contains("six months") { Ok(Period::SixMonths) }
        else if lower.contains("nine months") { Ok(Period::NineMonths) }
        else if lower.contains("year ended") || lower.contains("annual") || lower.contains("twelve months") { Ok(Period::TwelveMonths) }
        // Retailers and others on 52/53-week years count in weeks: PepsiCo's
        // quarters are 12, 12, 12 and 16 weeks ("24 Weeks Ended" is its first half).
        else if let Some(weeks) = WEEKS.captures(&lower).and_then(|c| c[1].parse::<u32>().ok()) {
            match weeks {
                12..=14 | 16..=17 => Ok(Period::ThreeMonths),
                24..=27 => Ok(Period::SixMonths),
                36..=40 => Ok(Period::NineMonths),
                52..=53 => Ok(Period::TwelveMonths),
                _ => Err(PeriodError::InvalidPeriod),
            }
        }
        else { Err(PeriodError::InvalidPeriod) }
    }
}

static MONTHS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(\d{1,2}) months?\b").unwrap()
});

static WEEKS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(\d{1,2}) weeks? ended").unwrap()
});

#[derive(Debug, uniffi::Error)]
pub enum PeriodError {
    InvalidPeriod,
}

/// A statement's ticker and period: what `impl_reported!` dates its
/// values by.
pub trait Statement {
    fn ticker(&self) -> Ticker;
    fn period(&self) -> Period;
}

#[cfg(test)]
mod ticker_tests {
    use super::Ticker;

    #[test]
    fn parse() {
        assert_eq!("ko".parse::<Ticker>().unwrap(), Ticker::new("KO"));
        assert_eq!("BRK-B".parse::<Ticker>().unwrap().as_str(), "BRK-B");
        assert_eq!(Ticker::new("NVDA").to_string(), "NVDA");
        assert!("".parse::<Ticker>().is_err());
        assert!("TOOLONGSYMBOL".parse::<Ticker>().is_err());
        assert!("A B".parse::<Ticker>().is_err());
    }
}

#[cfg(test)]
mod period_tests {
    use super::Period;

    #[test]
    fn weeks() {
        assert_eq!("12 Weeks Ended".parse::<Period>().unwrap(), Period::ThreeMonths);
        assert_eq!("24 Weeks Ended".parse::<Period>().unwrap(), Period::SixMonths);
        assert_eq!("36 Weeks Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert_eq!("53 Weeks Ended".parse::<Period>().unwrap(), Period::TwelveMonths);
        assert_eq!("3 Months Ended".parse::<Period>().unwrap(), Period::ThreeMonths);
        assert_eq!("5 Months Ended".parse::<Period>().unwrap(), Period::SixMonths);
        assert_eq!("8 Months Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert_eq!("12 Months Ended".parse::<Period>().unwrap(), Period::TwelveMonths);
        assert_eq!("Nine Months Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert!("2 Months Ended".parse::<Period>().is_err());
        assert!("0 Months Ended".parse::<Period>().is_err());
        assert!("4 Weeks Ended".parse::<Period>().is_err());
    }
}
