//! The Fama-French factors as Kenneth French publishes them, a month's
//! returns. Reading his files is equities' (equities::sources::french).

/// One month's factor returns, as fractions (French publishes percent).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Factors {
    /// The market over the risk-free rate.
    pub mkt_rf: f64,
    /// Small minus big.
    pub smb: f64,
    /// High minus low book-to-market: value.
    pub hml: f64,
    /// Robust minus weak operating profitability.
    pub rmw: f64,
    /// Conservative minus aggressive investment.
    pub cma: f64,
    /// The one-month Treasury bill.
    pub rf: f64,
    /// Winners minus losers over the year before (skipping the last month).
    pub mom: f64,
}
