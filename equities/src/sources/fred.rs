//! FRED (the St. Louis Fed): a series is one request for its whole history,
//! `fredgraph.csv`, which needs no API key.

use std::sync::Arc;

use chrono::NaiveDate;

use super::{Header, Http};
use crate::measures::Observation;

const URL: &str = "https://fred.stlouisfed.org/graph/fredgraph.csv";

/// Generic, naming no one. FRED's edge resets HTTP/2 streams for some
/// User-Agents (`lib-fred`, a browser's) and not others; this one passes.
pub const USER_AGENT: &str = "lib-fetch";

/// A series' address.
pub fn url(id: &str) -> String {
    format!("{}?id={}", URL, id)
}

/// FRED's CSV: a header, then `date,value` rows, "." (or nothing) where it
/// has no value. Each observation dated at the start of its period.
pub fn parse(csv: &str) -> Result<Vec<(NaiveDate, Option<f64>)>, String> {
    let mut out = Vec::new();
    for (i, line) in csv.lines().enumerate().skip(1) {
        let line = line.trim();
        if line.is_empty() { continue }
        let malformed = || format!("line {}: {:?}", i + 1, line);
        let (d, v) = line.split_once(',').ok_or_else(malformed)?;
        let date = NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| malformed())?;
        let value = match v.trim() {
            "" | "." => None,
            v => Some(v.parse().map_err(|_| malformed())?),
        };
        out.push((date, value));
    }
    Ok(out)
}

/// A series as fetched: its points (seconds since 1970, UTC midnight of each
/// observation's date; those without a value left out), or why not.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FredSeries {
    pub id: String,
    pub points: Vec<Observation>,
    pub error: Option<String>,
}

/// Each of `ids` from FRED, through `http`, one after another. A series
/// that fails (no such series, the network) carries its error; the rest
/// still come. Async, for the apps; Rust's own threads wait with
/// `futures::executor::block_on`.
#[uniffi::export]
pub async fn fred_series(http: Arc<dyn Http>, ids: Vec<String>) -> Vec<FredSeries> {
    let headers = vec![Header { name: "User-Agent".into(), value: USER_AGENT.into() }];
    let mut all = Vec::new();
    for id in ids {
        let got = http.get(url(&id), headers.clone()).await.map_err(|e| e.to_string()).and_then(|r| {
            if r.status != 200 { return Err(format!("HTTP {}", r.status)) }
            let csv = String::from_utf8(r.body).map_err(|e| e.to_string())?;
            parse(&csv)
        });
        all.push(match got {
            Ok(rows) => FredSeries {
                id,
                points: rows.into_iter().filter_map(|(d, v)| Some(Observation {
                    time: d.and_hms_opt(0, 0, 0)?.and_utc().timestamp() as f64,
                    value: v?,
                })).collect(),
                error: None,
            },
            Err(e) => FredSeries { id, points: vec![], error: Some(e) },
        });
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{HttpError, HttpReply};
    use std::sync::Mutex;

    /// Replies from a table, recording what was asked.
    struct Canned(Mutex<Vec<String>>);

    #[async_trait::async_trait]
    impl Http for Canned {
        async fn get(&self, url: String, headers: Vec<Header>) -> Result<HttpReply, HttpError> {
            assert!(headers.iter().any(|h| h.name == "User-Agent" && h.value == USER_AGENT));
            self.0.lock().unwrap().push(url.clone());
            match url.as_str() {
                u if u.ends_with("id=GS10") => Ok(HttpReply { status: 200, body: b"observation_date,GS10\n2020-01-01,1.76\n2020-02-01,.\n2020-03-01,0.87\n".to_vec() }),
                u if u.ends_with("id=NOPE") => Ok(HttpReply { status: 404, body: vec![] }),
                _ => Err(HttpError::Transport { message: "offline".into() }),
            }
        }
    }

    #[test]
    fn fetches_each_series_and_keeps_going() {
        let http = Arc::new(Canned(Mutex::new(vec![])));
        let got = futures::executor::block_on(fred_series(http.clone(), vec!["GS10".into(), "NOPE".into(), "OTHER".into()]));
        assert_eq!(got[0].error, None);
        assert_eq!(got[0].points, vec![
            Observation { time: 1577836800.0, value: 1.76 },   // 2020-01-01
            Observation { time: 1583020800.0, value: 0.87 },   // 2020-03-01; February had none
        ]);
        assert_eq!(got[1].error.as_deref(), Some("HTTP 404"));
        assert_eq!(got[2].error.as_deref(), Some("offline"));
        assert_eq!(http.0.lock().unwrap()[0], "https://fred.stlouisfed.org/graph/fredgraph.csv?id=GS10");
    }

    #[test]
    fn reads_the_fixture() {
        let rows = parse(include_str!("../../testdata/GS10.csv")).unwrap();
        assert!(rows.len() > 800 && rows[0].0 == NaiveDate::from_ymd_opt(1953, 4, 1).unwrap());
    }
}
