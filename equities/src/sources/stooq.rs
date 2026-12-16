//! Stooq's daily prices: one text file per symbol, as in its bulk download
//! and as the Mac uploads them to iCloud ("stooq/zroz.us.txt"), each line
//!
//! ```text
//! <TICKER>,<PER>,<DATE>,<TIME>,<OPEN>,<HIGH>,<LOW>,<CLOSE>,<VOL>,<OPENINT>
//! XYZ.US,D,20200828,000000,12.029,12.448,12.639,12.863,1937.4,0
//! ```
//!
//! Prices adjusted for splits and dividends: total returns.

use chrono::NaiveDate;

/// A day's close.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DailyClose {
    pub day: NaiveDate,
    pub close: f64,
}

/// The closes in a Stooq daily file, oldest first; lines it can't read
/// (the header, a blank) left out.
#[uniffi::export]
pub fn stooq_daily(text: String) -> Vec<DailyClose> {
    let mut out: Vec<DailyClose> = text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split(',').collect();
        let day = NaiveDate::parse_from_str(f.get(2)?, "%Y%m%d").ok()?;
        let close: f64 = f.get(7)?.trim().parse().ok()?;
        (close > 0.0).then_some(DailyClose { day, close })
    }).collect();
    out.sort_by_key(|c| c.day);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_files_closes() {
        let c = stooq_daily("<TICKER>,<PER>,<DATE>,<TIME>,<OPEN>,<HIGH>,<LOW>,<CLOSE>,<VOL>,<OPENINT>\nXYZ.US,D,20200831,000000,1,2,0.5,12.5,10,0\nXYZ.US,D,20200828,000000,1,2,0.5,12.0,10,0\n".into());
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].day, c[0].close), (NaiveDate::from_ymd_opt(2020, 8, 28).unwrap(), 12.0));
    }
}
