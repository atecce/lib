# Portfolio theory, from Markowitz to the pair trade

2026-12-07

Companies: GOOGL, MSFT, META, AMZN, DDOG, NET, CRWD, OKTA, CRM, NOW, WDAY, ADBE, INTU

How assets combine: why the whole has less risk than its parts, how far that goes, what the covariance matrix says and can't, and what follows for funds of funds and for trades that are long one basket and short another. The Sharpe ratio's own report covers the ratio. This one covers the matrix behind it.

## The literature

**Before 1952,** investors were told to diversify without being told by how much. Shakespeare's Antonio puts it this way: "My ventures are not in one bottom trusted, / Nor to one place". Keynes put the opposite case in 1934: a few holdings, known well.

**Markowitz** ("Portfolio Selection", Journal of Finance, 1952) made it arithmetic:
- an investor cares about a portfolio's mean return and its variance;
- the variance depends on every pair's covariance, not just on each asset's own risk;
- among all portfolios, the efficient ones have the least variance for each mean.

In the same year, Roy's "Safety First" (Econometrica, 1952) chose the portfolio least likely to fall below a floor, and arrived at much the same frontier.

**Tobin** ("Liquidity Preference as Behavior Towards Risk", 1958) added a riskless asset and found the separation theorem. Every investor should hold the same risky portfolio, the one with the steepest line from cash, mixed with cash or borrowing to taste. How much risk is a separate decision from which risky assets to hold.

**The capital asset pricing model** (Sharpe 1964; Lintner 1965; Mossin 1966; Treynor's unpublished 1962 manuscript) followed: if everyone holds the same risky portfolio, it must be the market.
- An asset is priced by its beta, its covariance with the market over the market's variance, and nothing else.
- Its own risk, the part diversification removes, earns nothing.
- Jensen's alpha (1968) measured managers against it, and most fell short.
- Roll's critique (1977) noted that the true market portfolio, all wealth, can't be observed, so the model can't be tested.

**More than one factor.**
- Ross's arbitrage pricing theory (1976) let returns depend on several factors, each with a price.
- Fama and French (1993) named three: the market, size and value. They added profitability and investment in 2015, and Carhart (1997) added momentum.
- This is what the fund page's tilts are. Size, value and profitability are factor exposures, read from what a fund holds.

**The trouble with the inputs.** Markowitz's optimizer takes the means and the covariance as known, but they are estimated, and the means badly (see the Sharpe ratio's standard error).
- Michaud ("The Markowitz Optimization Enigma", 1989) called optimizers "error maximizers". They put the most weight where the estimates are most wrong in the investor's favour.
- Jobson and Korkie (1981) showed the estimated frontier's Sharpe ratio is badly biased upward.
- DeMiguel, Garlappi and Uppal ("Optimal Versus Naive Diversification", 2009) found that none of fourteen optimized portfolios reliably beat simply holding the N assets equally, out of sample. The estimation error eats the gain unless the history is centuries long.

