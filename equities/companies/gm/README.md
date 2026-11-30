# General Motors (GM)

Notes from 2026-11-29: GM with GM Financial taken out (`equities::captive`;
the industry comparison is in `industries/auto/FINANCE.md`). Reproduce with

```sh
store-equities GM CIK804269                              # GM, and General Motors Financial (no listing)
cargo run --release -p store --example captives
```

General Motors Financial Company (CIK 804269) files its own 10-K. GM's old
lender, GMAC, was sold in 2006, needed a bailout in 2008 and became Ally
Bank. GM bought AmeriCredit, a subprime auto lender, in October 2010 and
renamed it GM Financial, then bought Ally's international operations in
2013. GM Financial's net income is in Postgres from 2013.

## By year

| Year | Consolidated ROE | A/E | Automotive ROE | A/E | D/E | Assets | GM Financial ROE | A/E | D/E | GM Financial's share of assets |
|---|---|---|---|---|---|---|---|---|---|---|
| 2014 | 9% | 5.0 | 9% | 4.6 | 0.3 | $130bn | 9% | 6.5 | 5.1 | 27% |
| 2015 | 27% | 4.9 | 32% | 4.0 | 0.3 | $129bn | 9% | 8.2 | 6.7 | 34% |
| 2016 | 24% | 5.1 | 27% | 3.8 | 0.3 | $134bn | 9% | 10.1 | 8.5 | 40% |
| 2017 | −9% | 6.1 | −13% | 4.7 | 0.5 | $115bn | 8% | 9.4 | 7.8 | 46% |
| 2018 | 23% | 5.9 | 26% | 4.3 | 0.5 | $117bn | 15% | 9.4 | 7.8 | 48% |
| 2019 | 17% | 5.5 | 19% | 4.1 | 0.5 | $119bn | 13% | 8.6 | 7.0 | 48% |
| 2020 | 15% | 5.2 | 15% | 3.9 | 0.6 | $121bn | 16% | 8.4 | 6.8 | 48% |
| 2021 | 22% | 4.1 | 20% | 2.8 | 0.4 | $131bn | 28% | 8.2 | 6.7 | 46% |
| 2022 | 17% | 3.9 | 15% | 2.7 | 0.3 | $141bn | 22% | 8.2 | 6.5 | 46% |
| 2023 | 15% | 4.2 | 15% | 2.9 | 0.3 | $141bn | 15% | 8.5 | 6.8 | 48% |
| 2024 | 9% | 4.4 | 9% | 2.9 | 0.3 | $139bn | 12% | 9.3 | 7.5 | 50% |
| 2025 | 4% | 4.6 | 1% | 3.1 | 0.4 | $141bn | 14% | 8.9 | 7.2 | 50% |

Residual income's persistence ($`r = 9\%`$, 11 years): consolidated
0.15 ± 0.33, automotive −0.00 ± 0.31, GM Financial 0.82 ± 0.21.

**What it says:**

- **GM rebuilt a lender as large as its car business.** GM Financial went
  from 27% of GM's assets in 2014 to 50% in 2024, lending to buyers of
  GM's own cars instead of mostly subprime used ones, and taking on
  leverage as it went (D/E from 5.1 to 7.2).
- **GM Financial is the steadier earner**: ROE of 8–16% most years, 22–28%
  in 2021–2022's used-car boom, and the most persistent residual income
  (0.82) of any part of Ford or GM.
- **GM's car business carries little debt**: 0.3 to 0.6 of each dollar of
  equity, less than Ford's. Its ROE fell from 20% (2021) to 1% (2025) with
  Cruise's write-off, the restructuring in China and the electric-vehicle
  charges.

## Caveats

- **Eliminations are large for GM.** Its segments' assets sum to $73bn
  more than the consolidated total (2025): what GM's businesses owe one
  another, eliminated in consolidation. The automotive part here, a
  residual, carries them, so its assets and A/E are approximate.
