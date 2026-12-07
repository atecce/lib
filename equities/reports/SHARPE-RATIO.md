# The Sharpe ratio, worked through

2026-12-07

One number for return against risk: what an investment earned over cash, per unit of how much it swung. This report covers what the number means, how it is computed here, what it can and cannot tell you, and why a portfolio's Sharpe matters more than any one fund's. The figures are monthly total returns (Stooq), ten years to November 2026 unless a window is named, with T-bills (SHV) as cash.

## The definition

**S = (R − R_f) / σ**

- **R:** the investment's mean return a year.
- **R_f:** the risk-free return a year, here T-bills, which paid 2.4% a year over the ten years.
- **σ:** the volatility, the standard deviation of its returns a year.

From monthly returns, the mean is multiplied by 12 and the volatility by √12. Variance grows with time while the standard deviation grows with its square root, so a monthly Sharpe times √12 is the yearly one. That holds only if one month's return says nothing about the next. Returns that are smoothed, such as the appraised values of private funds or real estate, have little month-to-month noise, so their Sharpe comes out too high.

| Fund | Return % | Volatility % | Sharpe |
| --- | --- | --- | --- |
| SPY (S&P 500) | 14.8 | 15.4 | 0.81 |
| XLV (health care) | 12.6 | 14.6 | 0.70 |
| GLD (gold) | 12.2 | 15.5 | 0.63 |
| EFA (developed markets outside the US) | 9.8 | 14.9 | 0.50 |
| KBWB (banks) | 12.5 | 26.1 | 0.39 |
| XLE (energy) | 13.8 | 30.5 | 0.37 |
| TLT (long Treasuries) | −0.2 | 13.4 | −0.19 |
| ZROZ (zero-coupon Treasuries) | −1.3 | 20.3 | −0.18 |

## The slope from cash

Draw return against volatility. Cash sits at (0, R_f), and every mix of cash and one investment lies on the straight line from cash to it. The Sharpe ratio is that line's slope. So:

- **Mixing with cash, or borrowing, doesn't change it.** Half SPY and half T-bills has half SPY's excess return and half its volatility, so it has the same Sharpe. The same is true of borrowing to hold SPY one and a half times over.
- **That is why it compares investments of different risk.** XLE returned nearly as much as SPY, at twice the volatility. Held at half the size, alongside cash, XLE would have earned only about 8% a year at SPY's volatility. SPY's line is steeper.
- **A worked case.** Over the three years to November 2026, JEPI (S&P 500 with calls sold) returned 9.5% at 7.6% volatility, a Sharpe of 0.67. Half SPY and half T-bills returned 11.4% at 6.0%, the same 1.17 as SPY. The simple mix beat the fund on both counts (see the covered-calls report).

## The mean that goes in

The Sharpe ratio takes the arithmetic mean: the average month, times 12. What a holder actually compounds is the geometric mean, which is lower by about half the variance:

**geometric ≈ arithmetic − σ² / 2**

At 15% volatility the two differ by 1.1 points a year; at 30%, by 4.5. XLE's 13.8% arithmetic return compounded at about 9%. The app's fund page shows the arithmetic mean, the one the Sharpe ratio uses. The covered-calls report's tables compound.

## How sure the number is

A Sharpe ratio measured over T years has a standard error of about

**SE ≈ √((1 + S² / 2) / T)**

(Lo, 2002, for returns independent from month to month.)

| Measured over | Sharpe | Standard error | Roughly 95% between |
| --- | --- | --- | --- |
| 3 years | 1.17 (SPY to 2026) | 0.75 | −0.3 and 2.6 |
| 10 years | 0.81 (SPY) | 0.36 | 0.1 and 1.5 |
| 30 years | 0.5 | 0.19 | 0.1 and 0.9 |

Three years cannot tell 0.67 from 1.17, and ten years can barely tell 0.4 from 0.8. Pinning one Sharpe ratio down to within 0.3 at two standard errors takes about fifty years. That is the arithmetic behind the disclaimer that past returns don't imply future results: a short record is mostly noise around a true Sharpe no one knows, and the best records are partly luck, so the true figure is likely lower than theirs. The volatility is measured far better than the mean, because every month says something about the spread and only a little about the average.

