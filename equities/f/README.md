# Ford (F)

Notes from 2026-11-29: Ford with Ford Credit taken out (`equities::captive`;
the industry comparison is in `auto/FINANCE.md`). Reproduce with

```sh
store-equities F CIK38009                                # Ford, and Ford Motor Credit (no listing)
cargo run --release -p backtest --example captives
```

Ford Motor Credit Company LLC (CIK 38009) files its own 10-K. Ford's
balance sheet splits only Ford Credit's receivables and debt out of the
consolidated lines, and its segment note gives Ford Credit's assets and
pre-tax earnings. So Ford Credit comes from its own statements and the
rest, "Company excluding Ford Credit", is the consolidated totals less it.

## By year

Year ends as first reported. ROE is on equity at the year's start, A/E is
assets per dollar of equity, D/E is debt per dollar of equity.

| Year | Consolidated ROE | A/E | Automotive ROE | A/E | D/E | Assets | Ford Credit ROE | A/E | D/E | Ford Credit's share of assets |
|---|---|---|---|---|---|---|---|---|---|---|
| 2011 | | 11.9 | | 12.7 | 2.4 | $78bn | 17% | 11.3 | 9.5 | 56% |
| 2012 | 38% | 11.9 | 73% | 13.5 | 2.5 | $85bn | 14% | 11.0 | 9.2 | 55% |
| 2013 | 45% | 7.7 | 90% | 5.5 | 1.0 | $86bn | 15% | 10.9 | 9.3 | 57% |
| 2014 | 12% | 8.4 | 9% | 6.4 | 1.1 | $86bn | 16% | 10.7 | 9.2 | 59% |
| 2015 | 30% | 7.9 | 45% | 5.2 | (4.1) | $87bn | 12% | 11.7 | 10.2 | 61% |
| 2016 | 16% | 8.2 | 19% | 5.6 | 1.0 | $92bn | 12% | 11.4 | 9.9 | 61% |
| 2017 | 26% | 7.4 | 28% | 5.1 | 0.9 | $97bn | 23% | 10.1 | 8.7 | 62% |
| 2018 | 11% | 7.1 | 8% | 4.5 | | $94bn | 14% | 10.8 | 9.4 | 63% |
| 2019 | 0% | 7.8 | −10% | 5.2 | | $97bn | 15% | 11.3 | 9.8 | 62% |
| 2020 | −4% | 8.7 | −17% | 6.5 | | $108bn | 13% | 11.3 | 9.8 | 59% |
| 2021 | 58% | 5.3 | 81% | 3.4 | 0.6 | $122bn | 32% | 10.9 | 9.5 | 53% |
| 2022 | −4% | 5.9 | −11% | 3.7 | 0.6 | $117bn | 16% | 11.7 | 10.0 | 54% |
| 2023 | 10% | 6.4 | 10% | 4.2 | 0.7 | $124bn | 11% | 11.1 | 9.7 | 55% |
| 2024 | 14% | 6.4 | 16% | 4.1 | 0.7 | $127bn | 9% | 11.5 | 10.0 | 56% |
| 2025 | −18% | 8.0 | −33% | 6.0 | 1.0 | $127bn | 16% | 11.0 | 9.6 | 56% |

Residual income's persistence ($`r = 9\%`$): consolidated −0.18 ± 0.31,
automotive −0.21 ± 0.34 (13 years), Ford Credit 0.50 ± 0.21 (14 years).

**What it says:**

- **Ford is two companies of about the same size**: the car business, and
  a lender holding 53–63% of the assets.
- **Ford Credit is the bank**: 9 to 10 dollars of debt to each of equity,
  ROE of 9–17% most years, 32% in 2021 when used-car prices lifted lease
  returns. It is the steady half, and the half whose residual income
  persists.
- **The car business is the volatile half.** Its ROE runs from −33% to
  +90% on a thin and swinging equity base: 2010 ended with Ford's equity
  negative, and the 2011 release of its deferred tax valuation allowance
  ($11.5bn) made 2012–2013's base small. Its residual income has no
  persistence at all.
- **The leverage that makes Ford look fragile is mostly Ford Credit's.**
  Without it the car business carries about a dollar of debt or less to
  each of equity. Its A/E stays high (3.4–13.5) for other reasons:
  pensions, warranties and payables.
- **2025**: a $8.2bn loss, mostly from impairments on Ford Model e (its
  electric vehicles) and BlueOval SK (its battery venture), cut the car
  business's equity by a third while Ford Credit earned 16%.

## Caveats

- **Ford's consolidated debt is misread in some years**: 2014, 2015 and
  2017–2019 in the latest values; 2015 first reported as $188.8bn. Where
  the total falls below Ford Credit's alone the automotive debt is left
  out, but 2015's 4.1 is wrong. The fix is to sum the balance sheet's
  "Company excluding Ford Credit" debt lines.
- **Eliminations** sit in the automotive residual. They are small for Ford:
  its segment note puts Ford Credit's assets at $161.9bn (2025), against
  $162.5bn in Ford Credit's own 10-K.
- **Restatements**: the 2016 10-K recast 2013–2015 for mark-to-market
  pension accounting (2013 net income from $7.2bn to $12.0bn). Each year
  here is as first reported.
