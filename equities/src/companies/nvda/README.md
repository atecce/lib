# NVIDIA (NVDA)

Notes from 2026-11-29: residual income on NVIDIA from its IPO, as
`src/companies/aapl/README.md` did for Apple and `src/companies/brk/README.md` for Berkshire. Reproduce
with

```sh
cargo run --release -p load --example before_xbrl -- NVDA         # fiscal 1999–2010, r = 9%
cargo run --release -p load --example persistence -- NVDA      # fiscal 2012 on
cargo test -p equities --lib nvda
```

## What the data covers

| | |
|---|---|
| Statements (10-Ks before XBRL, EDGAR) | fiscal 1999–2010: net income, equity, shares, as first reported (`BEFORE_XBRL` in `mod.rs`) |
| Statements (XBRL, EDGAR) | fiscal 2011–2026 |
| The workbooks here (`1999-04-29.xls` …) | EDGAR Online's renderings of the 10-Ks and 10-Qs of 1999–2009, the source checked for the table above |
| Prices (Tiingo) | 1999 (the IPO)–2026, daily |
| Industry | SIC 3674, semiconductors; group 367, electronic components |

NVIDIA was founded in 1993 by Jensen Huang, Chris Malachowsky and Curtis
Priem. It went public on January 22, 1999, at $12 a share, and Huang has run
it ever since, so unlike Apple's there are no CEO eras, only product ones.
Fiscal years end on the last Sunday of January: "fiscal 2024" is the year
to January 2024, mostly calendar 2023.

## Residual income and what the price implied

With $`r = 9\%`$, residual income $`x^a_t = E_t - r\,B_{t-1}`$, market value
$`M`$ the year end's close times the shares outstanding, and the implied
decay $`\omega = R(M - B)/(x^a + M - B)`$ (`VALUATION.md` section 8), where
residual income is positive and the price above book.

Fiscal 1999–2010 come from each year's own 10-K, as first reported. Two
later 10-Ks restated the year before: the 2002 10-K, filed late (an NT 10-K
on April 29) after the audit committee's review of earlier accounting, and
the 2007 10-K, for options backdating. Each ROE divides by the prior
equity as the same 10-K shows it. Fiscal 2011 is missing: it is the first
year in XBRL, and the persistence example needs a year before it.

