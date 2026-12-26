# math-bench

lib's numerical routines (math, math/stats, series) beside standard
third-party crates. Each pair solves the same problem, and both answers are
checked against an exact or certified one. Our routines stay where they
are, as exposition and as test oracles. This page says where a standard
crate is as accurate or better and also faster. It only recommends: whether
production code defers is the caller's decision. Where a recommendation
was acted on, its entry says "fixed" and what changed.

    cargo test -p math-bench -- --nocapture --test-threads 1   # accuracy, row by row
    cargo run --release -p math-bench --example bench           # timings

Nothing depends on this crate, so building math, stats or series never
compiles the third-party crates (`cargo tree -p stats` shows only math).

## What we compare against

| crate | version | for |
|---|---|---|
| faer | 0.24.4, no default features (`std`, `linalg`) | LU with partial pivoting (inverse, solve), Householder QR (least squares) |
| statrs | 0.19.1, no default features (`std`) | ln Γ, the incomplete gamma, erfc, the χ² distribution, covariance |
| libm | 0.2.16 (already pulled in by faer) | erfc, as fdlibm/musl compute it |
| rand_xoshiro | 0.8.2 | SplitMix64 (Vigna's reference), xoshiro256++ |
| rand_distr | 0.6.0 | normal deviates by the ziggurat |
| quadrature | 0.1.2 | tanh-sinh (double-exponential) quadrature |

The exact answers come from four places:

- the Hilbert matrix's inverse, which has integer entries in closed form
  (exact in f64 up to order 12);
- NIST StRD's certified coefficients for Longley and Filip (`data/`);
- reference values to 30 digits or more, computed with `bc -l` at scale 90
  from the definitions (`ref/reference.bc`, output in `ref/reference.out`);
- closed forms such as B(½, m + 1), (e − 1)³, the circle, and exact
  derivatives.

Errors are relative: max |x − exact| / |exact| over the cases, or over the
largest entry for matrices and vectors. Timings are the best of five runs
on an Apple M1 Max, in a release build, single-threaded. **ratio** is our
time divided by theirs: above 1, theirs is faster.

## Inventory

| routine | where | counterpart |
|---|---|---|
| inverse (Gauss–Jordan, partial pivoting) | `math::matrix::inverse` | faer `partial_piv_lu().inverse()` |
| solve S λ = d, as inverse · d | `stats::discriminant::coefficients` | faer `partial_piv_lu().solve()` |
| least squares (Householder QR, `math::qr`) | `stats::regression::least_squares` | faer `qr().solve_lstsq()` |
| least squares (normal equations + inverse) | `stats::regression::least_squares_normal` | the same |
| variance inflation factors | `stats::correlation::vif` | the same, with faer QR (`vif_qr`) |
| Pearson's r (two-pass) | `stats::correlation::pearson` | statrs `covariance`/`variance` (one-pass) |
| ln Γ (Lanczos, g = 7) | `math::special::ln_gamma` | statrs `ln_gamma` (Lanczos, Pugh) |
| P(a, x) (series / Lentz) | `math::special::gamma_p` | statrs `gamma_lr` |
| χ² tail | `math::special::chi_squared_tail` | statrs `ChiSquared::sf` |
| upper normal tail (Laplace's continued fraction; erf's series below 2): lib's one | `math::special::normal_upper_tail`, and from it `normal_cdf`, `erfc`, `normal_two_sided`; `stats::fisher::two_sided` and `stats::discriminant::normal_upper_tail` are it | libm `erfc`, statrs `erfc` |
| Φ as ½ ± ½ P(½, z²/2) (the old `normal_cdf`) | the test only | libm `erfc` |
| Fisher's z, his tanh⁻¹ r | `stats::fisher::z` (`f64::atanh`) | ½ ln((1 + r)/(1 − r)) as written |
| exact density of r (Gauss–Legendre panels) | `stats::fisher::density` | the same integral by tanh-sinh |
| 16-point Gauss–Legendre | `stats::fisher` (private `gauss`) | tanh-sinh |
| Simpson, 2000 strips | `series::nonsense::curve_frequency` | tanh-sinh |
| Simpson, line and path integrals | `math::calculus::{line_integral, path_integral}` | none |
| midpoint rule in 3D; flux | `math::calculus::{volume_integral, flux, box_flux}` | nested tanh-sinh (volume only) |
| gradient, divergence, curl, Laplacian | `math::calculus` | none (no standard crate) |
| RK4 streamlines | `math::ode::streamline` | none light (ode_solvers needs nalgebra) |
| SplitMix64 | `math::random::SplitMix64` | rand_xoshiro `SplitMix64` |
| Box–Muller | `SplitMix64::normal` | rand_distr `StandardNormal` (ziggurat) |
| B(a, b), Γ | `math::special::{beta, gamma}` | follow from ln Γ |
| Vec3, Grid | `math::{vector, lattice}` | none needed (glam, nalgebra: not worth a dependency) |
| the papers' closed forms | `stats::{ratios, fisher, discriminant}`, `series::nonsense` | none: they are the papers |

## Linear algebra

| case | ours | faer | note |
|---|---|---|---|
| inverse, Hilbert 4 | 5.6e-14 | 9.8e-14 | |
| inverse, Hilbert 8 | 5.0e-9 | 5.9e-8 | |
| inverse, Hilbert 10 | 1.1e-4 | 1.3e-4 | |
| inverse, Hilbert 11 | 2.7e-3 | 2.6e-3 | |
| inverse, Hilbert 12 | refused | 4.7e-2 | ours stops at a pivot under 1e-14; faer returns 5% error without warning |
| ‖AX − I‖, diagonally dominant 30 | 1.1e-15 | 6.7e-16 | |
| solve, S = H⁻¹ of order 8 | 7.1e-10 | 3.7e-9 | |
| solve, order 12 | 1.5e-3 | 2.7e-4 | |
| least squares, Longley (NIST) | 6.2e-12 | 3.8e-13 | normal equations (`least_squares_normal`): 5.5e-8 |
| least squares, Filip (NIST) | 4.2e-9 | 6.4e-8 | normal equations: **1.09** (wrong, no warning); faer pivoted 8.7e-9 |
| least squares, Hilbert 8×4 | 7.1e-14 | 1.8e-13 | normal equations: 2.3e-10 |
| least squares, Hilbert 12×6 | 8.9e-12 | 6.5e-12 | normal equations: 1.2e-4 |
| least squares, Hilbert 16×8 | 7.3e-9 | 3.5e-9 | normal equations: refused |
| least squares, Hilbert 20×10 | 7.0e-6 | 7.6e-6 | normal equations: refused |
| least squares, 2000×30 random | 1.2e-14 | 3.5e-16 | well-conditioned: both exact (normal equations 2.2e-15) |
| VIF, ε = 2⁻¹⁶ (exact 4.3e9) | 7.3e-12 | 7.3e-12 | orthogonal design: no difference |

| timing | ours | faer | ratio |
|---|---|---|---|
| inverse 4×4 | 566 ns | 1.06 µs | 0.53 |
| inverse 10×10 | 1.61 µs | 2.20 µs | 0.73 |
| inverse 30×30 | 16.5 µs | 12.0 µs | 1.4 |
| inverse 100×100 | 469 µs | 160 µs | 2.9 |
| solve 4×4 | 561 ns | 785 ns | 0.71 |
| solve 30×30 | 16.4 µs | 4.29 µs | 3.8 |
| least squares 16×7 | 2.74 µs | 1.60 µs | 1.7 |
| least squares 200×7 | 15.3 µs | 7.76 µs | 2.0 |
| least squares 2000×30 | 1.36 ms | 538 µs | 2.5 |
| least squares 5000×60 | 12.2 ms | 3.87 ms | 3.2 |
| VIF, 29 columns × 2000 | 46.5 ms | 25.5 ms | 1.8 |

Our least-squares time is our Householder QR's, and includes the
t-statistics (diag R⁻¹R⁻ᵀ, one triangular inverse more); faer's covers
only the coefficients. The normal equations it replaced took 1.94 µs,
11.2 µs, 2.90 ms and 29.3 ms at the same sizes, and VIF 81.6 ms: QR is
slower than they were only at the smallest sizes, and 2 to 2.4 times
faster from 2000×30 up.

- **inverse**: **keep.** It is as accurate as faer on Hilbert matrices,
  faster at lib's sizes (4 to 10), and refusing an inverse that has no
  correct digits is better than returning one. Defer only if matrices
  above about 30 become common.
- **discriminant solve (inverse · d)**: **keep.** This is Fisher's own
  method, so it is the exposition. At his size (4×4) it is faster than
  faer, and its accuracy is in the same class.
- **least squares**: **fixed: Householder QR, ours.**
  `stats::regression::least_squares` now triangularizes X by Householder's
  reflections (`math::qr`, after his 1958 paper, transcribed in
  `math/data/householder_1958.tsv`), solves R β = Qᵀy by back
  substitution, and takes the t-statistics' diag (X'X)⁻¹ = diag R⁻¹R⁻ᵀ
  from R; a ridge appends √λ·I rows. It reaches QR accuracy: Longley to
  6e-12, Filip to 4e-9 (better than faer's unpivoted 6e-8), and every
  Hilbert system faer solves, to the same digits. Rank deficiency (a
  diagonal of R under 1e-13 of its column's length) returns None. The
  normal equations stay as `least_squares_normal`, for exposition: they
  lose about half the digits on Longley, return a wrong answer for Filip
  without any warning, and refuse Hilbert systems of 8 columns and more.
- **VIF**: **fixed: Householder QR, ours**, since it calls least squares.
  The orthogonal test shows no accuracy gap either way, but VIF no longer
  inherits the normal equations' squared condition number when
  regressors are collinear without being orthogonal.

## Statistics and special functions

| case | ours | theirs | note |
|---|---|---|---|
| Pearson r, data offset by 1e12 | 2.5e-12 | 7.9e-7 (statrs) | two-pass beats one-pass |
| ln Γ, away from 1 and 2 | 6.2e-15 | 1.7e-14 (statrs) | |
| ln Γ, within 0.001 of 1 or 2 | 2.3e-12 | 5.3e-12 (statrs) | both lose digits near ln Γ's zeros |
| P(a, x), 14 points | 8.0e-14 | 1.1e-13 (statrs) | |
| Q(a, x), down to 3.6e-15 | 8.0e-14 | 1.1e-13 (statrs) | |
| χ² tail, down to 5e-20 | 1.1e-14 | 1.0e-13 (statrs) | |
| Φ, `math::special::normal_cdf` (the one tail) | 1.9e-15; 1.9e-16 at z = −10, 1.6e-16 at −8 | 8.9e-15 (libm) | was **1.0** at −10 and 1.8e-2 at −8 as ½ − ½P |
| Φ, ½ ± ½ P(½, z²/2) | **1.0** at z = −10, 1.8e-2 at −8, 3.9e-11 at −5 | 8.9e-15 (libm) | ½ − ½P cancels in the lower tail |
| Φ, fisher's old erfc (series / Lentz) | 3.5e-14 | 8.9e-15 (libm) | replaced by the one tail |
| Φ, statrs erfc | 5.3e-11 | 8.9e-15 (libm) | statrs' erfc(1) is off by 4.5e-11 |
| Fisher's z at r = 2⁻³⁰ | 0 (`f64::atanh`) | 9.3e-10 (as written) | (1 + r)/(1 − r) rounds away r's digits |
| exact density of r, 8 points | 6.0e-15 | 8.9e-12 (tanh-sinh) | our panels beat the adaptive rule |
| Gauss–Legendre, ∫ density = 1 | 1.3e-14 | – | |

| timing, per call | ours | theirs | ratio |
|---|---|---|---|
| Pearson r, 10⁴ pairs | 27.7 µs | 150 µs (statrs) | 0.18 |
| ln Γ | 9.4 ns | 11.2 ns | 0.84 |
| P(2.5, x) | 65.7 ns | 48.4 ns | 1.4 |
| P(50, x) | 62.6 ns | 65.7 ns | 0.95 |
| χ² tail, df 10 | 37.2 ns | 39.8 ns | 0.93 |
| Φ, `normal_cdf` (the one tail) | 520 ns | 18.2 ns (libm) | 29 |
| Φ, as ½ − ½P (before) | 114 ns | 18.8 ns | 6.1 |
| Φ, fisher's old erfc (before) | 80.1 ns | 18.8 ns | 4.3 |
| Φ, statrs erfc | 10.7 ns | 18.2 ns | 0.59 |
| Fisher's z (`atanh`) | 4.5 ns | 4.6 ns (`atanh`) | 1.0 |
| density of r, n = 27 | 4.23 µs | 4.77 µs | 0.89 |

- **Pearson's r**: **keep.** Ours is more accurate (statrs' one-pass
  update loses 5 digits at an offset of 1e12) and 5 times faster.
- **ln Γ, P(a, x), χ² tail**: **keep.** Ours is as accurate as statrs or
  better at every point tested, and about as fast.
- **Φ, erfc, the normal tails**: **fixed: one normal tail, ours.** lib
  had three: `math::special::normal_cdf` as ½ − ½P (no correct digits at
  z = −10), the erfc behind `stats::fisher::two_sided`, and
  `stats::discriminant::normal_upper_tail`. The last, the most accurate
  (Laplace's continued fraction above 2, erf's series below), is now
  `math::special::normal_upper_tail`, and `normal_cdf`, `erfc`,
  `normal_two_sided`, fisher's `two_sided`, discriminant's tail and the
  backtest crate's Φ (formerly Abramowitz and Stegun 26.2.17, 7.5e-8) all
  use it. Worst error 1.9e-15, at z = −10 and −8 under 2e-16. It costs 200
  continued-fraction terms above 2, 29 times libm's time (520 ns); if Φ ever
  becomes hot, an adaptive (Lentz) evaluation of the same fraction is the
  next step. Do not use statrs' erfc, which is fast but good only to about
  1e-11.
- **Fisher's z**: **fixed: `f64::atanh`.** It is his tanh⁻¹ r (1921, Table
  I), exact at every point tested and as fast; his ½ log((1 + r)/(1 − r))
  stays in the doc comment and in the test, as written, beside it.
