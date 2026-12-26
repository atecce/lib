# Tesla (TSLA)

Notes from 2026-11-29: residual income on Tesla since its IPO, as
`src/companies/aapl/README.md` and `src/companies/nvda/README.md` do for Apple and NVIDIA. Reproduce
with

```sh
cargo run --release -p load --example persistence -- TSLA      # r = 9%
cargo test -p equities --lib tsla
```

## What the data covers

| | |
|---|---|
| Statements (XBRL, EDGAR) | 2009–2026: all of Tesla's public life |
| Regulatory credits | the 10-Ks' income statements, 2020–2025 (`tsla_AutomotiveRegulatoryCredits`, then a revenue member) |
| Prices (Tiingo) | 2010 (the IPO)–2026, daily |
| Industry | SIC 3711, motor vehicles and passenger car bodies |

Tesla was founded in 2003 by Martin Eberhard and Marc Tarpenning; Elon
Musk led its first round in 2004 and has been CEO since October 2008. It
went public on June 29, 2010, at $17 a share, the first American car maker
to do so since Ford in 1956. XBRL began about when it listed, so unlike
Apple's and NVIDIA's there is no history before it to transcribe.

## Residual income and what the price implied

With $`r = 9\%`$, residual income $`x^a_t = E_t - r\,B_{t-1}`$, market value
$`M`$ the year end's close times the shares outstanding, and the implied
decay $`\omega = R(M - B)/(x^a + M - B)`$ where residual income is positive
and the price above book. Regulatory credits are revenue from selling
emission credits to car makers that fall short of the rules; they cost
Tesla almost nothing, so nearly all of each dollar is profit.

| Year | Cars | ROE | Gross margin | Residual income | Market value | M/B | ω implied | Implied growth | Regulatory credits | Net income (common) |
|---|---|---|---|---|---|---|---|---|---|---|
| 2011 | the Roadster | −123% | 30% | −$0.3bn | $3bn | 13.3 | | | | |
| 2012 | the Model S | −177% | 7% | −$0.4bn | $4bn | 31.1 | | | | |
| 2013 | | −59% | 23% | −$0.1bn | $19bn | 27.8 | | | | |
| 2014 | | −44% | 28% | −$0.4bn | $28bn | 30.7 | | | | |
| 2015 | the Model X | −97% | 23% | −$1.0bn | $32bn | 29.1 | | | | |
| 2016 | SolarCity | −62% | 23% | −$0.8bn | $35bn | 7.3 | | | | |
| 2017 | the Model 3 | −41% | 19% | −$2.4bn | $53bn | 12.4 | | | | |
| 2018 | "production hell" | −23% | 19% | −$1.4bn | $57bn | 11.7 | | | | |
| 2019 | Shanghai | −18% | 17% | −$1.3bn | $76bn | 11.5 | | | | |
| 2020 | the Model Y | 11% | 21% | $0.1bn | $677bn | 30.5 | 1.09 | +9.0% | $1.58bn | $0.72bn |
| 2021 | | 25% | 25% | $3.5bn | $1,092bn | 36.2 | 1.09 | +8.6% | $1.47bn | $5.52bn |
| 2022 | Berlin, Austin | 42% | 26% | $9.8bn | $390bn | 8.7 | 1.06 | +6.0% | $1.78bn | $12.56bn |
| 2023 | price cuts | 34% | 18% | $11.0bn | $791bn | 12.6 | 1.07 | +7.4% | $1.79bn | $15.00bn |
| 2024 | | 11% | 18% | $1.5bn | $1,299bn | 17.8 | 1.09 | +8.9% | $2.76bn | $7.09bn |
| 2025 | | 5% | 18% | −$2.8bn | $1,688bn | 20.5 | | | $1.99bn | $3.79bn |

**Realized:** Tesla's own $`\omega`$ fits at 1.05 ± 0.21 over 14 years,
about the 1.02 its industry pools at and above the market's 0.88. But
nine of those years are losses, so the fit mostly says that losses
persisted, not that a profit did.

**What it says:**

- **For nine years the price was all expectation.** Residual income was
  negative every year from the IPO to 2019, and the market paid 7 to 31
  times book throughout. Section 8's formula can't read that ($`\omega`$
  needs positive residual income). In Ohlson's terms all the value was in
  the other information $`\nu`$: what the market expected the Model S, 3
  and Y to earn later.
- **The profits, when they came, rested partly on rivals' compliance.**
  In 2020, Tesla's first profitable year, regulatory credits ($1.58bn) were
  twice its net income ($0.72bn): without them it lost money. By 2022 they
  were 14% of it. In 2025 they were half of it again ($1.99bn of $3.79bn),
  and they shrink as other car makers build their own electric cars and as
  the rules that create them are loosened.
