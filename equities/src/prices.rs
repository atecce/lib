//! Daily closes compiled into the binary where it's built beside the store
//! (build.rs, from EQUITIES_PRICES: a source's, Stooq's adjusted closes,
//! so never in a published build). Elsewhere, empty: callers fall back to
//! the store or the network.

include!(concat!(env!("OUT_DIR"), "/prices.rs"));

#[cfg(test)]
mod tests {
    #[test]
    fn a_ticker_without_closes_has_none() {
        assert!(super::closes("NOT-A-TICKER").is_empty());
    }
}
