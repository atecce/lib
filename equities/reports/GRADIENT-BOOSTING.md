# Gradient-boosted trees, and price-to-book

2026-12-07

Breiman's "Statistical Modeling: The Two Cultures" (2001) set two ways of learning from data against each other. The first assumes a model of how the data were made and estimates its parameters. The second treats the mechanism as unknown and judges a method only by how well it predicts. The valuation models here belong to the first culture: Ohlson's present value of residual income, and regressions of log market value on book, earnings, leverage and industry. Gradient-boosted trees are the second culture's workhorse on tables of numbers. This report covers where they came from, the mathematics, and what they do to price-to-book against the models already here: Apple's implementation (Create ML) and a pure-Rust one (forust-ml), on the same companies.

## What they did

**The test.** Every December month-end from 2016 to 2025, and December 4, 2026, is a test date: 11 dates, about 450 US listings each.
- **Folds:** each company is valued by trees that never saw it that date. These are the same five folds the regressions here are scored on, so every model is out of sample in the same way.
- **The trees' inputs:**
  - the industry (two-digit SIC);
  - the log of book value;
  - return on equity;
  - three-year earnings over book;
  - cash flow over book;
  - leverage;
  - R&D over book;
  - Ohlson's cost of equity and persistence.
- **The target:** log price-to-book.
- **Both learners:** 300 rounds, depth 5, step 0.1. Each was trained two ways: on the test month's other companies only (as the regressions are), and on five years of month-ends up to it.
- **The scores:** each model's typical error (exp of the median |log(market / model)|) and the R² of log price-to-book.

| Model | Companies valued | Typical error | R² | Latest date: typical | R² |
| --- | --- | --- | --- | --- | --- |
| Create ML, five years | 4,917 | 1.37× | 0.67 | 1.36× | 0.65 |
| Create ML, the month | 4,917 | 1.38× | 0.67 | 1.35× | 0.66 |
| forust, the month | 4,917 | 1.39× | 0.67 | 1.36× | 0.65 |
| forust, five years | 4,917 | 1.39× | 0.63 | 1.37× | 0.66 |
| Regression: earnings and cash flow | 4,906 | 1.40× | 0.65 | 1.43× | 0.59 |
| Regression: with R&D | 4,906 | 1.41× | 0.65 | 1.41× | 0.60 |
| Regression: earnings | 4,906 | 1.42× | 0.63 | 1.41× | 0.56 |
| Industry's median P/B | 4,114 | 1.55× | 0.29 | 1.57× | 0.23 |
| Market's median P/B | 4,917 | 1.89× | −0.01 | 1.86× | −0.03 |
| Ohlson | 4,338 | 2.44× | −0.69 | 2.78× | −1.11 |
| Book value | 4,917 | 3.86× | −2.14 | 3.84× | −2.37 |

The industry's median price-to-earnings values only companies with positive earnings and three peers. That is the easier three quarters of them, so it compares fairly only on those:

| On those 3,711 companies | Typical error | R² |
| --- | --- | --- |
| Create ML, five years | 1.36× | 0.68 |
| forust, five years | 1.37× | 0.63 |
| Industry's median P/E | 1.38× | 0.45 |

**What it says.**
- **The trees win, but narrowly.** Their typical error, 1.37–1.39×, beats the best regression's 1.40×, and their R² is a little higher. The regressions' log-linear form, with an intercept for each industry, was close to the market's own.
- **Where the trees' edge shows: the spread.** The industry's P/E is about as close to the median company but explains much less of the spread in price-to-book (R² 0.45 against 0.68). A multiple gets the typical company right and the unusual ones wrong. The trees get both.
- **Five years of history barely helps.** Trees trained on sixty month-ends do no better than trees trained on one, so how the market prices fundamentals moves enough over five years that old prices add as much noise as signal.
- **Ohlson's present value is the worst model that uses earnings.** It is off by 2.4× typically, which says more about its inputs (a cost of equity and a persistence for each company, estimated from few annual reports) than about residual income.

## Apple's against Rust's

| | Create ML | forust-ml |
| --- | --- | --- |
| Typical error, the month | 1.38× | 1.39× |
| Typical error, five years | 1.37× | 1.39× |
| Seconds for 55 fits, the month (about 370 companies) | 23.2 | 6.8 |
| Seconds for 55 fits, five years (about 20,000 company-months) | 77.2 | 15.1 |
| Missing inputs | handled (learned) | handled (learned) |
| Industry | a category | its code, as a number |
| Runs on | macOS (training), every Apple device (Core ML) | anywhere Rust compiles, with no C underneath |

