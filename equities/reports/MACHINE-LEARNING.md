# Choosing a model for each company: machine learning in Apple's and Rust's ecosystems

2026-12-12

The app's job is to guide the choice of a valuation model for each company. The general models fail: no one model values every company well, so the choice has to become particular. This report sets out what is in the app now, and what each ecosystem offers for the next steps: Apple's frameworks on the phone and the Mac, and Rust's crates in lib. It also covers the measurements of the two against each other so far. Swift is admitted for two things, drawing the screens and Apple's machine learning, so each Apple framework below is weighed against its Rust counterpart.

## Why the choice has to be particular

At the end of November 2026, across up to 466 companies, the models in lib valued each company out of sample. A company is valued by a model that never saw it that month. The typical error is the geometric mean of how far off each value is.

| Model | Companies | Typical error | Within 25% | R² of log price-to-book |
| --- | --- | --- | --- | --- |
| industry P/E | 367 | 1.34× | 41% | 0.44 |
| fitted (book, earnings, leverage, industry) | 463 | 1.39× | 35% | 0.57 |
| fitted with R&D | 463 | 1.41× | 34% | 0.61 |
| fitted, earnings and cash flow | 463 | 1.42× | 33% | 0.60 |
| fitted, three years' earnings | 460 | 1.43× | 34% | 0.53 |
| fitted, cash flow | 464 | 1.48× | 28% | 0.51 |
| industry P/B | 390 | 1.57× | 26% | 0.22 |
| market P/B | 466 | 1.88× | 15% | −0.03 |
| Ohlson (residual income) | 442 | 2.74× | 8% | −1.08 |
| book | 466 | 3.78× | 6% | −2.38 |

**Choosing per company works, out of sample.** For each company, the model with the smallest typical error over the month-ends from December 2021 to June 2025 was chosen. That choice was then scored on the month-ends from July 2025 on, against using one model for every company:

| Companies | Chosen per company | Fitted for all | Industry P/E for all | Best in hindsight | Chosen beats fitted |
| --- | --- | --- | --- | --- | --- |
| all (442) | 1.50× | 1.58× | 1.59× | 1.26× | 57% of companies |
| financials, SIC 60–67 (92) | 1.30× | 1.45× | 1.48× | 1.17× | 67% |
| operations, the rest (350) | 1.56× | 1.62× | 1.62× | 1.29× | 55% |

Choosing on a company's own history closes about a quarter of the gap between one model for all and the best in hindsight, and more for the books. Within the kinds, the winners differ:
- **Financials and utilities:** book-based models (industry price-to-book is the most frequent winner, fitting near 1.15–1.2×).
- **Software:** the R&D and cash-flow models; price-to-book fits it badly.

**Refitting within a kind doesn't help; choosing does.** The test (optimates' `examples/kinds.rs`) fitted boosted trees to log price-to-book from the valuation inputs. It fitted them once on every company, and separately within each kind (financials against operations), out of fold on each December since 2016:

| Boosted trees | Financials | Operations |
| --- | --- | --- |
| fitted on all together | 1.512× | 1.585× |
| fitted within each kind | 1.517× | 1.584× |

A flexible learner finds the kind by itself, through leverage and returns on book. So a company's kind is a guide to which model to choose for it, not a reason to refit the same model on fewer companies.

**A particular model, tried: Apple's vendor non-trade receivables.** The hypothesis: Apple's receivables from its assemblers, for components it bought in bulk, lead its operating margins. The test (`examples/apple_receivables.rs`) used 58 quarters, holding out the last eight. The target is next quarter's margin change on the year before. It is predicted from this quarter's margin change, revenue growth and season, with and without the receivables' growth and their share of revenue. Mean absolute error, in points of margin:

| | Without the receivables | With them |
| --- | --- | --- |
| Linear | 0.91 | 0.93 |
| Boosted trees | 1.35 | 1.12 |
| The same change as this quarter | 0.78 | |

The receivables help the trees but nothing beats persistence yet, on fifty quarters to learn from. The hypothesis stays open: receivables against the next quarter's cost of sales, or supplier data monthly, are the next forms to try. Apple's page learns both versions on the device, so each new quarter tests it again.

That is the case for the app's design: rank the models for each company, choose by its own record, and learn its kind and its particulars.

The best general model is right to within 25% for two companies in five. For some companies a particular model does much better. Berkshire's price-to-book fit is near 1.25×, because it is a book that accumulates. Apple's book is almost meaningless: it returns its earnings at once, so no book-based model can fit it. So the app's design follows the failure:

