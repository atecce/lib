# stats

Statistics with nothing about finance in it: values by day (`Series`),
least squares (`regression::least_squares`), correlation and variance
inflation (`correlation`), and the spurious correlation of indices
(`ratios`, Pearson 1897, with his paper's figures reproduced from
`data/`). `equities`, `valuation` and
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

## Spurious correlation of indices: Pearson (1897)

Two ratios sharing a denominator correlate even when the three variables
in them are uncorrelated: the denominator's own variation moves both
together. Karl Pearson named it in "Mathematical Contributions to the
Theory of Evolution.—On a Form of Spurious Correlation which may arise
when Indices are used in the Measurement of Organs", *Proc. Roy. Soc.
London* 60 (1896–97), 489–498 (received December 29, 1896, read February
18, 1897). The paper comes first here, as printed; our own derivation and
tests follow, marked as ours.

### The paper, as printed

The copy: the Royal Society's, scanned by JSTOR (Early Journal Content),
from the Internet Archive, archived by sha256 (`data/documents.tsv`,
`pearson-1897`). The scan has no text layer, so every figure used is
transcribed by hand, with its page and printed line, in
`data/pearson_1897.tsv`; the `canon` tests check each value against its
quote and recompute it from his printed inputs.

He calls a ratio of two measurements an *index* (p. 489). Notation (pp.
491–492): m the means, σ the standard deviations (not probable errors),
v = σ/m the coefficients of variation, r the correlations of the absolute
sizes x1…x4, i, Σ (and, in the examples, V = Σ/i) the mean, standard
deviation and variation of an index. He neglects "quantities of the third
order in ε/m" (p. 492). His results, in `ratios`:

    (i)   i13 = (m1/m3)(1 + v3² − r13 v1 v3)                 index_mean
    (iii) Σ13 = i13 √(v1² + v3² − 2 r13 v1 v3)               index_variation (÷ i13)
    (iv)  ρ = (r12 v1 v2 − r14 v1 v4 − r23 v2 v3 + r34 v3 v4)
              / (√(v1² + v3² − 2 r13 v1 v3) √(v2² + v4² − 2 r24 v2 v4))
                                                              pearson_1897_iv
    (v)   (iv) with x4 = x3: the indices x1/x3 and x2/x3      pearson_1897
    (vi)  ρ0 = v3² / (√(v1² + v3²) √(v2² + v3²)),  r's all 0

"This is the measure of the spurious correlation. For the special case in
which the coefficients of variation are all the same, ρ0 = 0·5" (pp.
493–494). He also deduces correlations from variations,
r13 = (v1² + v3² − V13²)/(2 v1 v3), which is (iii) solved for r
(`correlation_from_variations`), and ρ itself the same way from the
indices' V's (p. 495).

