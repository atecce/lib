# Berkshire after Buffett, priced on its books

2026-12-07

Companies: BRK-B

Berkshire Hathaway is an insurer, GEICO and the reinsurers, whose float, its customers' premiums held until claims are paid, funds a conglomerate: BNSF's railroad, Berkshire Hathaway Energy's utilities, manufacturers and retailers, and a portfolio of public stocks led by Apple. Warren Buffett ran it from 1965. Greg Abel succeeded him as chief executive at the start of 2026, with Buffett staying on as chairman. The sixty-year history is in `src/companies/brk/README.md`: book value per share against the S&P 500, retained earnings worth a trillion having paid one dividend, and the Apple stake quarter by quarter.

## The numbers

In $ billions, from the store, by calendar year:

| Year | Revenue | Net income | Cash from operations | Buybacks | Capital spending | Book value (year end) |
| --- | --- | --- | --- | --- | --- | --- |
| 2021 | 276.2 | 89.9 | 39.4 | 27.1 | 13.3 | 506.2 |
| 2022 | 302.1 | −22.8 | 37.4 | 7.9 | 15.5 | 473.4 |
| 2023 | 364.5 | 96.2 | 49.2 | 9.2 | 19.4 | 561.3 |
| 2024 | 371.4 | 89.0 | 30.6 | 2.9 | 19.0 | 649.4 |
| 2025 | 371.4 | 67.0 | 46.0 | 0.0 | 20.9 | 717.4 |

At the end of September 2026, its book value was $761bn. On December 4 the market valued it at $1,236bn: 1.6 times book, on a return on equity of 10.6%.

## What stands out

- **Net income is not earnings.** Since 2018, unrealized gains and losses on the stock portfolio run through net income. So 2022's loss is the market's fall, not the businesses'. Buffett told shareholders to watch operating earnings instead, and the swings in the table are the portfolio.
- **No buybacks since 2024.** Berkshire buys back stock only below what its chairman judges it to be worth, and it bought none in 2025. Its cash went into Treasury bills, in record amounts.
- **It barely grows, by design.** Revenue was flat in 2025. A company this size compounds by retaining earnings at about its cost of capital. The README's test of a retained dollar, by era, shows the margin shrinking as it grew.

## Which models fit

Scored on its own 143 month-ends:

| Model | Typical error | Model over market, all months | Over the last year |
| --- | --- | --- | --- |
| Industry P/B (insurers) | ×1.10 | 1.05 | 1.22 |
| Industry P/E | ×1.25 | 0.87 | 0.81 |
| Ohlson | ×1.38 | 0.80 | 0.66 |
| Book value | ×1.43 | 0.70 | 0.66 |
| Fitted, with R&D | ×1.61 | 0.55 | 0.62 |
| Market P/B | ×2.64 | 2.68 | 2.58 |

**The market prices Berkshire as an insurer, on its book.** The insurers' median price-to-book fits it within a tenth, the best fit of any company in these reports. Over the last year it traded a fifth below its peers' multiple. That could be a discount for the succession, or for a conglomerate whose cash earns T-bill rates, or the start of the "Buffett premium" leaving.

## What would show which

- [ ] **Buybacks:** Abel buys back stock at about today's 1.6 times book, which would say management thinks the discount is too wide
- [ ] **The cash:** the T-bills go into an acquisition, or into dividends, a first since 1967
- [ ] **Operating earnings:** insurance underwriting and BNSF grow through 2027, rather than the portfolio carrying the year
- [ ] **The discount:** its price-to-book stays a fifth below insurers' for another year, or closes

As with every report here: this was written by Claude, and it recommends no position.

## Sources

- Statements and market values: this repository's store (BRK-B), to 2026-12-04
- `src/companies/brk/README.md`: the scorecard since 1965, retained earnings, the Apple stake, which model values it
