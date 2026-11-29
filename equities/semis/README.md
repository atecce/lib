# Semiconductors

Notes from 2026-11-29: the chip industry by business model, as
`auto/FINANCE.md` took the car makers apart by their lenders. For chips
the question is the factory: who owns one, and what it costs them.

```sh
store-equities ASML ARM GFS        # added for this; the rest were in the S&P 500 run
```

## How the industry divides

Making a chip takes design tools, a design (often built on licensed
pieces), the machines that make it, the factory that runs them, and
packaging. Since the 1980s the steps have come apart into separate
businesses:

| Business model | What it does | In the store |
|---|---|---|
| **Design software** (EDA) | the tools every chip is designed with; a duopoly | Synopsys (SNPS), Cadence (CDNS) |
| **Intellectual property** | licenses designs (instruction sets, cores) and takes royalties | Arm (ARM) |
| **Fabless** | designs chips, has others make them | NVIDIA, AMD, Qualcomm, Broadcom, Marvell, Monolithic Power |
| **Foundry** | makes others' designs; TSMC (founded 1987 by Morris Chang) made it a business of its own | TSMC (TSM, 2330.TW), GlobalFoundries (GFS) |
| **Integrated** (IDM) | designs and makes its own | Intel, Texas Instruments, Analog Devices, Microchip, NXP, onsemi, Skyworks |
| **Memory** | makes DRAM and flash, commodities with a deep cycle | Micron (MU) |
| **Equipment** | sells the factories their machines; ASML alone makes EUV lithography | ASML, Applied Materials, Lam Research, KLA, Teradyne |

Samsung (memory, foundry and design at once) and SK hynix don't file with
the SEC and aren't here.

## The latest fiscal year

From each company's statements, first reported, in its own currency (so
ratios only): gross and operating margin, R&D and capital spending over
revenue, revenue over total assets (asset turnover), net income over
equity (ROE).

| Model | Company | Year end | Gross margin | Operating margin | R&D | Capital spending | Asset turnover | ROE |
|---|---|---|---|---|---|---|---|---|
| IP | Arm | Mar 2026 | 98% | 18% | 56% | 11% | 0.46 | 11% |
| Design software | Synopsys | Oct 2025 | 77% | 13% | 35% | 2% | 0.15 | 5% |
| Design software | Cadence | Dec 2025 | | 28% | | 3% | 0.52 | 20% |
| Fabless | NVIDIA | Jan 2026 | 71% | 60% | 9% | 3% | 1.04 | 76% |
| Fabless | Broadcom | Nov 2025 | 68% | 40% | 17% | 1% | 0.37 | 28% |
| Fabless | Qualcomm | Sep 2026 | | 20% | 24% | 6% | 0.71 | 45% |
| Fabless | AMD | Dec 2025 | 50% | 11% | 23% | 3% | 0.45 | 7% |
| Fabless | Marvell | Jan 2026 | 51% | 16% | 25% | 4% | 0.37 | 19% |
| Fabless | Monolithic Power | Dec 2025 | 55% | 26% | | 6% | 0.67 | 18% |
| Foundry | TSMC | Dec 2025 | 60% | 51% | 6% | 33% | 0.48 | 32% |
| Foundry | GlobalFoundries | Dec 2025 | 25% | 12% | 8% | 11% | 0.40 | 7% |
| Integrated | Intel | Dec 2025 | 35% | −4% | 26% | 28% | 0.25 | 0% |
| Integrated | Texas Instruments | Dec 2025 | 57% | 34% | 12% | 26% | 0.51 | 31% |
| Integrated | Analog Devices | Oct 2026 | 67% | 39% | 14% | 5% | 0.29 | 15% |
| Integrated | NXP | Dec 2025 | 55% | 25% | 19% | 3% | 0.46 | 20% |
| Integrated | Microchip | Mar 2026 | 58% | 10% | 23% | 2% | 0.33 | 4% |
| Integrated | Skyworks | Oct 2026 | 41% | 5% | 21% | 8% | 0.42 | 3% |
| Integrated | onsemi | Dec 2025 | 33% | 1% | | 6% | 0.48 | 2% |
| Memory | Micron | Sep 2026 | 81% | 75% | 4% | 23% | 0.68 | 61% |
| Equipment | ASML | Dec 2025 | 53% | 35% | 14% | 5% | 0.65 | 49% |
| Equipment | Applied Materials | Oct 2025 | 49% | 29% | 13% | 8% | 0.78 | 34% |
| Equipment | Lam Research | Jun 2026 | 50% | 35% | 10% | 4% | 0.99 | 58% |
| Equipment | KLA | Jun 2026 | | | 11% | 3% | 0.76 | 76% |
| Equipment | Teradyne | Dec 2025 | 58% | 20% | | 7% | 0.76 | 20% |