His examples, printed against ours from his own printed inputs (the
`canon` tests; v's in percent as he prints them):

| | printed | recomputed | |
|---|---|---|---|
| Skulls (Ranke, 100 Altbayerisch ♂), p. 495 | | | |
| v1, v2, v3 = 100σ/m | 3·8871, 3·4954, 3·2363 | 3.8870, 3.4954, 3.2363 | v1 one unit off in the 4th place |
| Σ13, Σ23, Σ21 = i V | 3·5794, 3·6305, 4·1752 | 3.5794, 3.6305, 4.1752 | agree |
| r13 from V13 | 0·2849 | 0.2849 | printed denominator 2v2v3; 2v1v3 gives 0.2849, 2v2v3 0.3168 |
| r23 from V23 | −0·0543 | −0.0543 | agrees |
| r21 from V21 | 0·1243 | 0.1979 | differs |
| ρ from the V's | 0·4857 | 0.4857 | agrees |
| ρ by (v), his r's | 0·4857 | 0.4380 | differs; with r21 = 0.1979, 0.4857 |
| ρ0 by (vi) | 0·4008 | 0.4347 | differs |
| i13 by (i) | 83·41 (measured) | 83.38 | first order |
| Aino ♂ (Koganei), p. 496 | | | |
| ρ from the V's | 0·5644 | 0.5644 | agrees |
| ρ by (v), his v's and r's | 0·5644 | 0.5630 | near; he says why (below) |
| ρ0 by (vi) | 0·4557 | 0.4613 | differs |
| Aino ♀, p. 497 | | | |
| ρ from the V's | 0·6006 | 0.6006 | agrees |
| ρ by (v), his v's and r's | 0·6006 | 0.6212 | near |
| ρ0 by (vi) | 0·3904 | 0.4333 | differs |

What the differences are, as far as the paper shows. His ρ's are
reproduced exactly from his index V's. For the skulls, (v) with his
printed r21 doesn't give his ρ, but with the r21 his own V21 implies it
does, to the fourth place: his ρ is consistent with his V21, not with the
r21 printed beside it. For the Aino bones he warns that the indices and
the lengths don't come from the same skeletons: "it was not always
possible to use the same skeleton for femur and humerus as for tibia and
humerus" (p. 496, note), so (v) from the lengths' constants only comes
near. His three ρ0's are each below what (vi) gives from his printed v's
(by 0.034, 0.006 and 0.043), and the paper doesn't show the arithmetic;
we record the difference and leave it unexplained. Smaller things: the
female humerus's v is printed v5, and Example (d)'s heading names
"femur/humerus and femur/tibia" while the text computes F/H with T/H.
Each is a note on its row of the table; no figure is changed.

### Ours: the derivation again, by the delta method

Take positive variables x1, x2, x3 with means μ_i, standard deviations
σ_i, coefficients of variation v_i = σ_i / μ_i, and correlations r_ij.
Write each as its mean times a relative deviation:

    x_i = μ_i (1 + δ_i),   E δ_i = 0,   Var δ_i = v_i²,
    Cov(δ_i, δ_j) = r_ij v_i v_j

The logarithm, expanded to first order around δ = 0 (Taylor:
ln(1 + δ) = δ − δ²/2 + …), is

    ln x_i ≈ ln μ_i + δ_i

so a ratio, whose log is a difference of logs, is to first order

    ln(x1/x3) ≈ ln(μ1/μ3) + δ1 − δ3,   x1/x3 ≈ (μ1/μ3)(1 + δ1 − δ3)

The ratio is a constant times (1 + δ1 − δ3), and correlation ignores
constants (scale and shift), so to first order

    corr(x1/x3, x2/x3) ≈ corr(δ1 − δ3, δ2 − δ3)

What's left is the covariance and variances of sums, Cov(a − c, b − c) =
Cov(a, b) − Cov(a, c) − Cov(c, b) + Var c.

### A shared denominator: x1/x3 with x2/x3

    Cov(δ1 − δ3, δ2 − δ3) = r12 v1 v2 − r13 v1 v3 − r23 v2 v3 + v3²
    Var(δ1 − δ3)          = v1² + v3² − 2 r13 v1 v3
    Var(δ2 − δ3)          = v2² + v3² − 2 r23 v2 v3

so

                         r12 v1 v2 − r13 v1 v3 − r23 v2 v3 + v3²
    corr ≈ ─────────────────────────────────────────────────────────────
           √((v1² + v3² − 2 r13 v1 v3)(v2² + v3² − 2 r23 v2 v3))

Pearson's (v). With x1, x2, x3 uncorrelated (every r_ij = 0) only the
denominator's variance survives in the covariance:

    corr ≈ v3² / √((v1² + v3²)(v2² + v3²))

which is ½ when v1 = v2 = v3 (v² / √(2v² · 2v²) = v² / 2v²): ratios of
three unrelated quantities, correlated one half, by construction alone.
The larger the denominator's variation relative to the numerators', the
closer to 1.

### Ours: a shared middle, x1/x2 with x2/x3

The paper doesn't work this case; (iv) covers it. Now x2 is the first ratio's denominator and the second's numerator. The
same steps:

    x1/x2 ≈ (μ1/μ2)(1 + δ1 − δ2),   x2/x3 ≈ (μ2/μ3)(1 + δ2 − δ3)

    Cov(δ1 − δ2, δ2 − δ3) = r12 v1 v2 − r13 v1 v3 − v2² + r23 v2 v3
    Var(δ1 − δ2)          = v1² + v2² − 2 r12 v1 v2
    Var(δ2 − δ3)          = v2² + v3² − 2 r23 v2 v3

and with the x's uncorrelated

    corr ≈ −v2² / √((v1² + v2²)(v2² + v3²))

negative by construction: when x2 is high, the first ratio is low and the
second high. (It is (iv) with x1, x2 the numerators and x2, x3 the
denominators, r between x2 and itself 1; that's how the code computes it.)
This is the case to watch when one quantity deflates one measure and
scales up another: the two measures will look negatively related however
unrelated the other two quantities are.

### Ours: first order, so for small variation

Every step dropped terms of second order in δ (δ²/2 in the log, the
product terms in a ratio's expansion), so the formulas are as good as v is
small. The tests show both sides of it. With normal x's at CVs of 0.1, the
sample correlation (n = 200,000) is 0.510 against the formula's 0.500, and
the numerator/denominator case −0.489 against −0.500. With lognormal x's
the exact correlation is known: x1/x3 and x2/x3 are lognormal with
log-variance 2s² and log-covariance s², s² = ln(1 + v²), so their
correlation is (e^{s²} − 1)/(e^{2s²} − 1) = 1/(e^{s²} + 1) = 1/(2 + v²).
At v = 0.05 that is 0.4994, at v = 0.5 it is 0.444: the first-order ½
misses by 0.0006 and by 0.056.

### Ours: the remedy, the shared variable as its own regressor

Kronmal (1993) traces the fallacy to the "ratio standard": regressing one
ratio on another as if the deflator were not a variable. In logs the
ratios are differences,

    ln(x1/x3) = ln x1 − ln x3,   ln(x2/x3) = ln x2 − ln x3

so regressing ln(x1/x3) on ln(x2/x3) alone credits the shared −ln x3 to
the slope (with equal variances, ½). Enter ln x3 as a regressor of its
own,

    ln(x1/x3) = a + b ln(x2/x3) + c ln x3 + e

and the model can attribute the shared part where it belongs. Move the
logs of x3 to the right and it reads

    ln x1 = a + b ln x2 + (1 + c − b) ln x3 + e

the regression of ln x1 on ln x2 and ln x3, the same fit with its
coefficients relabelled. So b is the partial effect of x2 on x1, zero if
there is none, and then c = −1 (ln x3's own coefficient, 1 + c − b, is
zero too). The test
`kronmal_the_shared_variable_as_its_own_regressor` shows it: alone, the
slope is 0.499 (t 258); with ln x3 in, 0.0003 (t 0.12), and ln x3's
coefficient −1.001.

References: Pearson (1897), above (doi 10.1098/rspl.1896.0076).
Richard A. Kronmal, "Spurious Correlation and the
Fallacy of the Ratio Standard Revisited", *Journal of the Royal
Statistical Society, Series A* 156 (1993). The delta method: any
mathematical statistics text, e.g. Casella and Berger, *Statistical
Inference* (2002), §5.5.4.
