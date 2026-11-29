# Honda Motor (HMC, 7267.T)

Notes from 2026-11-29: Honda as its two businesses, from its own split
(`hmc/mod.rs`; the industry comparison is in `auto/FINANCE.md`).

```sh
cargo test -p equities --lib hmc
cargo run --release -p backtest --example captives
```

## Where the split is

Honda's 20-F gives its financial services segment's assets and profit,
not a balance sheet; its results on EDGAR (6-K) don't carry the split
either. The "Consolidated Financial Summary" it publishes with each
year's results on its investor relations site does: unaudited statements
of financial position and of cash flows divided into "non-financial
services businesses" and "finance subsidiaries", with the reconciling
items between them. Six summaries (2018–2026, listed in `mod.rs`) give
March 2017 to 2026, each year tested to sum to the consolidated assets,
liabilities and profit before income taxes. Profit before income taxes is
the last line split, so the returns here are **before tax**, unlike Ford's,
GM's and Toyota's.

## By year

ROE is profit before income taxes over net assets a year before; A/E
assets per yen of net assets; D/E financing liabilities per yen of net
assets. The reconciling items (dividends the finance subsidiaries pay the
parent, from fiscal 2020; intercompany balances) sit with the automotive
part.

| Fiscal year | Consolidated ROE (pre-tax) | A/E | Automotive ROE | A/E | D/E | Finance subsidiaries' ROE | A/E | D/E | Their share of assets |
|---|---|---|---|---|---|---|---|---|---|
| 2018 | 15% | 2.3 | 15% | 1.6 | 0.1 | 13% | 4.8 | 3.3 | 49% |
| 2019 | 12% | 2.4 | 12% | 1.6 | 0.1 | 12% | 4.8 | 3.3 | 50% |
| 2020 | 9% | 2.5 | 9% | 1.6 | 0.1 | 10% | 4.9 | 3.3 | 50% |
| 2021 | 11% | 2.3 | 9% | 1.6 | 0.1 | 17% | 4.6 | 3.1 | 49% |
| 2022 | 11% | 2.2 | 10% | 1.6 | 0.1 | 14% | 4.3 | 2.8 | 47% |
| 2023 | 8% | 2.1 | 8% | 1.6 | 0.1 | 9% | 4.0 | 2.4 | 45% |
| 2024 | 14% | 2.3 | 16% | 1.6 | 0.1 | 9% | 4.5 | 3.0 | 47% |
| 2025 | 10% | 2.4 | 11% | 1.6 | 0.1 | 9% | 5.3 | 3.7 | 51% |
| 2026 | −3% | 2.8 | −7% | 1.8 | 0.1 | 8% | 5.4 | 3.9 | 52% |

Residual income's persistence (8 years, too few to tell): consolidated
0.09 ± 0.63, automotive −0.11 ± 0.74, finance subsidiaries 0.59 ± 0.30.

**What it says:**

- **Honda's car business is built like Toyota's**: 1.6 of assets to each of
  net assets and 0.1 of debt, every year. Its ¥4.6tn of cash (March 2026)
  is nearly four times its financing liabilities (¥1.2tn).
- **Fiscal 2026 broke the run.** The car and motorcycle businesses lost
  ¥549bn before tax, after about ¥1.45tn of charges on electric vehicles
  it stopped making in North America and China; the finance subsidiaries
  earned ¥241bn as usual.
- **Its lender is the least levered of the four**: 2.4 to 3.9 of debt to
  each of equity, against Toyota Financial Services' 6, GM Financial's 7
  and Ford Credit's 10. Like the others it holds about half the group's
  assets (45–52%), most of it in North America.

## To do

- The summaries before 2018 (Honda has presented the split since US GAAP
  days); the earlier PDFs weren't found by search.