- **exact density of r, Gauss–Legendre**: **keep.** It is more accurate
  than tanh-sinh on the same integral, and as fast.

## Quadrature, derivatives, ODEs

| case | ours | tanh-sinh | note |
|---|---|---|---|
| Simpson ×2000, ∫(1 − x²)^m, whole m | 2.5e-13 | 2.1e-16 | |
| Simpson ×2000, m = ½ and 3/2 | **4.6e-6** | 0 | the √ endpoint costs Simpson its h⁴ |
| midpoint, unit cube 64³ | 3.1e-5 | 1.1e-13 (nested) | second order, as it should be |
| gradient, h = `H` = 1e-5 | 2.3e-11 | – | |
| curl, h = `H` | 1.5e-11 | – | |
| Laplacian, h = `H` | **6.2e-6** | – | ε/h² dominates |
| Laplacian, h = `H_LAPLACIAN` = 1e-4 | 3.2e-8 | – | near the best step, ε^(1/4) |
| RK4, one turn in 400 steps | 1.1e-9 | – | halving the step divides the error by 14.8, approaching 16 |

| timing | ours | theirs | ratio |
|---|---|---|---|
| Simpson ×2000 | 17.6 µs | 1.02 µs (tanh-sinh, 1e-14) | 17 |
| midpoint 64³ | 668 µs | 3.08 ms (nested tanh-sinh) | 0.22, but 8 orders less accurate |
| gradient, 32³ points | 779 µs | – | |
| curl, 32³ points | 2.58 ms | – | |
| Laplacian, 32³ points | 830 µs | – | |
| RK4, 1000 steps | 50.0 µs | – | |

