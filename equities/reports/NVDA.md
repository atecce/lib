# NVIDIA at the top of the cycle, or of a plateau

2026-12-07

NVIDIA designs the chips that train and run nearly every large AI model, and Taiwan Semiconductor makes them. In four fiscal years its revenue went up eightfold and its net income 27-fold. Since September 2026 its market value has fallen by two fifths. Its history since 1999, residual income and what the price implied, is in `src/companies/nvda/README.md`. This report is the present.

## The numbers

Fiscal years end in late January; "2026" is the year to January 2026. In $ billions, from the store:

| Fiscal year | Revenue | Gross margin | Operating income | Net income | R&D | Buybacks | Inventories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2023 | 27.0 | 57% | 4.2 | 4.4 | 7.3 | 10.0 | 5.2 |
| 2024 | 60.9 | 73% | 33.0 | 29.8 | 8.7 | 9.5 | 5.3 |
| 2025 | 130.5 | 75% | 81.5 | 72.9 | 12.9 | 33.7 | 10.1 |
| 2026 | 215.9 | 71% | 130.4 | 120.1 | 18.5 | 40.1 | 21.4 |

On December 4, 2026 the market valued it at $3,345bn:
- **14.6 times book value** ($229bn at October).
- **About 17 times trailing earnings.** The earnings yield is 5.8%, which is about $194bn over the last four quarters.
- **Return on equity of 117%.**
- **Less than three months earlier,** on September 30, it was worth $5,504bn.

## What stands out

- **Profitability beyond any comparison.** A return on equity above 100% means the asset that earns it isn't on the books. It was expensed as research, and it is CUDA and the software and systems around the chip, from Mellanox's networking to the racks. Gross margin is where it shows: 71–75% on chips made by a foundry that makes chips for NVIDIA's rivals too.
- **Book value that compounds itself.** Retained earnings doubled book in a year, so price-to-book fell from 50 to 15 while the market value ended about where it was two years earlier. The low multiple is mostly the business growing.
- **Inventory doubled again**, to $21bn. In a boom, inventory is chips on the way to customers. At a turn, it is the first sign.

## Which models fit

Scored on its own 187 month-ends:

| Model | Typical error | Model over market, all months | Over the last year |
| --- | --- | --- | --- |
| Industry P/E | ×1.61 | 0.65 | 1.25 |
| Fitted, earnings and cash flow | ×2.77 | 0.52 | 0.64 |
| Industry P/B | ×2.95 | 0.40 | 0.35 |
| Fitted, with R&D | ×2.97 | 0.53 | 0.54 |
| Ohlson | ×3.67 | 0.22 | 0.43 |
| Book value | ×14.49 | 0.09 | 0.04 |

Only the industry's price-to-earnings comes close, and over the last year it valued NVIDIA a quarter **above** its market. For the first time in its history, the market prices NVIDIA's earnings below what semiconductor makers' earnings fetch. Every model built on book value still sits at or below half its market value. The book understates what NVIDIA owns, so they always will.

## The question

A low multiple on peak earnings is the classic cyclical trap. A return on equity above 100% invites competition: AMD, the cloud companies' own chips (Google's TPU, Amazon's Trainium, Microsoft's Maia), and the labs' custom silicon. NVIDIA's revenue is the capital spending of a few customers, which can turn together. Against that, the trap has caught bears too: the persistence of NVIDIA's residual income, measured since 2012, has run far above what its prices implied (the README's anomaly, "in its sharpest form").

- [ ] **Gross margin:** it holds above 70% through 2027 as new competitors ship
- [ ] **Inventory:** its growth stays at or below revenue's
- [ ] **The customers:** the large cloud companies' capital spending guidance for 2027 holds or rises
- [ ] **Earnings:** trailing earnings keep rising through the next two quarters, or the 17 times was the market seeing the turn first

As in the other reports here: this was written by Claude, Anthropic's model. Anthropic buys compute that runs on NVIDIA's chips, and the report recommends no position.

## Sources

- Statements and market values: this repository's store, to 2026-12-04
- `src/companies/nvda/README.md`: residual income since the IPO, and what the price implied
