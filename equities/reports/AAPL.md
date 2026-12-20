# Apple, paid out and priced up

2026-12-07

Apple sells iPhones, Macs, iPads and wearables, and the services on them: the App Store, iCloud, Apple Music and its payments. It is the largest company in the world by market value. Its history since the 1980s, residual income and what the price implied, is in `src/companies/aapl/README.md`, including why the market never priced its advantage as fading. This report is the present.

## The numbers

Fiscal years end in late September. In $ billions, from the store:

| Fiscal year | Revenue | Gross margin | Net income | Cash from operations | R&D | Buybacks | Dividends | Inventories |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2022 | 394.3 | 43% | 99.8 | 122.2 | 26.3 | 89.4 | 14.8 | 6.8 |
| 2023 | 383.3 | 44% | 97.0 | 110.5 | 29.9 | 77.6 | 15.0 | 6.5 |
| 2024 | 391.0 | 46% | 93.7 | 118.3 | 31.4 | 94.9 | 15.2 | 7.3 |
| 2025 | 416.2 | 47% | 112.0 | 111.5 | 34.6 | 90.7 | 15.4 | 5.9 |
| 2026 | 478.8 | 49% | 132.2 | 145.1 | 45.8 | 86.4 | 15.7 | 14.5 |

On December 4, 2026 the market valued it at $5,026bn: 44.8 times book value, about 38 times trailing earnings (an earnings yield of 2.6%), on a return on equity of 142%.

## What stands out

- **Growth came back.** Revenue rose 15% in fiscal 2026 after three flat years, and gross margin reached 49%, its highest. Services carry the margin, and their share keeps rising.
- **A balance sheet emptied on purpose.** From 2016 to 2026 Apple paid out more than it earned, in buybacks and dividends. Its book value is $112bn on $5tn of market value, so a return on equity of 142% is mostly the denominator. The README's comparison with Berkshire is the opposite case: a company that retained everything.
- **R&D up a third in a year,** to $46bn, faster than revenue.
- **Inventories more than doubled,** to $14.5bn. That is the largest jump in the table, and it is worth knowing why.

## Which models fit

Scored on its own 186 month-ends:

| Model | Typical error | Model over market, all months | Over the last year |
| --- | --- | --- | --- |
| Industry P/E | ×1.22 | 1.07 | 0.81 |
| Industry P/B | ×2.01 | 0.34 | 0.15 |
| Fitted, earnings and cash flow | ×2.17 | 0.47 | 0.42 |
| Fitted, with R&D | ×2.32 | 0.41 | 0.42 |
| Ohlson | ×2.61 | 0.39 | 0.35 |
| Book value | ×8.89 | 0.08 | 0.02 |

**The market prices Apple on its earnings, like its industry's.** Industry P/E fits it within a fifth. Over the last year, though, Apple traded a quarter above its industry's multiple, where over its history it averaged slightly below. Every model built on book is useless here, because the buybacks took the book away.

## What would show which

- [ ] **Margin:** gross margin holds near 49% as services grow
- [ ] **The new growth:** fiscal 2027's revenue grows at least half as fast as 2026's
- [ ] **The R&D:** spending at a third more a year shows up as products, or as margin
- [ ] **Inventory:** it falls back toward $6–7bn, or it is the start of a new product line

As with every report here: this was written by Claude, and it recommends no position.

## Sources

- Statements and market values: this repository's store, to 2026-12-04
- `src/companies/aapl/README.md`: residual income and what the price implied; payouts against Berkshire's
