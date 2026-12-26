//! The commitments companies announce in their 8-Ks (items 1.01, 7.01,
//! 8.01) and the press releases with them: each sentence naming a party to
//! the compute economy (parties.txt) with an amount and an agreement's
//! words, read by perl/agreements_rs.pl into agreements_filed.rs. A
//! sentence states what the filer said: whose money goes which way is
//! equities::commitments' reading, by the parties' roles.

use chrono::NaiveDate;

/// A sentence of a filing naming a party and an amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stated {
    /// Whose filing it is.
    pub ticker: &'static str,
    /// The deal's first side: the filer as a party (parties.txt's name), or,
    /// where the filer quotes a deal between two others, the other one.
    pub filer: &'static str,
    /// The party it names.
    pub party: &'static str,
    pub filed: NaiveDate,
    pub accession: &'static str,
    pub document: &'static str,
    pub usd: f64,
    /// Megawatts, where it's a commitment of power (a power purchase
    /// agreement) rather than of money (`usd` 0).
    pub mw: f64,
    /// Said of the future (src/patterns/releases.txt's forward).
    pub forward: bool,
    /// A guarantee (a backstop, credit support), not a payment.
    pub guarantee: bool,
    /// An option's value (renewals, extensions, "up to"), not what's
    /// committed.
    pub option: bool,
    pub said: &'static str,
}

pub use super::agreements_filed::STATED;

/// What a filer stated, oldest first.
pub fn by(ticker: &str) -> Vec<Stated> {
    STATED.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker)).copied().collect()
}
