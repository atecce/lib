# Factors as a vector space

How many directions in the cross-section of returns matter, which
characteristics make them up, and which predict. The math behind a
conditional factor analysis for `equities` (`characteristics.rs` computes
the characteristics; `prices` compiles the returns), and where
company-specific factors (Tesla's deliveries, Robinhood's options revenue)
fit in it.

## 1. The setup

$N_t$ stocks in month $t$, $T$ months. For each stock $i$:

- $r_{i,t+1}$: its return over the next month, in excess of the risk-free
  rate.
- $z_{i,t} \in \mathbb{R}^L$: its $L$ characteristics known at the end of
  month $t$ (size, book-to-market, momentum, profitability, investment, …),
  each **ranked cross-sectionally** and mapped to $[-\tfrac12, \tfrac12]$,
  so that units and outliers don't matter and every month is comparable.
  A constant $1$ is appended, for the market.

Stack them: $Z_t \in \mathbb{R}^{N_t \times L}$, $r_{t+1} \in \mathbb{R}^{N_t}$.

## 2. Characteristic-managed portfolios

Each characteristic defines a long-short portfolio: weight each stock by its
rank. The $L$ portfolio returns of month $t+1$ are

$$
x_{t+1} = \frac{1}{N_t} Z_t^\top r_{t+1} \in \mathbb{R}^L .
$$

$x_{t+1}$ is one point in $\mathbb{R}^L$; the $T$ months are a cloud of
points there. Its mean and covariance,

$$
\mu = \mathbb{E}[x], \qquad \Sigma = \operatorname{Cov}(x),
$$

are all a linear factor model of the cross-section needs. The "factor zoo"
is this: $L$ is large (hundreds have been published) but the cloud is thin,
spread along a few directions.

## 3. A change of basis: principal components

Diagonalize the covariance:

$$
\Sigma = Q \Lambda Q^\top, \qquad Q^\top Q = I, \qquad
\Lambda = \operatorname{diag}(\lambda_1 \ge \lambda_2 \ge \dots \ge \lambda_L).
$$

The columns $q_k$ of $Q$ are a new orthonormal basis of $\mathbb{R}^L$; the
principal-component portfolios are $p_{k,t} = q_k^\top x_t$, uncorrelated,
with variances $\lambda_k$. Two readings:

- **How many directions:** the share of variance in the first $K$,
  $\sum_{k \le K} \lambda_k / \sum_k \lambda_k$.
- **What each is made of:** $q_k$'s largest entries (in absolute value)
  name the characteristics the component mostly is: "translated down to a
  basis, and within it the largest components identified."

But variance is not what pays. The first component is usually the market
moving; a direction can be quiet and still carry a premium.

## 4. What pays: the stochastic discount factor

A linear SDF in the portfolios, $m_{t+1} = 1 - b^\top (x_{t+1} - \mu)$,
prices them ($\mathbb{E}[m\,x] = 0$) when

$$
b = \Sigma^{-1} \mu ,
$$

the weights of the maximum-Sharpe (tangency) portfolio, whose squared
Sharpe ratio is

$$
S^2 = \mu^\top \Sigma^{-1} \mu = \sum_{k=1}^{L} \frac{(q_k^\top \mu)^2}{\lambda_k}.
$$

In the PC basis, each component contributes its squared mean over its
variance. A component with a tiny $\lambda_k$ and a nonzero estimated mean
dominates, and that is where estimation error lives: $\hat\mu$ is noisy,
$1/\lambda_k$ amplifies it. Hence shrinkage.

**Shrinking the cross-section** (Kozak, Nagel & Santosh, 2020): a prior
that a component's premium is proportional to its variance gives the
ridge estimator

$$
\hat b = (\Sigma + \gamma I)^{-1} \hat\mu, \qquad
\hat b_k = \frac{\hat\mu_k}{\lambda_k + \gamma} \text{ in the PC basis},
$$

shrinking the small components hardest; an $L_1$ penalty added selects a
sparse few. $\gamma$ is chosen by cross-validation. Their finding: a handful
of the largest principal components carry almost all the pricing, out of
sample; the characteristics one by one don't.

## 5. A basis chosen for premia: RP-PCA