- **2022–2023 were a car maker's best years, briefly.** ROE of 34–42% and
  gross margin of 26%, far above what volume car makers earn, with the
  Berlin and Austin factories opening. 2023's net income includes a
  one-time tax benefit of about $5.9bn (a valuation allowance released),
  so its real peak was 2022. Then price cuts to defend volume took gross
  margin to 18%, and residual income fell from $11bn to −$2.8bn in two
  years.
- **The price now prices something other than cars.** In 2025, with
  residual income negative again, the market paid $1.7 trillion, 20 times
  book: more than the rest of the industry put together, for a company
  earning less than its cost of equity. As before 2020, the value is in
  $`\nu`$, now robotaxis and robots, not in the statements.

## Against its industry

The car makers in Postgres, each one's $`\omega`$ fitted the same way:

| Ticker | ω | Years |
|---|---|---|
| F (Ford) | −0.14 ± 0.32 | 13 |
| GM | 0.25 ± 0.25 | 14 |
| HMC (Honda) | 0.53 ± 0.66 | 8 |
| 7203.T (Toyota) | 0.65 ± 0.23 | 14 |
| PCAR (Paccar) | 0.90 ± 0.17 | 14 |
| **TSLA** | **1.05 ± 0.21** | 14 |
| RACE (Ferrari) | 1.09 ± 0.09 | 8 |

Ford's and GM's persistence is near zero: residual income on book is noise
there. That is partly the business (cyclical, capital-heavy), and partly
the statements: each consolidates a lender (Ford Credit, GM Financial)
whose balance sheet is a bank's, so book value and earnings mix two
businesses with different returns and different leverage. Tesla, with no
captive lender, isn't comparable to them until they're separated (see
`industries/auto/FINANCE.md`). Of these, only Tesla reports a gross profit.

## The whole price history

From the IPO on June 29, 2010, adjusted closes against SPY:

```sh
cargo run --release -p load --example eras -- TSLA SPY 2010-06-29="IPO: the Roadster, to the Model S" \
    2012-06-22="the Model S, first profit, to the 2014 high" \
    2014-09-04="Model X, Model 3, production hell, to the 2019 low" \
    2019-06-03="Shanghai, profits, the S&P 500, to the 2021 high" \
    2021-11-04="Twitter, price cuts, to the 2023 low" 2023-01-03="falling margins, robotaxi and robots"
```

| From | To | Era | Multiple | A year | Worst drawdown | SPY a year |
|---|---|---|---|---|---|---|
| 2010-06-29 | 2012-06-22 | IPO: the Roadster, to the Model S | 1.4× | +19% | −38% | +16% |
| 2012-06-22 | 2014-09-04 | the Model S, first quarterly profit (2013), to the 2014 high | 8.5× | +164% | −38% | +23% |
| 2014-09-04 | 2019-06-03 | Model X, Model 3, production hell, to the 2019 low | 0.6× | −9% | −54% | +9% |
| 2019-06-03 | 2021-11-04 | Shanghai, profits, the S&P 500, to the 2021 high | 34× | +330% | −61% | +27% |
| 2021-11-04 | 2023-01-03 | Twitter, price cuts, to the 2023 low | 0.3× | −68% | −74% | −15% |
| 2023-01-03 | 2026-11-20 | falling margins, robotaxi and robots | 3.2× | +35% | −54% | +18% |
| 2010-06-29 | 2026-11-20 | **the whole history** | **217×** | **+39%** | −74% | +14% |

- **Almost all of it came in two and a half years**: 34× from June 2019
  to November 2021, as the Model 3 and Shanghai turned Tesla profitable
  and it joined the S&P 500 (December 2020). The five years before lost
  money.
- **The worst fall followed Musk's purchase of Twitter** (October 2022)
  and the price cuts: 74% from the high.
- **Since 2023 the stock has tripled while residual income fell** to
  below zero: the clearest case in this repository of a price moving on
  $`\nu`$ against the statements.

## Caveats, seen here

- **ω on losses**: nine of fourteen years have negative residual income,
  so Tesla's ω is a fit on losses, not on an advantage that persists.
- **2023's tax benefit** inflates that year's ROE and residual income.
- **SolarCity** (2016) brought a solar business, which `mod.rs` reports
  as energy generation and storage.

## In code

`mod.rs` is Tesla's statements as it presents them (`equities::tsla`),
tested against the third quarter 2025 10-Q.

The statement structs (`BalanceSheet`, `IncomeStatement`,
`CashFlowStatement`) are generated from their specs into `filed.rs` since
2026-12-26, their doc comments in the specs; the hand-written originals
are at tag `archive/handwritten-statements`.