1. **Every company, the general models ranked for it** ("Which models value it best" on each page). This is the reference.
2. **Its kind of business**, with the panels every company of the kind shares:
   - an operation that returns its cash (Apple);
   - a book that accumulates, with little leverage (Berkshire) or a lot (JPMorgan, Goldman Sachs);
   - an automaker that lends (GM, Ford) or doesn't (Tesla).
3. **Its own page as it is learned:** its own operating metrics, and models fitted to its own figures. Apple's tests whether vendor non-trade receivables lead its operating margins.
4. **Next: one model whose loadings are particular.** Each company's exposures are learned from its own characteristics (Gu, Kelly and Xiu, below). It is general in form and particular in effect, and it gives the measure of how much of each company's value is its own.

## What the app learns on the phone now

| What | How | Apple's | Rust's |
| --- | --- | --- | --- |
| The brief: a company's figures in sentences | Foundation Models (Apple's on-device language model), guided generation into a fixed structure | yes | none on the device |
| What the owner opens next ("Likely next") | Boosted-tree classifier on the device's visit history (lib's `attention` rows) | Create ML | forust-ml (lib's `learn`) |
| A model per company page | Linear regression on its quarterly figures, lagged a quarter (lib's `learning::lagged`), judged on four unseen quarters | Create ML | least squares (lib's `learn`) |
| The general valuation models | Least squares and present values, on the server and the device | none | lib's `valuation` |

## Apple against Rust, measured

The same rows, with the same settings, fitted by Create ML and by lib's `learn::fit_predict`. The data is Friedman's first benchmark table (ten features, five that matter, a sine and a square among them), seeded so every device makes the same table. Errors are root mean squared error, or the share classified wrong, on rows neither learner saw.

**On the iPhone:**

| Rows | Learner | Create ML | Rust | Create ML's error | Rust's error |
| --- | --- | --- | --- | --- | --- |
| 1,000 | linear | 0.080 s | 0.002 s | 2.642 | 2.638 |
| 10,000 | linear | 0.118 s | 0.003 s | 2.631 | 2.631 |
| 50,000 | linear | 0.549 s | 0.013 s | 2.628 | 2.628 |
| 1,000 | boosted trees | 0.191 s | 0.050 s | 1.794 | 1.712 |
| 10,000 | boosted trees | 0.336 s | 0.070 s | 1.316 | 1.297 |
| 50,000 | boosted trees | 0.758 s | 0.172 s | 1.173 | 1.194 |
| 10,000 | logistic (classification) | 0.223 s | 0.010 s | 16.6% | 16.6% |
| 10,000 | boosted trees (classification) | 0.422 s | 0.089 s | 6.6% | 7.1% |

On the Mac the ratios are the same. The accuracy is at parity, with Rust slightly ahead at the smaller sizes and Create ML at the larger. Rust is 4–5× faster on trees, about 40× on linear regression and about 20× on logistic regression.

Both run on the CPU. Create ML's trees and regressions come from Turi Create, which Apple bought in 2016; its boosted trees are built on XGBoost. Apple's chips give these models no edge that Rust compiled for the same chip lacks. The edge from the Neural Engine, the GPU and the memory they share is for neural networks.

## Companies alike, by what they do: Apple's embeddings against Rust's

Each company's own words were embedded: the opening of Item 1 ("Business") of its latest 10-K, 300 words, for 458 companies. Two models did it:
- **Apple's NaturalLanguage** sentence embedding, built into every Apple device, 512 dimensions.
- **all-MiniLM-L6-v2** (sentence-transformers, 384 dimensions), run from Rust with candle.

A good embedding puts companies in the same business near each other. The test takes each company's five nearest by cosine similarity and counts how many share its industry code (SIC).

| | Five nearest share 2 digits | 3 digits | 458 texts, on the Mac's CPU |
| --- | --- | --- | --- |
| Apple's NaturalLanguage | 26% | 18% | 54 s |
| MiniLM with candle (Rust) | 38% | 26% | 45 s |
| By chance | 5% | 2% | |

MiniLM is better and faster. The difference shows in the neighbors:

| Company | MiniLM's nearest | Apple's nearest |
| --- | --- | --- |
| Intuit | Salesforce, Workday, MSCI, Tesla, ServiceNow | Paychex, Moody's, Coinbase, Jack Henry, T. Rowe Price |
| NVIDIA | Super Micro, Tesla, Ciena, Salesforce, Palantir | HP, Monolithic Power, Super Micro, Applied Materials, Synopsys |

MiniLM reads Intuit as seat software, the software report's basket. It reads NVIDIA as accelerated computing.

candle's Metal backend panicked on this Mac (macOS 14.4, Xcode 15.4), so both ran on the CPU. A newer macOS is expected to run candle's GPU path.

## A neural valuation model on Apple's GPU (MLX) against boosted trees

The test (optimates' `data/mlx`, `mlx-valuation`) predicted log price-to-book from the eight valuation inputs:
- book, return on equity, three years' earnings, cash flow, leverage, R&D, the cost of equity, persistence.

It was scored out of fold on each December since 2016 and the latest months: 12 dates, about 4,950 company-values. Two methods:
- **A network trained by Apple's MLX on the Mac's GPU:** two hidden layers of 64, Adam, mini-batches. It ran from Rust through mlx-rs 0.21, the newest MLX that Xcode 15.4's Metal compiler builds.
- **forust's boosted trees, on the CPU.**

| | Typical error | Time, all dates |
| --- | --- | --- |
| Boosted trees, trained on the month | 1.570× | 6.4 s |
| Boosted trees, trained on five years | 1.576× | 15.9 s |
| MLX network, trained on the month | 1.577× | 46.9 s |
| MLX network, trained on five years | 1.623× | 85.6 s |

**What it shows:**
- **The network matches the trees but doesn't beat them,** at about seven times the time, GPU and all.
- **Five years of history make both worse:** valuations drift, and the latest month is the better guide.
- **On a table of eight numbers per company, trees remain the tool.** Networks earn their cost with many characteristics and their interactions (Gu, Kelly and Xiu used 94), or with text.

So the conditional factor model needs the wider characteristics before MLX can show what the GPU adds.

**On the iPhone.** The same network runs through Apple's mlx-swift on the phone's GPU, compiled by Xcode Cloud; none of the app's own code is C++. It sits in the app's Apple against Rust screen beside Create ML's and Rust's learners. The valuation rows are November 2026's companies, folds 0–3 against 4; their errors are root mean squared, in log price-to-book.

| Test | Create ML | Rust | MLX network (GPU) |
| --- | --- | --- | --- |
| Friedman, 1,000 rows (trees) | 0.25 s, 1.794 | 0.06 s, 1.712 | 6.30 s, 2.619 |
| Friedman, 10,000 rows | 0.45 s, 1.316 | 0.13 s, 1.297 | 0.95 s, 2.443 |
| Friedman, 50,000 rows | 1.12 s, 1.173 | 0.27 s, 1.194 | 1.44 s, 1.249 |
| Valuation, 362 companies | 0.19 s, 0.622 | 0.06 s, 0.623 | 0.51 s, 0.644 |

**What the phone shows:**
- **MLX trains a network on the phone's GPU in about a second,** even on 50,000 rows. The first call pays for compiling its GPU kernels, the 6.3 s at 1,000 rows.
- **The network needs data:** poor at 1,000 and 10,000 rows, nearly level with the trees at 50,000, slightly behind on 362 companies (where linear regression, 0.618–0.627, does as well as anything).
- **On tables of a few numbers, Rust's trees are the best or within a hair, and the fastest by 2–20×.** MLX's place on the phone is bigger models: embeddings, and the wide conditional factor model.

On this Mac (macOS 14.4, Xcode 15.4), MLX's Metal backend failed after many trainings in one process: first "Command buffer execution failed", then on the CPU an event timeout. Each test date in a fresh process ran cleanly on the GPU. candle's Metal path panicked outright. Both are worth trying again on a newer macOS.

## The conditional factor model: loadings from each company's characteristics

The question from the start was whether a model can be general in form and particular in effect. The conditional factor model is that kind of model. Next month's excess return is a few factors times loadings that are each company's own, computed from its characteristics. There are two versions:
- **IPCA** (Kelly, Pruitt and Su, 2019): the loadings are linear in the characteristics. It lives in lib as `backtest::ipca`, fitted by alternating least squares.
- **The conditional autoencoder** (Gu, Kelly and Xiu, 2021): the loadings come from a network of the characteristics, and the factors from the characteristic-managed portfolios. It is trained by MLX on the Mac's GPU (optimates' `mlx-factors`).

**The panel:** 78,039 company-months over 184 months, with 13 characteristics ranked each month:
- the valuation inputs: book, return on equity, three years' earnings, cash flow and R&D to book, leverage, the cost of equity, persistence;
- price-to-book and size;
- momentum, last month's return and volatility.

The returns are next month's excess returns (Stooq's total-return closes less the three-month bill).