**The responses:**
- **Black and Litterman (1992)** start from the market's own weights, which imply the means that make it optimal, and tilt them only as far as the investor's views are confident.
- **Ledoit and Wolf (2004)** shrink the sample covariance towards a simple target, such as a constant correlation, trading a little bias for much less noise.
- **Risk parity** (Qian, 2005; Bridgewater's All Weather; Maillard, Roncalli and Teïletche, 2010, for equal risk contributions) ignores the means altogether. It weights each asset so that it carries the same share of the risk, which needs only the covariance, the better-measured input.

**How many holdings.**
- Evans and Archer (1968) found that ten stocks chosen at random got most of the way to the market's risk.
- Statman ("How Many Stocks Make a Diversified Portfolio?", 1987) said thirty to forty, once the cost of not diversifying was counted.
- Past that, each holding adds almost nothing, because what is left is the risk they all share.

**Why people over-diversify anyway.**
- Benartzi and Thaler ("Naive Diversification Strategies in Defined Contribution Saving Plans", American Economic Review, 2001) found that people offered n funds tend to split their money evenly across all n: the 1/n heuristic. Their allocation then follows the menu rather than their goals. More funds on the menu, more of them held.
- Holding many funds that each hold the same large companies is diversification in name. Peter Lynch called it "diworsification".

**Pairs and baskets.**
- Gatev, Goetzmann and Rouwenhorst ("Pairs Trading", Review of Financial Studies, 2006) matched stocks whose prices had moved together. They went long the one that fell behind and short the one that ran ahead, and earned excess returns from 1962 to 2002 that shrank as the trade became known.
- Engle and Granger's cointegration (1987) is the stricter test. It asks whether a combination of the two prices is stationary, so the spread reliably comes back, not just whether their returns are correlated.
- Avellaneda and Lee ("Statistical Arbitrage in the US Equities Market", 2010) traded each stock's residual from its sector ETF or principal components.
- Grinold and Kahn's fundamental law of active management (1989, 2000) explains the appeal: an information ratio is roughly the skill of each bet times the square root of how many independent bets there are. Many independent pairs, each slightly right, add up.

## The mathematics

**A portfolio.** Take weights w over assets with mean returns μ and covariance matrix Σ. Then

**return = wᵀμ, variance = wᵀΣw = Σ_i Σ_j w_i w_j σ_ij**

Each asset's share of the risk is w_i (Σw)_i / √(wᵀΣw), and these shares add up to the volatility.

**The efficient portfolios.**
- The least-variance portfolio has weights proportional to Σ⁻¹1.
- The tangency portfolio, with the steepest line from cash, has weights proportional to Σ⁻¹(μ − r_f).
- Both invert Σ. When some assets are highly correlated, Σ is nearly singular, its inverse is enormous, and small errors in μ become huge long and short positions. That is Michaud's enigma, in one line.

**The limit of diversification.** Take n assets, each with variance σ², every pair correlated at ρ, held equally. Then

**σ_p² = σ² (ρ + (1 − ρ)/n)**

As n grows, the floor is ρσ²: the more alike the assets, the sooner adding more stops helping.

**The effective number of bets.** The covariance's eigenvalues λ_k count independent sources of risk. The effective number, (Σλ_k)² / Σλ_k², is n when the assets are uncorrelated, and 1 when they all move as one. Five hundred stocks that mostly move with the market are a handful of bets.

**Long one, short another.** Go long L and short h of S, with volatilities σ_L and σ_S and correlation ρ:

**var(L − hS) = σ_L² − 2hρσ_Lσ_S + h²σ_S²**

The variance is least at

**h* = ρ σ_L / σ_S = cov(L, S) / var(S)**

That is the regression of L on S, and the hedge ratio below. What is left is

**σ_L √(1 − ρ²)**

So the hedge removes only what the two share. At ρ = 0.68, the correlation of the AI basket and the seat-sellers' basket below, the hedged position keeps 73% of the long side's volatility. A pair is close to riskless only when ρ is close to 1. Two baskets that are a little alike make a position that is mostly the difference between them.

**Two hedges, two meanings.**
- **A dollar short for each dollar long** is roughly neutral to the market when both sides have similar betas. Its risk is the difference between the two sides.
- **The least-variance hedge** h* shorts less when the long side is calmer than the short side. It has less variance, but it can leave market exposure: the AI basket below, hedged at 0.57, still has a beta of 0.45 to the S&P 500.

Comparing the two hedges' Sharpe ratios mixes the trade's own return with the market's.

## A case: AI against the seat-sellers

These are daily total returns from October 2019, when the infrastructure names had all listed, to November 2026: 1,800 trading days. The short basket is the five sellers of seats and workflows that the "One developer and Claude" thesis sees losing work to AI agents: Salesforce, ServiceNow, Workday, Adobe and Intuit. The long basket is tried two ways:
- what the models are made and held by: Alphabet, Microsoft, Meta and Amazon;
- what agents run on: Datadog, Cloudflare, CrowdStrike and Okta.

Anthropic itself has three weeks of prices, too few for a covariance. Its standard error would be wider than any conclusion.

| | Makers and holders against seats | Infrastructure against seats |
| --- | --- | --- |
| Average correlation, the long basket's names | 0.60 | 0.59 |
| The seat-sellers' names | 0.66 | 0.66 |
| The two baskets, as wholes | 0.68 | 0.68 |
| Long basket, % a year (volatility) | 24.9 (29.4) | 45.2 (50.0) |
| Seat-sellers, % a year (volatility) | 10.8 (34.9) | 10.3 (34.9) |
| Least-variance hedge ratio | 0.57 | 0.97 |
| A dollar short each dollar long: % a year | 14.2 | 34.9 |
| Its volatility | 26.3% | 36.9% |
| Its Sharpe | 0.54 | 0.95 |
| Its worst fall | 35% | 47% |
| Its beta to the S&P 500 | −0.03 | −0.03 |
| Hedged at the ratio: Sharpe (beta) | 0.87 (0.46) | 0.96 (0.00) |

By calendar year, a dollar short for each dollar long, equally weighted, in %:

| | 2020 | 2021 | 2022 | 2023 | 2024 | 2025 | 2026 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Makers and holders against seats | −11.3 | 4.1 | −12.5 | 6.7 | 24.9 | 43.0 | 35.1 |
| Infrastructure against seats | 108.6 | 7.1 | −25.2 | 5.2 | 9.5 | 55.1 | 153.8 |

A year ahead, 10,000 paths, the market-neutral version (a dollar short for each dollar long, equal weights), in %:

| | Drawn | 5th percentile | Median | 95th | Chance of a loss |
| --- | --- | --- | --- | --- | --- |
| Makers and holders against seats | covariance, past drift | −27.7 | 11.2 | 71.0 | 34% |
| | covariance, no drift | −37.3 | −3.4 | 48.5 | 55% |
| | its own history, monthly blocks | −26.2 | 9.2 | 63.1 | 35% |

**What it says.**
- **The trade is mostly the gap between the baskets.** The two baskets correlate at 0.68, so a market-neutral position keeps about three quarters of one side's volatility: 26% a year for the makers and holders, 37% for infrastructure. Those are a single stock's risks, not a hedge's.
- **Most of the return is recent.** Against the seat-sellers, the makers and holders lost in 2020 and 2022. Nearly all their gain came in 2024–2026, the thesis's own years. Infrastructure's came in two bursts, 2020 and 2026, with a 25% loss between them.
- **The years are too few to tell skill from a story.** Seven years of a Sharpe near 0.5–1.0 has a standard error near 0.4.
- **Without the past drift, the trade is a coin toss with a cost.** The "no drift" row assumes nothing about direction and shows only the risk: a 5% chance of losing more than a third in a year. A thesis is what supplies the drift, and the history above is the best evidence for it so far. But it is the same evidence the market has already priced.

As in the other reports on Anthropic: this was written by Claude, Anthropic's model, and it recommends neither direction.

## Sources

- Harry Markowitz, "Portfolio Selection", Journal of Finance, 1952; A. D. Roy, "Safety First and the Holding of Assets", Econometrica, 1952.
- James Tobin, "Liquidity Preference as Behavior Towards Risk", Review of Economic Studies, 1958.
- William Sharpe, "Capital Asset Prices", Journal of Finance, 1964; John Lintner, 1965; Jan Mossin, 1966; Michael Jensen, "The Performance of Mutual Funds", Journal of Finance, 1968; Richard Roll, "A Critique of the Asset Pricing Theory's Tests", Journal of Financial Economics, 1977.
- Stephen Ross, "The Arbitrage Theory of Capital Asset Pricing", Journal of Economic Theory, 1976; Eugene Fama and Kenneth French, 1993 and 2015; Mark Carhart, 1997.
- Richard Michaud, "The Markowitz Optimization Enigma", Financial Analysts Journal, 1989; J. D. Jobson and Bob Korkie, 1981; Victor DeMiguel, Lorenzo Garlappi and Raman Uppal, "Optimal Versus Naive Diversification", Review of Financial Studies, 2009.
- Fischer Black and Robert Litterman, "Global Portfolio Optimization", Financial Analysts Journal, 1992; Olivier Ledoit and Michael Wolf, "Honey, I Shrunk the Sample Covariance Matrix", Journal of Portfolio Management, 2004; Sébastien Maillard, Thierry Roncalli and Jérôme Teïletche, "The Properties of Equally Weighted Risk Contribution Portfolios", Journal of Portfolio Management, 2010.
- John Evans and Stephen Archer, "Diversification and the Reduction of Dispersion", Journal of Finance, 1968; Meir Statman, "How Many Stocks Make a Diversified Portfolio?", Journal of Financial and Quantitative Analysis, 1987; Shlomo Benartzi and Richard Thaler, "Naive Diversification Strategies in Defined Contribution Saving Plans", American Economic Review, 2001.
- Evan Gatev, William Goetzmann and K. Geert Rouwenhorst, "Pairs Trading", Review of Financial Studies, 2006; Robert Engle and Clive Granger, "Co-Integration and Error Correction", Econometrica, 1987; Marco Avellaneda and Jeong-Hyun Lee, "Statistical Arbitrage in the US Equities Market", Quantitative Finance, 2010; Richard Grinold and Ronald Kahn, *Active Portfolio Management*, 2000.
- Prices: this repository's store (daily adjusted closes; SPY's month-ends from Stooq), to 2026-11-30.