Both ran on the same Mac, with the same 55 splits and the same hyperparameters. Create ML was slightly more accurate. That is probably because it treats the industry as a category, splitting on any set of industries, where forust can only split SIC codes above and below a number. forust trained three to five times faster. Neither result is large enough to choose by. What does decide is where the model runs:
- **Create ML's trees export to Core ML**, the format the iPhone runs natively.
- **forust's trees are Rust.** They would run wherever lib's valuation code already runs: the server, and the phone through uniffi.

So a pure-Rust gradient booster in lib is possible, and it doesn't need Apple's.

## Where they came from

**Trees.**
- In 1963, Morgan and Sonquist at Michigan's Survey Research Center split survey data again and again on whichever variable best separated the outcome. Their AID, Automatic Interaction Detection, was the first regression tree.
- Breiman, Friedman, Olshen and Stone's *Classification and Regression Trees* (CART, 1984) made trees a statistical method: binary splits, pruning by cross-validation, and the squared-error criterion still used.
- Quinlan's ID3 (1986) and C4.5 (1993) did the same from machine learning's side.

A single tree is easy to read but unstable. A small change in the data changes the first split, and with it everything below.

**Boosting.**
- **1988–1989:** Kearns and Valiant asked whether a "weak" learner, one slightly better than chance, could be made strong.
- **1990:** Schapire proved it could ("The Strength of Weak Learnability").
- **1995–1997:** Freund and Schapire's AdaBoost made the idea practical. It trains each new classifier on the examples the last ones got wrong, weighted up, then lets them vote. It won the Gödel Prize in 2003.
- **Why it worked was unclear,** until statisticians re-read it as optimization:
  - Breiman ("Arcing Classifiers", 1998) noticed the connection.
  - Friedman, Hastie and Tibshirani ("Additive Logistic Regression: A Statistical View of Boosting", 2000) showed AdaBoost to be forward stagewise fitting of an additive model under exponential loss.
  - Mason, Baxter, Bartlett and Frean (1999) showed it to be gradient descent in a space of functions.

**Gradient boosting.**
- **2001:** Friedman's "Greedy Function Approximation: A Gradient Boosting Machine" (Annals of Statistics) generalized boosting to any differentiable loss: fit each new tree to the loss's negative gradient, and add it scaled down.
- **2002:** His "Stochastic Gradient Boosting" added subsampling the rows at each step.
- **The same years:** Breiman's random forests (2001) took the other road out of a tree's instability, averaging many deep trees grown on resampled data, instead of adding many shallow ones in sequence.

**The engineering decade.**
- **XGBoost** (Chen and Guestrin, 2016):
  - took a second-order (Newton) step instead of a gradient step;
  - added penalties on the number of leaves and their weights to the objective;
  - learned a default direction for missing values at each split;
  - found splits on quantile sketches, so that it scaled.
- **LightGBM** (Microsoft, 2017) binned features into histograms and grew trees leaf by leaf.
- **CatBoost** (Yandex, 2018) handled categories with ordered target statistics, avoiding the leak of a row's own target into its encoding.
- **Since then:** on tables of a few dozen columns, these have stayed hard to beat. Grinsztajn, Oyallon and Varoquaux ("Why do tree-based models still outperform deep learning on tabular data?", 2022) found trees ahead of neural networks on most such benchmarks.

**Apple's and Rust's.**
- **Apple:** in 2016 Apple bought Turi, the company behind GraphLab Create. Turi Create, open-sourced in 2017, documented its boosted trees as built on XGBoost. Create ML, Apple's training framework on the Mac since 2018, carries those models: MLBoostedTreeRegressor and MLBoostedTreeClassifier. They export to Core ML for an iPhone to run.
- **Rust:** forust-ml is a pure-Rust gradient booster in XGBoost's style, with Newton steps, histogram bins and learned missing-value directions. It has no C or C++ underneath, unlike the Rust bindings to XGBoost and LightGBM.

**In finance.**
- Gu, Kelly and Xiu ("Empirical Asset Pricing via Machine Learning", Review of Financial Studies, 2020) predicted US stock returns from 94 characteristics and macro variables. Trees and neural networks roughly doubled the Sharpe ratio of the linear models' long-short portfolios. Most of the gain came from interactions and nonlinearity in a few characteristics: momentum, liquidity and volatility.
- Bryzgalova, Pelger and Zhu ("Forest Through the Trees", 2020 onward) built test portfolios from trees' splits.

Both kept the second culture's rule: judge a model by what it predicts out of sample.

## The mathematics

A boosted model is a sum of M trees, each shrunk by a step ν:

**F(x) = F₀ + ν Σ_m f_m(x)**

A tree f maps each input x to one of its T leaves, q(x), and returns that leaf's weight: f(x) = w_q(x). Its depth bounds how many inputs can interact in one term. A tree of depth d can express an interaction of up to d inputs, such as return on equity that matters differently by industry and leverage.