**Risk-premium PCA** (Lettau & Pelger, 2020) diagonalizes the second moment
with the mean overweighted,

$$
\tfrac1T X^\top X + \gamma\, \bar x \bar x^\top
\quad (\gamma = 0 \text{: PCA of the second moment;}\ \gamma \gg 0 \text{: means first}),
$$

finding directions that explain variance **and** have large means:
high-Sharpe factors plain PCA misses because they're quiet.

## 6. Conditional: instrumented PCA

The model above has fixed loadings. Stocks' exposures change as their
characteristics do. **IPCA** (Kelly, Pruitt & Su, 2019) makes each stock's
loading on $K$ latent factors a linear function of its characteristics:

$$
r_{i,t+1} = \alpha_{i,t} + \beta_{i,t}^\top f_{t+1} + \varepsilon_{i,t+1},
\qquad
\beta_{i,t} = \Gamma_\beta^\top z_{i,t}, \quad
\alpha_{i,t} = \Gamma_\alpha^\top z_{i,t},
$$

with $\Gamma_\beta \in \mathbb{R}^{L \times K}$, $K \ll L$. $\Gamma_\beta$ is
the change of basis: it maps the $L$-dimensional characteristic space down
to $K$ factors, and its rows say how much each characteristic contributes
to each factor's loading. The same model, managed: $x_{t+1}$'s dynamics are
spanned by $K$ directions.

**Estimation**, by alternating least squares (each step closed form),
with $\Gamma_\alpha = 0$ for the restricted model:

- Factors given $\Gamma$, a cross-sectional regression each month:
  $$
  \hat f_{t+1} = \left(\Gamma^\top Z_t^\top Z_t \Gamma\right)^{-1} \Gamma^\top Z_t^\top r_{t+1}.
  $$
- $\Gamma$ given the factors, a pooled regression:
  $$
  \operatorname{vec}(\hat\Gamma^\top) =
  \Big(\sum_t Z_t^\top Z_t \otimes \hat f_{t+1} \hat f_{t+1}^\top\Big)^{-1}
  \sum_t \big(Z_t \otimes \hat f_{t+1}^\top\big)^\top r_{t+1}.
  $$
- Normalize: $\Gamma^\top\Gamma = I_K$, the factors uncorrelated with
  variances descending (a rotation, so the fit is unchanged); repeat to
  convergence. Start from the first $K$ principal components of $x$.

**Which characteristics matter:** a characteristic $l$ is irrelevant when
row $l$ of $\Gamma_\beta$ is zero. The statistic
$W_l = \lVert \hat\gamma_{l} \rVert^2$ is compared with its distribution
under the null by a residual bootstrap (refit with row $l$ forced to
zero). The same test on $\Gamma_\alpha = 0$ asks whether characteristics
predict returns beyond their factor exposures (an anomaly unexplained).

**How well:** out of sample, on an expanding window (fit through month $t$,
judge month $t+1$),

$$
R^2_{\text{total}} = 1 - \frac{\sum_{i,t} (r_{i,t+1} - z_{i,t}^\top \hat\Gamma \hat f_{t+1})^2}{\sum_{i,t} r_{i,t+1}^2},
\qquad
R^2_{\text{pred}} = 1 - \frac{\sum_{i,t} (r_{i,t+1} - z_{i,t}^\top \hat\Gamma \hat\lambda_t)^2}{\sum_{i,t} r_{i,t+1}^2},
$$

where $\hat\lambda_t$ is the factors' mean through $t$: the first says how
much of returns the factors describe, the second how much they predict.
And the out-of-sample Sharpe of the tangency portfolio of the $\hat f$.
Kelly, Pruitt & Su find five or six factors beat the published
observable-factor models on both.

## 7. Company-specific factors

Tesla's deliveries are not a factor in the sense above: a factor is a
direction many stocks load on. One company's operating metric explains its
own return's residual $\varepsilon_{i,t+1}$, the part the common factors
leave. Three ways in, from particular to general:

