# equities

Companies' financial statements, read from what they file (SEC EDGAR, Japan's
EDINET, Taiwan's MOPS), valued against their prices and the rates (FRED), and
served to an app; and a portfolio measured against r.

    src/lib.rs        the library: the accounting. Items, Reported, Filed, the
                      Statements interface, derived quarters, valuation,
                      returns, series: pure, no IO
    src/main.rs       running it serves it: the API the app reads
                      (api.atec.pub), over Connect, from Postgres (API.md);
                      the `server` feature, on by default
    proto/            the API's contract
    tsla/ gs/ tm/ ... the company modules: each company's own elements,
                      names, corrections, and statements as transcribed
    edgar/ edinet/ mops/  the sources: fetch, cache, and read their own
                      formats into equities' items
    fred/ tiingo/     rates and prices
    plaid/            the portfolio, read-only
    store/            Postgres and the batch jobs (store-equities, ...)
    backtest/         backtests
    nightly/          the launchd jobs; grafana/ the dashboards

    cargo run                                  # the API
    cargo add equities --no-default-features   # the library alone

The notes: CAPITAL.md (r, the equity premium, rates of return), VALUATION.md,
FORECASTING.md, TAIWAN.md, DATA.md.

From atecce/lib, where it began on 2026-05-25: this history is that
repository's, filtered to these folders, then flattened.