**Each step fits the loss's gradient.** Over the training rows, the loss is

**L = Σ_i l(y_i, F(x_i))**

At step m, each row's gradient and curvature at the current fit are

**g_i = ∂l/∂F, h_i = ∂²l/∂F²**

For squared error, l = ½(y − F)², so g_i = F(x_i) − y_i (the residual, negated) and h_i = 1. Fitting a tree to −g_i is fitting it to what the model so far gets wrong. That is Friedman's machine.

**The Newton step (XGBoost's, forust's).** Expand the loss to second order around the current fit, and add penalties for T leaves and their weights:

**L̃ = Σ_i [g_i f(x_i) + ½ h_i f(x_i)²] + γT + ½λ Σ_j w_j²**

Sum g and h over the rows in each leaf j, as G_j and H_j. Then each leaf's best weight, and the objective it reaches, are

**w_j* = −G_j / (H_j + λ), L̃* = −½ Σ_j G_j² / (H_j + λ) + γT**

So a candidate split of a leaf into left and right is worth

**gain = ½ [G_L² / (H_L + λ) + G_R² / (H_R + λ) − (G_L + G_R)² / (H_L + H_R + λ)] − γ**

The tree grows greedily, taking the best gain over every input and threshold. With features binned into histograms (a few hundred bins), the thresholds to try are only the bin edges. That is what makes it fast.

**Missing values.** At each split, the rows with the input missing are sent both ways in turn, and they go the way with the larger gain. The tree learns what a missing R&D figure or an unknown leverage means, instead of having it filled in.

**What the knobs trade.**
- **The step ν and the number of rounds:** a smaller step needs more rounds and generalizes better.
- **Depth:** the order of the interactions.
- **λ, γ and the minimum leaf weight:** these keep leaves from fitting a handful of companies.
- **Subsampling rows or columns at each round:** adds Friedman's stochastic regularization.

**What it gives up.** A linear model's coefficient says how much market value a dollar of earnings adds. A forest of 300 trees doesn't say anything that short. What can be recovered are each input's contributions to one prediction, in Shapley values. Trees also can't extrapolate: past the largest return on equity they saw, they predict what they predicted at the largest. And they only interpolate between the companies they were shown.

## Why price-to-book is a fair test

The fitted models here regress log market value on log book, log earnings, a loss indicator, leverage, optionally R&D and cash flow, and an intercept for each industry. That imposes three things:
- each input's effect is log-linear;
- inputs don't interact except through the industry's intercept;
- a missing input is a zero with an indicator.

Trees impose none of these. They are unchanged by any monotone transform of an input, logged or not, and they find interactions and thresholds on their own. If the regressions' form is close to right, trees will match them. If the market prices returns on equity differently by industry, or pays nothing for earnings below some level, trees will find it.

The trees here predict log price-to-book rather than log market value. Each input is scaled by book value, so a company's size enters only through the log of its book. A model fitted on large companies can then value a small one.

## Sources

- James Morgan and John Sonquist, "Problems in the Analysis of Survey Data, and a Proposal", Journal of the American Statistical Association, 1963.
- Leo Breiman, Jerome Friedman, Richard Olshen and Charles Stone, *Classification and Regression Trees*, 1984.
- Robert Schapire, "The Strength of Weak Learnability", Machine Learning, 1990.
- Yoav Freund and Robert Schapire, "A Decision-Theoretic Generalization of On-Line Learning and an Application to Boosting", Journal of Computer and System Sciences, 1997.
- Jerome Friedman, Trevor Hastie and Robert Tibshirani, "Additive Logistic Regression: A Statistical View of Boosting", Annals of Statistics, 2000.
- Jerome Friedman, "Greedy Function Approximation: A Gradient Boosting Machine", Annals of Statistics, 2001; "Stochastic Gradient Boosting", Computational Statistics & Data Analysis, 2002.
- Leo Breiman, "Random Forests", Machine Learning, 2001; "Statistical Modeling: The Two Cultures", Statistical Science, 2001.
- Tianqi Chen and Carlos Guestrin, "XGBoost: A Scalable Tree Boosting System", KDD, 2016.
- Guolin Ke and others, "LightGBM: A Highly Efficient Gradient Boosting Decision Tree", NeurIPS, 2017.
- Liudmila Prokhorenkova and others, "CatBoost: Unbiased Boosting with Categorical Features", NeurIPS, 2018.
- Shihao Gu, Bryan Kelly and Dacheng Xiu, "Empirical Asset Pricing via Machine Learning", Review of Financial Studies, 2020.
- Léo Grinsztajn, Edouard Oyallon and Gaël Varoquaux, "Why Do Tree-Based Models Still Outperform Deep Learning on Typical Tabular Data?", NeurIPS, 2022.