1. **The company's own model.** Regress its residual return on the
   metric's **surprise**, not its level (prices anticipate the level):
   $$
   \varepsilon_{\text{TSLA},\,t} = a + c\, s_t + u_t, \qquad
   s_t = \frac{\text{deliveries}_t - \mathbb{E}_{t-1}[\text{deliveries}_t]}{\text{scale}},
   $$
   with the expectation from the company's own history (a seasonal trend)
   or a guidance figure where one is filed, and returns taken around the
   day the figure is released (Tesla's delivery letter, days before its
   10-Q). The residual, not the raw return, so the market, momentum, size
   (the common factors) are already out.
2. **Generalized to a characteristic** (Plato before Aristotle): "the
   surprise in a company's own operating metric, scaled" is defined for
   every company that reports one: Tesla's deliveries, Robinhood's
   transaction revenue, NVIDIA's data-center revenue, Cloudflare's
   customers. Ranked cross-sectionally, it is one more column of $Z_t$, and
   IPCA's test on its row of $\Gamma$ says whether operating surprises carry
   exposure or a premium in general.
3. **Exposure to another company's metric.** A supplier's or a rival's
   residual on Tesla's surprise (a cross-company loading): the related
   companies the news already finds (`mentions::related`) are where to
   look.

The data for all three is past the three statements: the schedules,
segment tables and operating metrics each filing carries, read by element
(`elemental.pl`, as Robinhood's revenue by source) or from the text where
they aren't tagged (Tesla's deliveries, `filed_vehicles_in_prose.rs`).

## 8. Caveats

- **Survivorship:** a universe of today's index members plus the delisted
  names one source kept overstates returns; a backtest says so.
- **Look-ahead:** a characteristic is known when its filing is accepted
  (`characteristics::known_at`), not at its period's end.
- **Data mining:** every characteristic tried is a test; the out-of-sample
  window, chosen before looking, is the only honest judge.

This is research into how returns are structured, not a signal to trade.

## References

- Kozak, S., Nagel, S. & Santosh, S. (2020). Shrinking the cross-section.
  *Journal of Financial Economics* 135(2).
- Lettau, M. & Pelger, M. (2020). Factors that fit the time series and
  cross-section of stock returns. *Review of Financial Studies* 33(5).
- Kelly, B., Pruitt, S. & Su, Y. (2019). Characteristics are covariances:
  a unified model of risk and return. *Journal of Financial Economics*
  134(3).
- Feng, G., Giglio, S. & Xiu, D. (2020). Taming the factor zoo. *Journal of
  Finance* 75(3).

## 9. A worked example: Apple's iPhone era

What the common factors leave of Apple's monthly return (`examples/singular.rs`:
French's five factors and momentum, exposures fitted on the 60 months before
each) is most of it: over 1981–2026 they explain 29% of its variance, its
alpha is +1.41% a month (t 3.0). Compounded by era:

| Era | Singular, a year | t |
|---|---|---|
| 1986–97 | −7% | 0.1 |
| 1997–2007, Jobs's return | +54% | 3.5 |
| 2007–2015, the iPhone | +25% | 2.5 |
| 2016–2026, Services | +6.5% | 1.3 |