**The test:** refitted each January from 2017 on every month before, and judged on the months of each year as the papers judge them:
- **total R²:** with the month's own factors;
- **predictive R²:** with the factors' earlier mean, a forecast.

| Factors | IPCA total | IPCA predictive | Autoencoder total | Autoencoder predictive |
| --- | --- | --- | --- | --- |
| 1 | 27.5% | 1.70% | 27.6% | 1.74% |
| 3 | 34.3% | 1.66% | 30.2% | 1.83% |
| 5 | 36.5% | 1.66% | 30.4% | 1.81% |

**What it shows:**
- **A few factors whose loadings come from what a company is explain about a third of individual monthly returns** on companies the fit never saw. That's more than across all US stocks, as expected for large companies.
- **The predictive R² is a genuine monthly forecast, near 1.7–1.8%,** large for individual stocks.
- **The network forecasts a little better and explains each month a little less,** the pattern of Gu, Kelly and Xiu.
- **With 13 characteristics its edge is small.** The method's case rests on many characteristics and their interactions.

**Wider, to 34 characteristics.** The test (`examples/ipca --wide`) added 21, each as filed by the month's end:
- from the filings: gross profitability, operating margin, accruals, asset and sales growth, R&D and SG&A to sales, capex, cash, debt, inventory and goodwill to assets, payout yield, stock pay and receivables to revenue, the current ratio, interest coverage, share issuance;
- from prices: six-month momentum, long-term reversal, dollar volume.