## The portfolio's Sharpe, not the fund's

Held together, funds have a volatility of

**σ_p² = Σ_i Σ_j w_i w_j σ_i σ_j ρ_ij**

with weights w, volatilities σ and correlations ρ. Each fund's share of the whole's risk is its weight times its covariance with the portfolio, over the portfolio's volatility. These shares add up to the volatility (lib's backtest::portfolio computes them).

### How far diversification goes

For n funds of equal weight, each with volatility σ and every pair correlated at ρ:

**σ_p = σ √(ρ + (1 − ρ) / n)**

As n grows, the second term vanishes and the floor is σ√ρ.

| Average correlation | 5 funds | 10 funds | 87 funds | Floor |
| --- | --- | --- | --- | --- |
| 0.3 | 0.66 | 0.61 | 0.55 | 0.55 |
| 0.53 | 0.79 | 0.76 | 0.73 | 0.73 |
| 0.8 | 0.92 | 0.91 | 0.90 | 0.89 |

The cells are the portfolio's volatility as a share of one fund's. Among US stock funds, correlated about 0.5 to 0.8, ten funds get nearly everything diversification can give, and the next seventy add almost nothing. Lowering the correlation is what moves the floor: different assets, not more funds of the same kind.

### When adding something helps

A small amount of fund i raises a portfolio's Sharpe S_p exactly when

**S_i > ρ_i,p × S_p**

where ρ_i,p is the fund's correlation with the portfolio. A fund doesn't need a higher Sharpe than the portfolio to improve it, only a higher Sharpe than its correlation times the portfolio's. Against SPY over the ten years (S_p = 0.81):

| Fund | Its Sharpe | Correlation with SPY | Threshold (ρ × 0.81) | Helped? |
| --- | --- | --- | --- | --- |
| GLD | 0.63 | 0.16 | 0.13 | yes, by far |
| XLV | 0.70 | 0.67 | 0.54 | yes |
| XLE | 0.37 | 0.53 | 0.43 | no |
| KBWB | 0.39 | 0.71 | 0.58 | no |
| EFA | 0.50 | 0.83 | 0.67 | no |
| ZROZ | −0.18 | 0.18 | 0.15 | no |

The last column is backward-looking, so it inherits every error above. Long Treasuries' ten years include 2022's rate shock. In the decades before, their low correlation and positive Sharpe made them the clearest case of "yes". Gold's low correlation is steadier over time than its Sharpe ratio is.

The best mix of all is the one where every fund's Sharpe equals its correlation with the whole times the whole's. That is the tangency portfolio: the steepest line from cash. Its inputs are the means, which are the least certain numbers here. Optimizers that chase them put large weights on whatever happened to do well, so in practice weights are kept near equal, or near market weights, and only nudged.

## What it leaves out

- **The shape of the losses.** Volatility counts a 10% gain and a 10% loss the same. A strategy that sells options earns a steady premium and now and then loses a lot (negative skew). Its Sharpe looks better than its risk until the bad month comes. The Sortino ratio divides by the downside's volatility alone, and maximum drawdown measures the worst fall from a peak.
- **Months that run together.** Smoothed prices and momentum both understate yearly volatility when it is taken from monthly figures.
- **Who holds it.** A single fund's Sharpe matters only if it is held alone. Held among others, the test above is the one that counts.
- **Leverage costs.** The slope argument assumes borrowing at the T-bill rate. Individuals borrow at more than that, so for them the line bends down past 100%.

## Sources

- William Sharpe, "Mutual Fund Performance", Journal of Business, 1966, and "The Sharpe Ratio", Journal of Portfolio Management, 1994.
- Andrew Lo, "The Statistics of Sharpe Ratios", Financial Analysts Journal, 2002.
- Harry Markowitz, "Portfolio Selection", Journal of Finance, 1952.