- **Simpson in `curve_frequency`**: **keep.** It reproduces the paper's
  computation, and its figures are the point. In new code, tanh-sinh is
  17 times faster and exact where Simpson's rule loses its order. Its doc
  now says so: at a √ endpoint (m = ½, 3/2) the rule loses its h⁴.
- **midpoint and flux in `math::calculus`**: **keep.** These rules work
  for any field, smooth or not, and on a grid. For a smooth integrand that
  needs many digits, nested tanh-sinh reaches 1e-13 where 64³ midpoints
  reach 3e-5.
- **finite differences**: **keep**, since there is no standard crate.
  **Fixed:** `math::calculus::H` = 1e-5 suits the first differences but
  not the Laplacian's second difference, which needs about 1e-4 (6e-6
  error at H, 3e-8 at 1e-4). `laplacian` now has its own default step,
  `math::calculus::H_LAPLACIAN` = 1e-4, its doc giving the reason
  (truncation h² against rounding ε/h²).
- **RK4**: **keep.** It is fourth order as verified here, and no light
  crate does the same job.

## Random numbers

| case | ours | theirs | note |
|---|---|---|---|
| SplitMix64 vs rand_xoshiro | identical | identical | 10,000 outputs × 4 seeds, bit for bit |
| normal deviates, KS distance, 10⁶ | 7.4e-4 | 7.6e-4 (ziggurat) | both under the 1% critical value 1.6e-3 |