| Fiscal year | Products | ROE | Gross margin | Residual income | Market value | M/B | ω implied | Implied growth |
|---|---|---|---|---|---|---|---|---|
| 1999 | RIVA TNT; the IPO | (48%) | | $0.00bn | $0.5bn | 8.5 | 1.08 | +8.2% |
| 2000 | GeForce 256 | 59% | | $0.03bn | $1.2bn | 9.3 | 1.06 | +5.7% |
| 2001 | GeForce 2; 3dfx's assets | 80% | | $0.09bn | $3.5bn | 8.6 | 1.06 | +5.9% |
| 2002 | the Xbox | 43% | | $0.14bn | $9.8bn | 12.8 | 1.07 | +7.3% |
| 2003 | GeForce FX | 12% | | $0.02bn | $1.6bn | 1.7 | 1.06 | +5.5% |
| 2004 | | 8% | | −$0.01bn | $3.8bn | 3.6 | | |
| 2005 | GeForce 6, SLI | 10% | | $0.01bn | $3.8bn | 3.2 | 1.09 | +8.8% |
| 2006 | GeForce 7 | 26% | | $0.20bn | $7.9bn | 5.4 | 1.06 | +5.8% |
| 2007 | GeForce 8 (G80), CUDA | 30% | | $0.31bn | $11.4bn | 5.7 | 1.05 | +5.5% |
| 2008 | | 40% | | $0.62bn | $13.9bn | 5.3 | 1.03 | +3.3% |
| 2009 | defective laptop chips | −1% | | −$0.27bn | $4.2bn | 1.7 | | |
| 2010 | | −3% | | −$0.28bn | $8.6bn | 3.2 | | |
| 2012 | Tegra | 18% | 51% | $0.3bn | $9bn | 2.2 | 1.03 | +3.0% |
| 2013 | Kepler | 14% | 52% | $0.2bn | $8bn | 1.6 | 1.02 | +2.1% |
| 2014 | | 9% | 55% | $0.0bn | $9bn | 1.9 | 1.09 | +8.9% |
| 2015 | | 14% | 56% | $0.2bn | $11bn | 2.6 | 1.06 | +5.5% |
| 2016 | | 14% | 56% | $0.2bn | $16bn | 3.5 | 1.07 | +7.0% |
| 2017 | Pascal; deep learning | 37% | 59% | $1.3bn | $66bn | 11.4 | 1.07 | +6.8% |
| 2018 | Volta; crypto mining | 53% | 60% | $2.5bn | $147bn | 19.7 | 1.07 | +7.1% |
| 2019 | the crypto glut | 55% | 61% | $3.5bn | $97bn | 10.4 | 1.05 | +4.9% |
| 2020 | | 30% | 62% | $2.0bn | $153bn | 12.6 | 1.08 | +7.5% |
| 2021 | Ampere; Mellanox | 35% | 62% | $3.2bn | $322bn | 19.1 | 1.08 | +7.9% |
| 2022 | | 58% | 65% | $8.2bn | $573bn | 21.5 | 1.07 | +7.4% |
| 2023 | gaming slump; Arm deal dropped | 16% | 57% | $2.0bn | $503bn | 22.8 | 1.09 | +8.6% |
| 2024 | Hopper (H100); ChatGPT | 135% | 73% | $27.8bn | $1,526bn | 35.5 | 1.07 | +7.0% |
| 2025 | Blackwell | 170% | 75% | $69.0bn | $3,480bn | 43.9 | 1.07 | +6.8% |
| 2026 | | 151% | 71% | $112.9bn | $4,560bn | 29.0 | 1.06 | +6.3% |

Fiscal 1999's ROE divides by equity before the IPO ($8.6M), so it says
nothing.

**Realized:** residual income grew **53% a year** from fiscal 2012 to 2026,
and NVIDIA's own $`\omega`$ fits at **1.75 ± 0.20** over 14 years: the
highest persistence in its industry, and among the top three of the 457
companies in Postgres. Its industry pools at 1.16 ± 0.07 (SIC 367*, 22 issuers,
TSMC at 1.20, AMD at 0.62, Intel at 0.80), and the market at 0.88.

**What it says:**

- **The market never priced NVIDIA's advantage as fading**, as with Apple.
  Every year with positive residual income implied $`\omega`$ at or above 1:
  growth forever, priced at 2% to 9% a year. The level hardly moved in 27
  years. In fiscal 2002, at 12.8 times book, the price assumed 7.3% growth;
  in 2025, at 43.9 times book, 6.8%. The multiples rose because residual
  income did, not because the assumed growth did.
- **The first decade was an ordinary chip company's, and the price knew
  it.** ROE fell from 80% to 8% in three years after the 2002 peak, and
  M/B fell from 12.8 to 1.7. Graphics chips are a cyclical business, and
  rivals (3dfx, whose assets NVIDIA bought in 2000, then ATI) competed
  each generation away. Residual income turned negative twice, in fiscal
  2004 and in 2009–2010.
- **CUDA (November 2006) is invisible in the statements for ten years.**
  Making the graphics chip a general-purpose processor cost research and
  development, expensed as incurred, while residual income stayed near
  zero from 2009 to 2016. The price kept M/B between 1.6 and 3.5, the
  market's view of a company earning about its cost of equity, through all
  of it. AlexNet, which won the 2012 ImageNet contest on two NVIDIA gaming
  cards, shows in residual income only from fiscal 2017.