Blank cells are lines the reader doesn't find yet in that company's
statements (Cadence's, KLA's and Qualcomm's gross profit; some R&D).

## Over the years

The median company of each model, each fiscal year: operating margin /
capital spending, both over revenue.

| | 2012 | 2014 | 2016 | 2018 | 2020 | 2021 | 2022 | 2023 | 2024 | 2025 |
|---|---|---|---|---|---|---|---|---|---|---|
| **Fabless** | 12% / 5% | 12% / 4% | 14% / 2% | 19% / 3% | 18% / 4% | 25% / 5% | 33% / 3% | 19% / 3% | 25% / 3% | 27% / 3% |
| **Equipment** | 17% / 4% | 17% / 3% | 19% / 3% | 27% / 4% | 28% / 3% | 32% / 3% | 30% / 3% | 29% / 4% | 29% / 4% | 31% / 5% |
| **Integrated** | 22% / 5% | 25% / 6% | 22% / 4% | 30% / 7% | 27% / 5% | 23% / 7% | 28% / 9% | 31% / 10% | 25% / 8% | 12% / 5% |
| **Foundry** | 36% / 49% | 39% / 38% | 40% / 35% | 37% / 31% | 4% / 24% | 20% / 39% | 32% / 43% | 29% / 34% | 21% / 21% | 31% / 22% |
| **Memory** (Micron) | −8% / 21% | 19% / 16% | 1% / 47% | 49% / 29% | 14% / 38% | 23% / 36% | 32% / 39% | −37% / 49% | 5% / 33% | 26% / 42% |

The foundry median is TSMC's until 2019, then TSMC's and GlobalFoundries'
(whose losses pull 2019–2020 down).

## What it says

- **The factory is the dividing line.** Designers spend 1–6% of revenue
  on capital, owners of leading-edge factories a fifth to a half: TSMC a
  third, Intel 28%, Texas Instruments 26%, Micron 23%. Integrated companies
  making older, analog chips (Analog Devices, NXP, Microchip) buy capacity
  from foundries too and spend like designers.
- **The designers' margins have risen while the factory's cost stayed
  with the foundries.** The median fabless company's operating margin went
  from 12% (2012) to 27% (2025); NVIDIA's is 60% on 3% capital spending.
  The equipment makers rose alongside (13% to 31%): every new generation of
  factory buys their machines, ASML's alone for the smallest features.
- **TSMC is the foundry business.** It earns half its revenue as operating
  profit while spending a third of it on factories; GlobalFoundries, on the
  same model a few generations behind the leading edge, earns 12%.
- **Intel is the case of the integrated model under strain**: TSMC's
  spending (28% of revenue) without TSMC's return (an operating loss, ROE
  0), its factories serving one customer, itself. Since 2024 it reports
  them as a segment of their own, Intel Foundry, a split this file doesn't
  have yet (as Ford's lender was split out of Ford: next below).
- **Memory is a commodity cycle**: Micron's operating margin from −37%
  (2023) to 75% (fiscal 2026, as AI's high-bandwidth memory took the
  supply), with capital spending a fifth to a half of revenue throughout.

**Persistence** of residual income (`VALUATION.md` section 8; from
`backtest`'s `persistence`, r = 9%), where the store has the years:
NVIDIA 1.75 ± 0.20, TSMC 1.20 ± 0.12, Texas Instruments 1.05 ± 0.08,
Skyworks 1.04 ± 0.14, Applied Materials 1.02 ± 0.13 above 1; Intel
0.80 ± 0.17, onsemi 0.80, Micron 0.73 ± 0.69 (the cycle), Analog Devices
0.68, AMD 0.62 ± 0.39, Microchip 0.47, Broadcom 0.44, NXP 0.19 below.
The industry pools at 1.16 ± 0.07, above the market's 0.88: its leaders'
advantages have lasted.

## To do

- **Intel's split**: Intel Products and Intel Foundry from its segment
  note, composed as the car makers' lenders are (`equities::captive`).
- **The cycle**: inventories and book-to-bill, against the production and
  capacity use FRED gives (the app's Semiconductors screen).
- **The missing lines**: Cadence's, KLA's and Qualcomm's gross profit,
  some R&D, in their filings' own elements.
- **Prices** for ASML, Arm and GlobalFoundries (outside the 502 Tiingo
  tickers), with the rest of the price data.
