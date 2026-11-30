# Valuation models: a review, for explaining market value

Notes from 2026-11-29, starting again from first principles: what a
valuation model is for, which ones the literature has tested and how, and
which suit this project's first task. `VALUATION.md` is the longer history
of the ideas; `OHLSON.md` measures the one model built so far.

## The task, and why it's this one

**A valuation model should explain the market value of a company at a
date from what is known at that date.** In a reasonably efficient market
the price is the best available estimate of value, so a model whose values
sit far from prices is missing what the market knows or assuming something
false. The accounting literature tests models exactly so, as "value
relevance": how much of the cross-section of prices its inputs explain
(Barth, Beaver and Landsman, 2001, review it).

Two tasks look alike and aren't:

1. **The level**: the market value at *t* from fundamentals at *t*.
   Measured by how far the model's values fall from prices, out of sample.
   This file is about this task.
2. **The return**: whether the gap between price and the model's value at
   *t* predicts the return from *t* to *t + 1*: whether the model has found
   mispricing. The last section below takes it up, and with it why a good
   answer to the first task is no answer to the second (in brief: the best
   forecast of tomorrow's market value is today's, so forecasting it is
   forecasting returns, and the level a model explains is already in the
   price).

## The models

### Present value: the value is the payoffs, discounted

Every model in this family is the same identity, rearranged: the value of
equity is its expected payoffs to shareholders, discounted at the cost of
equity. They differ in which payoffs they forecast.

- **The dividend discount model** (Williams, 1938; Gordon, 1962, with
  constant growth: *V = D / (r − g)*). Correct in principle, hard in
  practice: dividends are a payout choice, and many companies pay none.
  Berkshire, one dividend in sixty years and worth a trillion dollars, is
  the case in point, against Apple, which pays out more than it earns
  (`src/companies/brk/README.md`, "Retained earnings").
- **Discounted cash flow**: free cash flow to the firm, discounted at the
  cost of capital, less debt. The practitioner's model. Free cash flow is
  negative for a growing company that invests, so most of the value sits
  in a terminal value far in the future, and the answer turns on its
  assumptions. Kaplan and Ruback (1995) found DCF valuations close to the
  prices paid in highly leveraged transactions, with the cash flow forecasts
  the deals themselves supplied.
- **Residual income** (Preinreich, 1938; Edwards and Bell, 1961; Ohlson,
  1995; Feltham and Ohlson, 1995): book value plus the discounted earnings
  above a charge for the equity used. With clean surplus accounting it
  equals the dividend discount model, but more of the value is in the
  present (book value) and less in the terminal value.
  - **Ohlson's linear information model** adds a description of how
    residual income evolves: it decays at a rate ω, plus "other
    information" ν. That gives a closed form, this project's model.
    **Dechow, Hutton and Sloan (1999)** tested it: residual income does
    decay (ω below 1), but valuations using the estimated ω and no other
    information explain prices less well than capitalizing analysts'
    forecasts of next year's earnings. The forecasts carry the other
    information ν the model leaves out. This project's model has no
    forecasts and sets ν to zero, which is the version that did worst.
  - **Head to head**, with analysts' forecasts as the payoffs over a few
    years: **Penman and Sougiannis (1998)** and **Francis, Olsson and
    Oswald (2000)** found residual income valuations closer to prices than
    dividend or cash flow ones, because less of the value rests on the
    terminal value. **Frankel and Lee (1998)** built residual income values
    from analysts' forecasts and found they explain most of the
    cross-section of prices.

**What the family needs**: forecasts of payoffs, a cost of equity, and a
terminal growth rate. The forecasts are what makes it work in these
studies, and this project has none (analysts' forecasts, I/B/E/S, aren't
free). Without them a present value model is fitting history and assuming
it continues.

### Multiples: value like the peers

A company is worth its own earnings, book value or sales times what the
market pays for its peers' (the "comparables").

- **Alford (1992)**: price-to-earnings with peers from the same industry
  (three-digit SIC) value companies about as well as peers matched on risk
  and growth, and better than the whole market's multiple.
- **Liu, Nissim and Thomas (2002)**: of the multiples, those on *forecast*
  earnings come closest to prices, then historical earnings, then cash
  flow and book value, with sales the worst. The forecast again carries
  the information.
- **Bhojraj and Lee (2002)**: rather than the industry's median, a
  "warranted" multiple for each company from a regression across companies
  of the multiple on what should drive it (profitability, growth, risk),
  and peers chosen by it, come closer still.

