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
                        (industries/auto/FINANCE.md)
    src/companies/      equities::companies: a module per company (aapl,
                        brk, tsla, ...), its own elements, names,
                        corrections, and statements as transcribed, with
                        the notes on its history beside it (README.md)
    industries/         the notes across an industry: auto/ (the car makers
                        and their lenders), semis/ (design and fabs)
    valuation/          valuation models fitted and scored out of sample
                        (MODELS.md)
    backtest/           tests of strategies on history: the random walk,
                        filter rules, the Fama-French test of a signal
                        (FORECASTING.md)
    release-library.sh  the xcframework the apps link, through uniffi

    cargo test -p equities -p valuation -p backtest

The notes: CAPITAL.md (r, the equity premium, rates of return), MODELS.md
and VALUATION.md (valuation), OHLSON.md, FORECASTING.md, MONEY.md,
TAIWAN.md, industries/semis/, industries/auto/FINANCE.md; LRU.md, which
companies the devices keep.

It began here on 2026-05-25, lived in atecce/equities from 2026-11-28 to
2026-11-29, and came back: the commits from that time are replayed here
(their Replayed-from trailers name the originals), filtered to these
folders. The rest of that repository, with its history, is atecce/optimates'
(the server at its root, the sources and store under data/).

## Conventions

These hold for atecce/lib and atecce/optimates alike.

1. **Pure Rust in lib, wherever it can be pure.** Accounting, models and each
   source's logic (what to ask, how to read the reply) go in lib's
   `equities`, with no network, files or database. The caller lends I/O
   through interfaces: reqwest and Postgres on the server, URLSession and
   the app's stores on the devices.
2. **In optimates, Rust rather than Swift wherever it can be,** especially
   around the protos (the API's contract). Swift draws the screens; Rust,
   through uniffi, does the rest.
3. **As little JavaScript as possible.** CI is shell steps (git, rustup),
   not JavaScript actions; no npm in any build.
4. **History is linear: no merge commits, ever.** Work goes in small
   feature branches, each a fast-forward of the branch it extends, for the
   owner to fast-forward; a pull request is where it's discussed.
5. **Every push goes to Keybase first, then GitHub.**
6. **Secrets are never committed, logged or compiled in.** iCloud Keychain
   (for the Apple devices) and Keybase (for the server and the nightly
   jobs) mirror them.
