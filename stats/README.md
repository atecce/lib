# stats

Statistics with nothing about finance in it: values by day (`Series`), and
least squares (`regression::least_squares`). `equities`, `valuation` and
`backtest` build on it; econometrics and machine learning would, as crates
of their own.

## Least squares, by hand

The regressions here (factor regressions, the fitted valuation models) all
solve one problem: given n observations, each a row of k regressors x_i
(a 1 among them for an intercept) and an outcome y_i, find the
coefficients β that make the fitted values x_i·β closest to the outcomes,
closest meaning the smallest sum of squared misses.

### One regressor, with calculus

Start with a line, y ≈ a + b x. The sum of squared residuals is

    S(a, b) = Σ_i (y_i − a − b x_i)²

S is a smooth bowl in (a, b), so its minimum is where both partial
derivatives are zero (the first-order conditions; Calc I, twice):

    ∂S/∂a = −2 Σ_i (y_i − a − b x_i)      = 0
    ∂S/∂b = −2 Σ_i x_i (y_i − a − b x_i)  = 0

The first says the residuals sum to zero, so a = ȳ − b x̄ (the line goes
through the means). Put that in the second and solve for b:

    b = Σ_i (x_i − x̄)(y_i − ȳ) / Σ_i (x_i − x̄)²  =  Cov(x, y) / Var(x)

The closed form: the slope is the covariance over the variance.

### Many regressors, in matrices

Stack the rows into X (n × k) and the outcomes into y (n × 1). Then

    S(β) = (y − Xβ)'(y − Xβ) = y'y − 2β'X'y + β'X'Xβ

and its gradient, by the same rules as above applied to each coefficient
(d/dβ of β'a is a; of β'Aβ, for symmetric A, is 2Aβ):

    ∇S(β) = −2X'y + 2X'Xβ = −2X'(y − Xβ)

Setting it to zero gives the **normal equations**,

    X'X β = X'y

so, when X'X can be inverted (no regressor a combination of the others),

    β̂ = (X'X)⁻¹ X'y

That's the minimum, not a maximum or a saddle: the second derivative is
2X'X, and z'X'Xz = ‖Xz‖² ≥ 0 for any z, so S is convex. With k = 2 and a
column of ones, writing out X'X and X'y and inverting the 2 × 2 by hand
gives back a and b above.

"Normal" because the residual y − Xβ̂ is orthogonal (normal) to every
column of X: X'(y − Xβ̂) = 0 is the same equation. Geometrically, Xβ̂ is
the projection of y onto the space X's columns span.

### Ridge

With a penalty on the coefficients' size, S_λ(β) = ‖y − Xβ‖² + λ‖β‖², the
gradient gains 2λβ and the solution becomes

    β̂ = (X'X + λI)⁻¹ X'y

λI keeps the matrix invertible when a column is missing from a sample (an
industry no company in a fold belongs to): the valuation models use a tiny
λ, 10⁻⁶, for exactly that, not to shrink the estimates.

### How sure: standard errors and t-statistics

If y = Xβ + ε with errors of mean zero and common variance σ²,
uncorrelated, then β̂ − β = (X'X)⁻¹X'ε, and its variance is

    Var(β̂) = (X'X)⁻¹ X' (σ²I) X (X'X)⁻¹ = σ² (X'X)⁻¹

σ² is estimated from the residuals, dividing by the degrees of freedom
left after fitting k coefficients:

    s² = Σ_i (y_i − x_i·β̂)² / (n − k)

and each coefficient's t-statistic is β̂_j / sqrt(s² [(X'X)⁻¹]_jj): how
many standard errors it is from zero. Above about 2 in size, it's unlikely
to be zero by chance (with normal errors, 5%).

### What the code does

`least_squares(x, y, λ)` builds X'X (+ λI) and X'y and inverts X'X by
Gauss-Jordan elimination with partial pivoting: [X'X | I] row-reduced to
[I | (X'X)⁻¹], each pivot the largest entry left in its column. It is the
closed form above, computed: the inverse is needed anyway for the
t-statistics. For the few dozen columns here that's exact enough (the
valuation models agree with an independent solve to 10⁻⁷, relative).
Inverting X'X squares the problem's condition number, so for nearly
collinear regressors a QR decomposition of X itself is the more accurate
route; a linear algebra library (`faer`, `nalgebra`) would be the place
for it if that's ever needed.

Reference: Simon and Blume, *Mathematics for Economists* (1994): the
first- and second-order conditions (ch. 17), quadratic forms and their
definiteness (ch. 16), and least squares (ch. 17's applications).