| Factors | IPCA | Network, unregularized | Network, early-stopped ensemble of three |
| --- | --- | --- | --- |
| 1 | 27.4% / 1.73% | 27.5% / 1.75% | 15.9% / 1.36% (9 of 10 years) |
| 3 | 34.8% / 1.69% | 30.6% / 1.52% | 23.7% / 1.66% |
| 5 | 37.2% / 1.69% | 32.6% / 1.53% | 30.8% / 1.72% |

(Total R² / predictive R², out of sample, 2017–2026.)

**What the wider panel shows:**
- **Widening helps IPCA a little,** to 37.2% total with five factors.
- **The network gains nothing.** Unregularized it overfits the wider panel: it fits each month better but forecasts worse. Stopped early and averaged, it learns too little to explain the months, and its best forecast (1.72%) is within noise of IPCA's.
- **On about 500 large companies, the linear model is as good as the network.** Gu, Kelly and Xiu's nonlinear gains came from some 30,000 stocks, small companies included.

So IPCA in lib, pure Rust and fast, is the conditional model for this app. The network waits for a wider universe of companies.

## Apple's ecosystem

- **Create ML** (training, on the Mac and in apps):
  - Tabular: linear and logistic regression, boosted trees, random forests, decision trees.
  - A recommender, which learns which items go together from what a user chose.
  - Text and word classifiers.
  - Image, sound and activity classifiers, which have no use here.
  - Use here: the tabular learners, now matched by Rust. The recommender could suggest companies like the ones the owner studies.
- **Core ML** (running models on the device, on the CPU, GPU or Neural Engine):
  - Runs models trained elsewhere: Create ML's, MLX's, or converted ones. Converting from PyTorch needs Apple's coremltools, which is Python.
  - Updatable models can be fine-tuned on the device for nearest-neighbor classifiers and neural networks.
  - Use here: running a neural factor model on the phone.
- **MLX** (2023: arrays, automatic differentiation and neural networks on Apple silicon's shared memory, with Swift, C++ and Python front ends):
  - Trains on the Mac's GPU without copying data between processor and GPU.
  - mlx-swift runs on the iPhone.
  - Use here: training the conditional factor model on every company's history.
- **NaturalLanguage:**
  - Word and sentence embeddings on the device, and contextual embeddings in a BERT-like model.
  - Use here: embedding each company's 10-K business description and letters, to find companies alike. These decide which baskets they belong in: the LLM basket against the seat-SaaS basket, for instance.
- **Foundation Models** (iOS 26: the on-device language model, guided generation into Swift types, tool calling, trainable adapters):
  - Use here: the brief. Next, briefs that call the app's own tools (the store, the models' rankings), and an adapter trained on the reports' style.
  - Rust has no counterpart on the device.
- **Vision:**
  - Text recognition (OCR) on the device.
  - Use here: brokerage statements, 1099s and the IRS's PDFs, read privately, for the tax and wash-sale work.