Multiples are present value with the forecasting done by the market: a
peer's multiple prices its expected growth and risk, assumed the same for
the company. They are the practitioner's other model, and in this project
the industry's median price-to-book already explains prices far better than
Ohlson's model as estimated (`OHLSON.md`).

### Fitted to prices: the market's own valuation function

Rather than assume a formula, fit one: regress the market value across
companies, each period, on its fundamentals, and value each company by the
fitted equation.

- **Value relevance** (Collins, Maydew and Weiss, 1997, and many since):
  regressions of price on book value and earnings, which together explain
  much of the cross-section, with the weight shifting from earnings to book
  value over the decades and when earnings are negative.
- **Rhodes-Kropf, Robinson and Viswanathan (2005)**: log market value on
  log book value, log net income (with a term for losses) and leverage,
  fitted by industry and year. The fitted value is what the market pays for
  such fundamentals that year; the gap between the company and its industry
  is "misvaluation" in their decomposition. This is the most direct answer
  to "predict the market value from fundamentals at *t*".
- **Intangibles**: research and development, advertising and organization
  build assets accounting expenses, so book value understates them and
  more for some industries (Lev and Gu, 2016; Peters and Taylor, 2017,
  capitalize them). Adding capitalized R&D to book value is a cheap test.

## How to judge them

- **On logs, or on ratios to a scale.** A regression of market values in
  dollars is dominated by the largest companies, and its R² mostly measures
  size (Easton and Sommers, 2003). Errors as log(market / model), or on
  price-to-book, treat a company of $1bn and one of $1tn alike.
- **Out of sample.** A model fitted on the same companies and dates it is
  scored on flatters itself. Fit at *t* on one set, score on another (or
  at *t + 1*); never let the score's data into the fit.
