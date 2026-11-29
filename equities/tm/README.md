# Toyota Motor (TM, 7203.T)

Notes from 2026-11-29: Toyota as its two businesses, from its own split
(`tm/mod.rs`; the industry comparison is in `auto/FINANCE.md`).

```sh
cargo test -p equities --lib tm
cargo run --release -p backtest --example captives
```

## What the data covers

| | |
|---|---|
| Statements (20-F, EDGAR, as TM) | annual, fiscal years to March 31, in yen, IFRS |
| Statements (有価証券報告書, EDINET, as 7203.T) | quarterly, the same company (filer E02144) |
| By business | fiscal 2025 and 2026, transcribed from the 20-F's Item 5 (0001193125-26-264811) |
| Toyota Motor Credit (CIK 834071) | the US lender's own 10-K, in Postgres as an issuer without a listing: part of Toyota Financial Services, not all of it |

## By business

Toyota presents its statement of financial position, income statement and
cash flows split into "Non-Financial Services Businesses" and "Financial
Services Business", with the eliminations between them. It does so in the
20-F's text, not its XBRL, so `tm/mod.rs` transcribes them as Berkshire's
are (`brk/mod.rs`): each business is a struct, and the company composes
them. Tests check every total against the filing's, within the table's
rounding. `composed()` gives the same `captive::Composed` that Ford and GM
are split into.

| Fiscal 2026 (to March 31) | Non-financial services | Financial services |
|---|---|---|
| Assets | ¥53.4tn | ¥53.7tn |
| Cash and other financial assets | ¥13.1tn | ¥4.3tn |
| Loans and leases (receivables) | | ¥39.0tn |
| Debt | ¥2.8tn | ¥40.9tn |
| Net assets | ¥34.4tn | ¥6.6tn |
| Operating income | ¥2.92tn | ¥0.85tn |
| Net income to Toyota | ¥3.25tn | ¥0.62tn |
| ROE on net assets a year before | 10% | 11% |

Eliminations: ¥−1.6tn of assets and of liabilities, ¥−16bn of net income.

**What it says:**

- **The lender is half of Toyota**: ¥53.7tn of ¥105.5tn in assets, with
  ¥40.9tn of debt against ¥6.6tn of net assets (6.2 to 1, the least
  levered of the three big lenders; Ford Credit's is 9.6).
- **The car business is nearly debt free**: ¥2.8tn of debt against
  ¥13.1tn of cash and financial assets, net cash of about ¥10tn, at 1.5 of
  assets to each of net assets. Consolidated, Toyota looks as leveraged as
  a bank; the car maker in it is far less leveraged than Ford's or
  GM's.
- **Operating income fell 29% in fiscal 2026**, from ¥4.12tn to ¥2.92tn,
  with US tariffs, while the lender's rose 25%, to ¥0.85tn: as for Ford
  and GM, the lender is the steadier half.

## To do

- The same split from earlier 20-Fs, to fit persistence by business as
  for Ford and GM.
- Its cash flows by business, which the 20-F also gives.