- **Gross margin is the achievement, as it was for Apple.** From 51% in
  fiscal 2012 to 75% in 2025, on chips TSMC makes for NVIDIA as it does for
  its rivals. The difference is what the customer can't get elsewhere: the
  software (CUDA and its libraries) and the systems around the chip
  (Mellanox's networking, from 2020). As with Apple, the asset that earns it
  was expensed and never reached book value, which is why ROE ran past 100%.
- **The anomaly of section 8 in its sharpest form.** Persistence of 1.75 is
  residual income nearly doubling a year, sustained for 14. The price
  implied about 1.07. Like Apple's, the gap paid, and as with Apple the
  example is chosen because it won.

## The whole price history

From the IPO on January 22, 1999, adjusted closes against SPY:

```sh
cargo run --release -p load --example eras -- NVDA SPY 1999-01-22="IPO, GeForce and the Xbox" \
    2002-01-03="the bust" 2002-10-09="the recovery, to CUDA" 2006-11-08="CUDA (G80), to the 2007 high" \
    2007-10-17="the crash" 2008-11-20="from the low to AlexNet" 2012-09-30="deep learning, gaming, crypto" \
    2022-11-30="ChatGPT: the AI build-out"
```

| From | To | Era | Multiple | A year | Worst drawdown | SPY a year |
|---|---|---|---|---|---|---|
| 1999-01-22 | 2002-01-03 | IPO, GeForce and the Xbox | 14.6× | +148% | −68% | 0% |
| 2002-01-03 | 2002-10-09 | the bust: restatement, the Xbox pricing dispute | 0.1× | −95% | −90% | −40% |
| 2002-10-09 | 2006-11-08 | the recovery, to CUDA | 9.4× | +73% | −65% | +17% |
| 2006-11-08 | 2007-10-17 | CUDA (G80), to the 2007 high | 1.7× | +78% | −27% | +14% |
| 2007-10-17 | 2008-11-20 | the crash | 0.1× | −82% | −85% | −47% |
| 2008-11-20 | 2012-09-28 | from the low to AlexNet | 2.3× | +24% | −54% | +21% |
| 2012-10-01 | 2022-11-30 | deep learning, gaming, crypto | 56× | +49% | −66% | +13% |
| 2022-11-30 | 2026-11-20 | ChatGPT: the AI build-out | 7.4× | +66% | −48% | +16% |
| 1999-01-22 | 2026-11-20 | **the whole history** | **3,345×** | **+34%** | −90% | +8% |

- **Twice it lost nine tenths of its value**: in 2002, when the
  restatement, the SEC's inquiry and the dispute with Microsoft over the
  Xbox chip's price came at once, and in 2008, when the recession met a
  charge for laptop chips that failed in the field. An investor from the
  IPO needed to hold through both to earn the 3,345×.
- **The six years after CUDA earned nothing**: from November 2006 to
  September 2012 the stock fell, about 9% a year, while the market rose.
  The innovation that made the last decade was priced at nothing for six
  years, the same thing residual income shows.
- **The last decade is most of the history**: 56× from AlexNet to
  ChatGPT, 7.4× since.

## Caveats, seen here

- **Hindsight**, as with Apple: NVIDIA is the example because it won. 3dfx,
  S3, Matrox and ATI (bought by AMD in 2006) are the graphics companies whose
  advantages didn't last.
- **Buybacks**: ROE above 100% is NVIDIA's (like Apple's) small book
  against its earnings, partly from buybacks, partly from the expensed
  intangibles. Operating income over assets (80–124% in fiscal 2024–2026)
  says the same with no buyback in it.
- **One company's ω**: ±0.20 on 14 years, dominated by the last three.

## In code

`mod.rs` is NVIDIA's statements as it presents them (`equities::nvda`):
a classified balance sheet and a multi-step income statement, with the
totals computed from their parts, tested against the fiscal 2026 Q3 10-Q,
and `BEFORE_XBRL`, the table above's first twelve rows.

The statement structs (`BalanceSheet`, `IncomeStatement`,
`CashFlowStatement`, and its notes' `AccruedAndOtherCurrentLiabilities`,
`OtherLongTermLiabilities`, `OtherIncome`) are generated from their specs
into `filed.rs` since 2026-12-26, their doc comments in the specs; the
hand-written originals are at tag `archive/handwritten-statements`.
