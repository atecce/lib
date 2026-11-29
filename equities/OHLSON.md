# Ohlson's model, measured

Notes on how well Ohlson's residual income model, as this project
estimates it (`VALUATION.md` section 2, `equities::valuation`), describes
market prices, across companies: the foundation, perhaps, of evaluating
valuation models independently of any one of them. For one company at a
time, its page in the app shows the model's market value beside the
market's (`model_market_cap`, the API's Dashboard).

The test of whether the model's errors predict returns is `VALUATION.md`'s
("The test: the premium predicts nothing beyond the factors"). This is the
plainer one before it.

## Does it predict the price at all? (2026-11-29)

Before asking whether the model's errors predict returns, the plainer
question: how close does its value come to the market's? The API's
Valuation call gives every listing's predicted price-to-book beside the
market's; each prediction's error is measured against naive ones. The latest day, 347 listings with a
model value and an industry of five or more:

| Prediction | Typical error (median factor off) | Within 25% | R² of log price-to-book |
|---|---|---|---|
| **Ohlson's model, as estimated** | ×2.62 | 11% | **−1.01** |
| Book value (price-to-book 1) | ×3.29 | 8% | −2.27 |
| Every company at the market's median | ×1.79 | 17% | −0.05 |
| **Each company at its industry's median** (SIC two digits) | **×1.46** | **32%** | **0.31** |

At every December since 2014 the same order holds: the model's typical
error is ×2.0–2.7, the industry median's ×1.3–1.6.

- **The model barely departs from book value.** Its predictions bunch at a
  price-to-book near 1 while the market's spread from 1 to 40: with ω
  estimated from a few noisy years, and the premium on ROE above r
  discounted at R − ω, almost every company is valued as if its excess
  return were fading fast.
- **It is biased, not just noisy.** The market is above the model for
  nearly every company (the median by a factor of 2.6), which no
  reasonable cost of equity removes.
- **R² below zero**: as a description of prices it is worse than saying
  every company is average, and worse than the market's median. The one
  prediction here with any skill is the crudest comparison, peers'
  price-to-book.

So as a model of valuation, Ohlson's as estimated here fails the first
test, before the question of returns arises. What would be worth trying
next is a model fitted to prices rather than one whose parameters are
estimated apart from them: each month, log price-to-book across companies
on ROE, its persistence, growth, R&D intensity and industry, measured the
same way against these baselines.