| timing, per number | ours | theirs | ratio |
|---|---|---|---|
| SplitMix64 | 0.9 ns | 0.9 ns (rand_xoshiro) | 1.0 |
| SplitMix64 vs xoshiro256++ | 0.9 ns | 1.1 ns | 0.76 |
| normal deviate | 16.4 ns | 1.6 ns (ziggurat) | 10 |

- **SplitMix64**: **keep.** It is the reference generator, bit for bit,
  and equally fast. A dependency would add nothing.
- **Box–Muller**: **keep.** The ziggurat is 10 times faster, but lib's
  simulations take milliseconds. Switching would also change every seeded
  stream, and with it every simulated figure the tests check.

## In short

Fixed:

- least squares, and VIF with it: Householder QR, ours (`math::qr`);
- Φ and erfc: one accurate normal tail, `math::special::normal_upper_tail`,
  for every caller;
- Fisher's z: `f64::atanh`;
- the Laplacian: its own default step, `H_LAPLACIAN` = 1e-4.

Keep: the inverse, the discriminant solve, Pearson's r, ln Γ and the
incomplete gamma, the χ² tail, the Gauss–Legendre density, SplitMix64,
Box–Muller, RK4 and the finite differences.

Don't defer to statrs' erfc (about 1e-11 accurate) or to its one-pass
covariance (loses digits far from the origin).

## Build cost

The crate adds 58 third-party crates, 46 of them faer's. On an M1 Max,
from a clean target for these crates:

- `cargo test -p math-bench --no-run` (dev profile, dependencies at
  opt-level 3): 53 s wall, 186 s CPU;
- `cargo build --release -p math-bench --example bench`: 47 s wall, 97 s
  CPU.

Building math, stats and series pays none of this.