- **Accelerate:**
  - BLAS, LAPACK and vector routines, tuned for Apple's chips (including the matrix units in their CPUs).
  - Rust can link it too, so it is not a reason for Swift.

## Rust's ecosystem

- **Linear algebra:**
  - nalgebra, ndarray, and faer (fast dense factorizations).
  - lib's own normal equations, in `stats::least_squares`, which is enough for the few dozen columns here.
- **Classical learning:**
  - linfa: scikit-learn's kind, with linear and logistic regression, elastic net, trees, k-means, PCA and SVMs.
  - smartcore: random forests and more.
- **Boosted trees:**
  - forust-ml, in lib now: pure Rust, XGBoost-style Newton steps and histograms.
  - perpetual, from forust's author, which needs no hyperparameter tuning.
  - Bindings to LightGBM and XGBoost (C++ underneath).
- **Neural networks:**
  - candle (Hugging Face): CPU, CUDA and Metal; inference and training; runs sentence embedders and small language models.
  - burn: training and inference, with backends for the GPU through wgpu and Metal.
  - mlx-rs: bindings to MLX.
  - tch: bindings to PyTorch's C++ library.
- **Running trained models:**
  - ort, ONNX Runtime from Rust. Its Core ML execution provider hands the work to Apple's Neural Engine and GPU, so a Rust program on the phone can reach the same hardware Core ML does.

## How each step of choosing a model maps

| Step | What it needs | Apple's | Rust's | Where |
| --- | --- | --- | --- | --- |
| Rank the general models per company | Least squares, present values, out-of-sample scoring | — | lib's `valuation` | done |
| Fit models per kind of business (books, operations, lenders) and test them against the general ones | Pooled regressions and trees within a kind | Create ML | `learn` (least squares, forust) | next |
| A company's own model (Apple's receivables) | Small regressions on its quarters | Create ML | `learn` | started (the learners) |
| Companies alike, by what they do | Text embeddings of filings | NaturalLanguage, Core ML | candle, ort | to build |
| One model with particular loadings (conditional factors) | A neural network trained on every company's history | MLX to train, Core ML to run | candle or burn on Metal | to build; where the GPU matters |
| Explain a company's figures in words | An on-device language model | Foundation Models | none on the device | done (the brief) |
| Read documents privately | OCR | Vision | — | to build |

**Gu, Kelly and Xiu's results**, the literature behind the conditional step:
- "Empirical Asset Pricing via Machine Learning" (Review of Financial Studies, 2020) found that trees and neural networks predict returns from companies' characteristics better than linear models. The gains came from interactions between characteristics.
- "Autoencoder Asset Pricing Models" (Journal of Econometrics, 2021) made each company's factor loadings a learned function of its characteristics.

For this app that is exactly the bridge between "no general model" and having to hand-build every company's page. The network learns which characteristics matter for which kind of company, and its residual is each company's own.

## Where this points

- **Models in lib's Rust.** At parity in accuracy and several times faster, the same code runs on the server, the Mac and the phone. The attention model and the company learners can move to `learn` with a line each.
- **Apple's frameworks where nothing in Rust does the same on the device:** Foundation Models for language, Vision for documents, and the Neural Engine for large networks. For the last, Core ML runs them, or ort reaches the Neural Engine through Core ML from Rust.
- **The next experiments, in order:**
  1. Per-kind models against the general ones, on the same out-of-sample scoring.
  2. Apple's receivables as a ratio and through trees.
  3. Filing embeddings for company similarity.
  4. The conditional factor model on MLX, against candle on Metal.

## Sources

- Leo Breiman, "Statistical Modeling: The Two Cultures", Statistical Science, 2001.
- Jerome Friedman, "Multivariate Adaptive Regression Splines", Annals of Statistics, 1991 (the benchmark table).
- Shihao Gu, Bryan Kelly and Dacheng Xiu, "Empirical Asset Pricing via Machine Learning", Review of Financial Studies, 2020; "Autoencoder Asset Pricing Models", Journal of Econometrics, 2021.
- James Ohlson, "Earnings, Book Values, and Dividends in Equity Valuation", Contemporary Accounting Research, 1995.
- Apple's documentation for Create ML, Core ML, MLX, NaturalLanguage, Foundation Models, Vision and Accelerate; the crates' documentation (forust-ml, linfa, smartcore, candle, burn, ort, faer).
- This repository: `learn`, `learning`, `attention`, `valuation`; the app's Apple against Rust screen.