- **Against baselines that cost nothing**: book value, the market's median
  multiple, the industry's median multiple. A model earns its complexity
  only by beating them (`OHLSON.md` already has these for Ohlson's).
- **The measures**: the typical error (median absolute log error, as a
  factor), the share of companies within 15% or 25%, and the R² of log
  market value or of log price-to-book. Comparing two models on the same
  companies, the difference in their errors and its standard error (in
  the spirit of Diebold and Mariano, 1995).

## For this project

What the data allows (no analysts' forecasts, so no forecast-based model):

| Model | Inputs | Kind |
|---|---|---|
| Book value | book | baseline |
| The market's median price-to-book, price-to-earnings | book, earnings | baseline |
| The industry's median price-to-book, price-to-earnings | book, earnings, industry | multiple |
| Ohlson's, as estimated now | book, ROE, ω from history, r | present value |
| Rhodes-Kropf–Robinson–Viswanathan: log market value on log book, log earnings (and losses), leverage, by industry, refitted each period | book, earnings, debt, industry | fitted |
| The same with capitalized R&D | and R&D | fitted |
| Warranted price-to-book: regressed on ROE, growth and R&D intensity | book, earnings, R&D, growth | fitted multiple |

## Measured (2026-11-29)

The `valuation` crate holds these models and the evaluation, pure; the
`store-valuation` job runs them at every month-end since May 2011 (187
month-ends, 75,897 company-months), each company valued out of sample by
models fitted on the other four fifths of that month's companies, and
writes the values (`model_value`, served to each company's page in the
app, whose menu lists the models) and the scores (`model_score`).

| Model | Values | Typical error | Bias | Within 25% | R² (log P/B) |
|---|---|---|---|---|---|
| **Fitted to prices** (Rhodes-Kropf, Robinson, Viswanathan) | 75,456 | **×1.41** | −0.04 | 34% | **0.56** |
| Fitted, with R&D | 75,456 | ×1.41 | −0.03 | 35% | 0.56 |
| **Fitted, earnings and operating cash flow** | 75,461 | **×1.38** | −0.03 | **37%** | **0.58** |
| Fitted, three years' earnings | 71,218 | ×1.42 | −0.04 | 34% | 0.55 |
| Fitted, operating cash flow in place of earnings | 73,138 | ×1.43 | −0.03 | 33% | 0.53 |
| Industry median price-to-earnings | 56,595 | ×1.37 | 0.00 | 38% | 0.38 |
| Industry median price-to-book | 62,935 | ×1.54 | 0.00 | 29% | 0.24 |
| Market median price-to-book | 75,897 | ×1.82 | 0.00 | 20% | 0.00 |
| Ohlson's, as estimated | 53,138 | ×2.36 | +0.85 | 12% | −0.56 |
| Book value | 75,897 | ×3.57 | +1.27 | 6% | −1.66 |

- **As the literature expects**: the fitted model explains the most
  (R² 0.56), the industry multiples come next, and Ohlson's without
  forecasts trails all but book value, biased (the market pays 2.3 times
  its value at the median).
- **The industry price-to-earnings** is typically closest (×1.37), but only
  for the profitable companies it can value; the fitted model values
  nearly all, losses included.
- **R&D adds little** pooled; at the latest month it lifts the R² from 0.42
  to 0.47.
- **Where the fitted model fails**: a one-time loss looks like a lasting
  one (AT&T in 2023, after a $24bn write-down, valued at a fifth of its
  market value).
- **Averaging three years' earnings doesn't fix it overall.** It halves
  the error for AT&T in late 2023 ($58–78bn against the plain model's
  $17–26bn, the market $107–120bn), but across all companies it is a
  little worse (R² 0.55 against 0.56) and in the latest month much worse
  (0.25 against 0.42): the market weighs the latest earnings more than a
  three-year average does, and looks through a write-down rather than
  averaging it in.
- **Operating cash flow** adds the write-downs back (non-cash), and alone
  fixes AT&T (\$142–156bn in 2023, the market \$107–137bn), but is worse
  across companies (R² 0.53): it also adds back depreciation, flattering
  capital-heavy businesses. **Given both**, earnings and cash flow, the fit
  weighs them and is the best model over the whole history (×1.38, R² 0.58),
  about even with the plain one in the latest month; for AT&T it helps only
  in part (\$33–94bn), the loss still pulling it down. Earnings before
  unusual items (impairments and restructuring as items of their own) would
  be the direct test, a change to the reader.

The expectation from the literature: the fitted models and the industry
multiples well ahead of Ohlson's without forecasts, and the fitted ones
ahead of the plain multiples. The `valuation` crate will hold them and the
evaluation, so that each claim here is measured on this data.

## Per company (2026-11-30)

The table above pools every company, and each model over the months it
can value: industry P/E's ×1.37 comes from 56,606 company-months, the
fitted model's ×1.41 from 75,461, because a price-to-earnings needs
positive earnings and so skips the losses and write-downs that are hardest
to value. Judged fairly, each model is scored on the same months, those
where every model values the company, and per company
(`cargo run --release -p store --example model_ranks` in atecce/optimates).
Over the 366 companies with two years of such months:

| Model | Best for | Median error | Mean rank (of 10) |
|---|---|---|---|
| Industry P/E | **64** companies | ×1.55 | 5.1 |
| Fitted, operating cash flow | 63 | ×1.47 | 4.5 |
| Industry P/B | 48 | ×1.62 | 5.5 |
| Market P/B | 42 | ×1.92 | 6.6 |
| Fitted, three years' earnings | 39 | ×1.48 | 4.6 |
| **Fitted, earnings and cash flow** | 34 | **×1.43** | **3.6** |
| Fitted with R&D | 33 | ×1.45 | 4.1 |
| Ohlson | 18 | ×2.49 | 7.6 |
| Fitted | 15 | ×1.47 | 4.5 |
| Book value | 10 | ×3.87 | 9.0 |

- **No model dominates.** Industry P/E is the best model for the most
  companies, and middling for the typical one: very good or poor,
  company by company. Fitted on earnings and cash flow is the most
  consistent: the lowest median error and the best mean rank, rarely the
  best, rarely bad.
- **Companies want different models**, and for reasons visible in their
  accounts:

  | Company | Best | Its error | Fitted, earnings and cash flow |
  |---|---|---|---|
  | Berkshire Hathaway | industry P/B | ×1.11 | ×1.83 |
  | Apple | industry P/E | ×1.24 | ×2.34 |
  | NVIDIA | industry P/E | ×1.90 | ×2.86 |
  | AT&T | fitted, operating cash flow | ×1.14 | ×1.23 |

  Berkshire is priced as an insurer, on its book (its earnings swing with
  its stocks; `src/companies/brk/README.md`, "Which model values Berkshire").
  Apple and NVIDIA are where the fitted models fail worst, undervaluing
  them by two to three times with a steady negative bias: the market pays
  for what their balance sheets don't carry (brands, platforms, designs),
  which their industries' price-to-earnings captures and book value,
  earnings and debt don't. AT&T is the reverse: capital-heavy, with
  write-downs, best valued on its cash flow.
- **So the app shows, for each company, each model's error on it**, best
  first, rather than one model for all.
- What this leaves out: months a model can't value (losses, for a
  price-to-earnings) aren't in it, so 366 of about 520 companies qualify,
  and the hardest cases aren't ranked.

## Why explaining the level isn't predicting the return (2026-11-29)

A model that explains market values well is not, by that, a model that
predicts returns. Measured on the fitted model, the best of the table:

**Forecasting next year's market value.** For 69,204 company-months, the
market value twelve months on, forecast three ways:

| Forecast of the market value a year ahead | Typical error |
|---|---|
| **Today's market value** | **×1.205** |
| Today's value by the fitted model | ×1.457 |
| 90% today's market value, 10% the model's | ×1.210 |

The price today beats the model, and mixing in even a tenth of the model
makes the forecast worse. This is the first reason: **the best forecast of
tomorrow's market value is today's**, which already holds everything the
model knows (book value, earnings, leverage, the industry's pricing) and
everything it doesn't. A model explains the level because the market
prices those fundamentals; that is the same fact as the price already
reflecting them. To forecast the market value better than the price, a
model has to know something the price doesn't, which is the claim of
mispricing, and the question of returns.

**Does the gap predict the return?** Each December, companies sorted by
the fitted model's value over their market value, and the growth of their
market value over the next twelve months (one month a year, so the years
don't overlap):

| December | Companies | Slope of growth on the gap | Cheapest fifth less dearest |
|---|---|---|---|
| 2011 | 334 | 0.60 | +44.6% |
| 2012 | 345 | 0.09 | +19.4% |
| 2013 | 357 | 0.85 | +41.8% |
| 2014 | 364 | −0.05 | −5.7% |
| 2015 | 392 | 0.13 | +21.5% |
| 2016 | 400 | 0.31 | +10.3% |
| 2017 | 403 | −0.05 | −4.3% |
| 2018 | 415 | 0.21 | +11.1% |
| 2019 | 425 | −0.11 | −13.0% |
| 2020 | 427 | 0.03 | +8.3% |
| 2021 | 428 | 0.10 | +17.5% |
| 2022 | 428 | 0.02 | +4.0% |
| 2023 | 440 | −0.01 | −3.7% |
| 2024 | 447 | −0.02 | +1.0% |
| **Mean** | | **0.15 (t = 2.08)** | **+10.9% (t = 2.40)** |

Pooled it looks like a signal. It is mostly in 2011–2013, and since 2017
it averages about +1% a year. That is the shape survivorship makes: the
companies here are today's S&P 500, so one that looked cheap in 2011 and
is in the index in 2026 is, by selection, one whose value rose; the
further back the start, the stronger the selection. And even without it:

- **Cheap on fundamentals is the value and profitability factors.** The
  gap of Ohlson's model loaded almost entirely on them (`VALUATION.md`,
  "The test"); this one has yet to be tested against them, and an excess
  over them, not a raw spread, is what would count as the model knowing
  something.
- **Market value isn't return.** Its growth counts shares issued and
  bought back and leaves out dividends; returns need adjusted prices.
- **Fourteen years** give a t of 2 for a mean that a few years carry.

**So the two tasks differ in kind.** The level asks how the market prices
fundamentals, and a model can learn it from prices, as the fitted one
does. The return asks where the market's pricing is wrong, which no model
fitted to prices can learn from those prices; at best, a persistent,
risk-adjusted gap in a sample free of survivors (the companies that left
the index, delisted or failed, which EDGAR has and the free price data
doesn't) would be evidence of it. The tests for that are the factor
regressions of `VALUATION.md`, run on this gap, on returns, on a sample
with the losers in it.

### Against the factors, on returns (2026-11-29)

The second and third objections, tested: Stooq's prices adjusted for
splits and dividends give each company's total return over the next
month, and the cheapest fifth by each model's gap less the dearest is
regressed on the Fama-French five factors and momentum
(`backtest/examples/valuation_gap.rs`, about 183 months from 2011).

| Model | Raw spread a month | Alpha a month (t) | SMB | HML | RMW | CMA | Mom |
|---|---|---|---|---|---|---|---|
| Fitted | +0.20% | **+0.31% (2.52)** | +0.32 | +0.27 | +0.19 | +0.13 | −0.32 |
| Fitted, earnings and cash flow | +0.15% | +0.26% (2.03) | +0.28 | +0.23 | +0.21 | +0.24 | −0.37 |
| Industry P/B | −0.25% | −0.17% (−1.32) | +0.01 | +0.36 | −0.04 | +0.06 | −0.32 |
| Ohlson | −0.23% | −0.10% (−0.61) | +0.27 | +0.69 | +0.37 | −0.14 | −0.24 |

- **The raw spread mostly goes.** On returns rather than market values it
  is +2.4% a year for the fitted model, not +10.9%: share issuance and
  buybacks were most of that.
- **The cheap are small, value, profitable, and fallen.** Every loading
  but the market's is significant; the strong negative momentum says the
  cheap fifth is mostly last year's losers, which momentum then drags.
- **The fitted models keep an alpha of 3–4% a year at t of 2–2.5**, the
  simple multiples and Ohlson's none. That is the first result here that
  could be the model knowing something, and it remains a sample of
  survivors: one that looked cheap in 2011 and is still listed in 2026
  had, by selection, a good fifteen years. Stooq's file has today's
  listings and only delistings since July 2026, so it widens the universe
  but doesn't free it of survivors; that needs a source with the dead.

## References

- Alford, A. W. (1992). The effect of the set of comparable firms on the
  accuracy of the price-earnings valuation method. *Journal of Accounting
  Research*.
- Barth, M. E., Beaver, W. H., and Landsman, W. R. (2001). The relevance
  of the value relevance literature for financial accounting standard
  setting: another view. *Journal of Accounting and Economics*.
- Bhojraj, S., and Lee, C. M. C. (2002). Who is my peer? A valuation-based
  approach to the selection of comparable firms. *Journal of Accounting
  Research*.
- Collins, D. W., Maydew, E. L., and Weiss, I. S. (1997). Changes in the
  value-relevance of earnings and book values over the past forty years.
  *Journal of Accounting and Economics*.
- Dechow, P. M., Hutton, A. P., and Sloan, R. G. (1999). An empirical
  assessment of the residual income valuation model. *Journal of
  Accounting and Economics*.
- Diebold, F. X., and Mariano, R. S. (1995). Comparing predictive
  accuracy. *Journal of Business and Economic Statistics*.
- Easton, P. D., and Sommers, G. A. (2003). Scale and the scale effect in
  market-based accounting research. *Journal of Business Finance and
  Accounting*.
- Edwards, E. O., and Bell, P. W. (1961). *The Theory and Measurement of
  Business Income*.
- Feltham, G. A., and Ohlson, J. A. (1995). Valuation and clean surplus
  accounting for operating and financial activities. *Contemporary
  Accounting Research*.
- Francis, J., Olsson, P., and Oswald, D. R. (2000). Comparing the
  accuracy and explainability of dividend, free cash flow, and abnormal
  earnings equity value estimates. *Journal of Accounting Research*.
- Frankel, R., and Lee, C. M. C. (1998). Accounting valuation, market
  expectation, and cross-sectional stock returns. *Journal of Accounting
  and Economics*.
- Gordon, M. J. (1962). *The Investment, Financing, and Valuation of the
  Corporation*.
- Kaplan, S. N., and Ruback, R. S. (1995). The valuation of cash flow
  forecasts: an empirical analysis. *Journal of Finance*.
- Lev, B., and Gu, F. (2016). *The End of Accounting and the Path Forward
  for Investors and Managers*.
- Liu, J., Nissim, D., and Thomas, J. (2002). Equity valuation using
  multiples. *Journal of Accounting Research*.
- Ohlson, J. A. (1995). Earnings, book values, and dividends in equity
  valuation. *Contemporary Accounting Research*.
- Penman, S. H., and Sougiannis, T. (1998). A comparison of dividend, cash
  flow, and earnings approaches to equity valuation. *Contemporary
  Accounting Research*.
- Peters, R. H., and Taylor, L. A. (2017). Intangible capital and the
  investment-q relation. *Journal of Financial Economics*.
- Preinreich, G. A. D. (1938). Annual survey of economic theory: the
  theory of depreciation. *Econometrica*.
- Rhodes-Kropf, M., Robinson, D. T., and Viswanathan, S. (2005). Valuation
  waves and merger activity: the empirical evidence. *Journal of Financial
  Economics*.
- Williams, J. B. (1938). *The Theory of Investment Value*.