A quarter's product-line revenue surprise (against the line's own trend)
explains none of the reaction to its release (`examples/product_lines.rs`:
the iPhone's t −0.02): the market prices consensus and guidance; a quarter is
noise around the trajectory. The trajectory, decomposed, FY2007 to FY2015
(log changes, which add):

$$
\ln\frac{MV_{15}}{MV_{07}} = \ln\frac{R_{15}}{R_{07}} + \ln\frac{m_{15}}{m_{07}} + \ln\frac{(P/E)_{15}}{(P/E)_{07}}:
\quad 1.58 = 2.25 + 0.47 - 1.14
$$

(market value $136B → $665B; revenue $24.6B → $233.7B; net margin 14.2% →
22.8%; P/E 39.1 → 12.4), the revenue term split by each line's share of the
$209B added: the iPhone $0.6B → $155.0B, 74%, +1.66 (more than the whole rise
in value); iPad +0.25; Services +0.17; Mac +0.16; other products +0.01. The
multiple fell while earnings grew fifteenfold: the singular return was the
fundamentals outrunning, year after year, a market that kept discounting
them.

Sources: FY2007 from the 10-K/A of January 2010 (restated for the change in
recognizing iPhone revenue), FY2008–2012 from the 10-Ks of 2010–2012,
FY2015 from the 10-K of 2017 and `aapl::breakdowns`; market value as the
close as traded on the fiscal year's last trading day times diluted shares.
FY2007's "Services" (music-related, software and services) and "other
products" (iPod, peripherals) are matched to FY2015's categories by hand.

## 10. What moves together, the factors out: software against the physical

`examples/residual_pca.rs` FRENCH-CACHE COMPANY-TICKERS: every compiled
ticker the SEC lists as a company (no fund by its name: a list to start
from, not a definition) with all 60 months (October 2021 – September 2026,
569); each month's residual from its exposures to French's six factors
fitted on the 36 months before (conditional, no hindsight), standardized;
the principal components of those residuals, the returns choosing the
groups (names given after, only to read them). The first five carry 28% of
the residual variance.

- **Component 1 (8.5%), the largest**: semiconductors and the hyperscalers
  together (AMD, ON, Amazon, Alphabet, Qualcomm, HPE, Broadcom, Micron,
  NXP) against defensives (Republic Services, Stryker, Ecolab, Abbott,
  utilities). Its top 30 less its bottom 30, residual, by year: 2024 −11%,
  2025 +17%, 2026 (to September) +48%.
- **Component 4 (4.4%)**: physical technology (Caterpillar, Teradyne,
  Dover, Amphenol, Parker, TE Connectivity, Vertiv, Corning, Coherent,
  Eaton) against software and IT services (Atlassian, Accenture, F5,
  Infosys, Microsoft, Cognizant, ServiceNow, ADP): 2021 +4%, 2022 +26%,
  2023 +7%, 2024 +20%, 2025 +20%, 2026 −19%; about +73% over 2022–2025.
  Microsoft falls with software and services, not with Amazon and
  Alphabet.

The rest are rates (banks against utilities), energy, and commodities.
Caveats: survivors dominate the universe, the name rule for funds is
crude, and a year's spread is noisy. (A first run over the whole window,
ETFs in, found the same two directions, smaller and noisier.)

## 11. The singular part of the chipmakers

`examples/singular.rs` (§9's method) on NVIDIA, Micron, AMD and Broadcom,
eras chosen by their stories, not found by the data:

| Company | Era | Singular, a year | t |
|---|---|---|---|
| NVIDIA (alpha +3.17% a month, t 4.0) | 2006–2015, CUDA's first decade | −0.1% | 0.6 |
| | 2016–2022, deep learning and the data center | +48% | 3.1 |
| | 2023–2026, generative AI | +52% | 2.8 |
| Micron | 1995–2015 | +3% | 1.5 |
| | 2016–2022 | +11% | 1.2 |
| | 2023–2026, high-bandwidth memory | +100% | 2.7 |
| AMD | 1995–2014 | −13% | 0.3 |
| | 2014–2022, from Lisa Su's appointment | +20% | 1.7 |
| | 2023–2026 | +37% | 1.6 |
| Broadcom | 2016–2022 | +15% | 1.9 |
| | 2023–2026 | +40% | 2.0 |

NVIDIA's platform earned nothing singular for its first decade: the art was
invisible from outside until demand found it. Micron's is the commodity's:
ordinary for twenty years, then, its capacity scarce against AI's demand, a
rent (in Ricardo's sense) for as long as the scarcity lasts.

NVIDIA's market value decomposed, fiscal 2016 to fiscal 2026
(`examples/nvda_platforms.rs`): $15.9B → $4,560B, ln +5.66 = revenue +3.76
($5.0B → $215.9B) + net margin +1.51 (12.3% → 55.6%) + P/E +0.39 (25.8 →
38.0). Data Center was 91.7% of the revenue added ($0.3B → $193.7B), its
term +3.45; Gaming +0.24; the rest +0.08. Unlike Apple's iPhone decade, the
multiple rose: the market came to believe, though the fundamentals did most
of it; and the margin, which a commodity's competition would erode,
quadrupled. Market value: the close as traded on the fiscal year's last
trading day times the shares its 10-K's cover gives (541.6 million in 2016,
before the splits of 2021 and 2024; 24.3 billion in 2026).
