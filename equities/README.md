# equities

Companies' financial statements as accounting: the vocabulary of items and
the values reported against them, the statements each company presents, the
derivations (quarters from year-to-date totals, expenses as magnitudes,
captive finance arms separated from their makers), and the models that value
a company and test strategies against history. Pure: no network, no files,
no database. What reads the filings and prices into it, and serves it to
the app, is atecce/optimates.

    src/lib.rs          items, Reported, Filed, derived quarters, the
                        Statements interface; series, returns (XIRR),
                        measures, valuation, the Treasury yield as r
    src/captive.rs      car makers' lenders separated from the makers
                        (auto/FINANCE.md)
    aapl/ brk/ tsla/ ...the company modules: each company's own elements,
                        names, corrections, and statements as transcribed,
                        with the notes on its history (README.md)
    valuation/          valuation models fitted and scored out of sample
                        (MODELS.md)
    backtest/           tests of strategies on history: the random walk,
                        filter rules, the Fama-French test of a signal
                        (FORECASTING.md)
    release-library.sh  the xcframework the apps link, through uniffi

    cargo test -p equities -p valuation -p backtest

The notes: CAPITAL.md (r, the equity premium, rates of return), MODELS.md
and VALUATION.md (valuation), OHLSON.md, FORECASTING.md, MONEY.md,
TAIWAN.md, semis/, auto/FINANCE.md.

It began here on 2026-05-25, lived in atecce/equities from 2026-11-28 to
2026-11-29, and came back: the commits from that time are replayed here
(their Replayed-from trailers name the originals), filtered to these
folders. The rest of that repository, with its history, is atecce/optimates'
(the server at its root, the sources and store under data/).
