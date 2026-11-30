# Toyota Motor (TM, 7203.T)

Notes from 2026-11-29: Toyota as its two businesses, from its own split
(`src/companies/tm/mod.rs`; the industry comparison is in `industries/auto/FINANCE.md`).

```sh
cargo test -p equities --lib tm
cargo run --release -p store --example captives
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
20-F's text, not its XBRL, so `src/companies/tm/mod.rs` transcribes them as Berkshire's
are (`src/companies/brk/mod.rs`): each business is a struct, and the company composes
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

## By year

Each year end's totals by business, fiscal 2003–2026: `BY_BUSINESS_US_GAAP`
(2003–2019, each from its own 20-F's note on the two businesses, as first
reported) and `BY_BUSINESS` (IFRS, from fiscal 2020, which Toyota
restated when it adopted IFRS for 2021). Every year is tested to sum to
the consolidated total assets its 20-F gives. ROE is net income to Toyota
over net assets a year before; A/E assets per yen of net assets; D/E debt
per yen of net assets. Fiscal 2020's ROE divides IFRS earnings by US GAAP
net assets.

```sh
cargo run --release -p store --example captives
```

| Fiscal year | Consolidated ROE | A/E | Automotive ROE | A/E | D/E | TFS ROE | A/E | D/E | TFS's share of assets |
|---|---|---|---|---|---|---|---|---|---|
| 2004 | 16% | 2.6 | 16% | 1.8 | 0.2 | 14% | 11.5 | 9.6 | 37% |
| 2005 | 14% | 2.5 | 13% | 1.7 | 0.2 | 17% | 11.0 | 9.1 | 39% |
| 2006 | 14% | 2.6 | 15% | 1.7 | 0.2 | 13% | 10.7 | 8.9 | 40% |
| 2007 | 15% | 2.6 | 15% | 1.7 | 0.1 | 10% | 11.1 | 9.3 | 42% |
| 2008 | 14% | 2.6 | 15% | 1.6 | 0.1 | 4% | 12.7 | 10.6 | 43% |
| 2009 | −3% | 2.7 | −3% | 1.6 | 0.2 | −6% | 15.3 | 13.0 | 47% |
| 2010 | 2% | 2.8 | 1% | 1.7 | 0.2 | 14% | 12.9 | 10.8 | 44% |
| 2011 | 4% | 2.7 | 2% | 1.7 | 0.2 | 22% | 12.8 | 10.7 | 45% |
| 2012 | 3% | 2.8 | 1% | 1.8 | 0.2 | 17% | 11.4 | 9.3 | 43% |
| 2013 | 9% | 2.8 | 8% | 1.7 | 0.1 | 17% | 11.4 | 9.3 | 46% |
| 2014 | 14% | 2.7 | 14% | 1.7 | 0.1 | 14% | 11.1 | 9.1 | 46% |
| 2015 | 14% | 2.7 | 14% | 1.6 | 0.1 | 14% | 10.7 | 8.7 | 47% |
| 2016 | 13% | 2.6 | 13% | 1.6 | 0.1 | 10% | 10.0 | 8.1 | 46% |
| 2017 | 10% | 2.6 | 11% | 1.6 | 0.1 | 7% | 9.9 | 8.0 | 46% |
| 2018 | 13% | 2.5 | 12% | 1.6 | 0.1 | 23% | 8.5 | 6.8 | 46% |
| 2019 | 9% | 2.5 | 10% | 1.6 | 0.1 | 8% | 8.4 | 6.7 | 46% |
| 2020 | 10% | 2.5 | 10% | 1.6 | 0.1 | 8% | 8.5 | 6.7 | 47% |
| 2021 | 11% | 2.6 | 10% | 1.6 | 0.2 | 12% | 8.0 | 6.3 | 45% |
| 2022 | 12% | 2.5 | 11% | 1.6 | 0.1 | 14% | 7.3 | 5.6 | 47% |
| 2023 | 9% | 2.5 | 9% | 1.6 | 0.1 | 7% | 7.7 | 5.9 | 48% |
| 2024 | 17% | 2.6 | 18% | 1.5 | 0.1 | 9% | 8.2 | 6.4 | 49% |
| 2025 | 14% | 2.5 | 14% | 1.5 | 0.1 | 9% | 8.3 | 6.5 | 50% |
| 2026 | 10% | 2.6 | 10% | 1.5 | 0.1 | 11% | 8.1 | 6.2 | 51% |

Residual income's persistence ($`r = 9\%`$, 22 years): consolidated
0.51 ± 0.19, automotive **0.56 ± 0.18**, financial services 0.29 ± 0.22.

**What it says:**

- **Toyota's car business has lost money in one year of 23**: fiscal 2009,
  −3%, the financial crisis. It earned 1–2% in 2010–2012, the years of the
  unintended-acceleration recalls, the 2011 earthquake and tsunami and a
  yen at ¥80 to the dollar, and 8–18% in every other year, at 1.5 to 1.8
  of assets to each of net assets and 0.1–0.2 of debt. Ford's car business,
  over 2012–2025, ran from −33% to +90% at 3.4–13.5.
- **Its residual income persists (0.56 ± 0.18), Ford's and GM's don't**
  (−0.21 and 0.00). It is the car business itself that differs, not the
  accounting: with the lenders out, Toyota's is a steady earner and
  Ford's and GM's are not.
- **The lender is the less persistent part at Toyota**, the reverse of
  Ford and GM. Toyota Financial Services lost money in fiscal 2009 (−6%,
  at 13 of debt to each of net assets) and earned 23% in 2018, mostly the
  US tax cut's revaluation of its deferred taxes. Since 2009 it has halved
  its leverage, from 13 of debt to 6, while growing from 37% of Toyota's
  assets (2004) to 51%.
- **US GAAP and IFRS join smoothly**: fiscal 2020 is 10% and 8% either
  side of the change, in line with the years around it.

## To do

- Fiscal 2002 and before: the first 20-F on EDGAR is 2003's (2002's was
  filed on paper).
- Its cash flows by business, which the 20-F also gives.
