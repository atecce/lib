# series

Time series, pure and general: values in time order, dated by calendar
day (`Series`: built from (day, value) pairs in any order, one value a day,
looked up on a day, at the last day on or before it, or by month). It
knows time and calendars; what the values measure and where they come from
belong to the caller. Order-free inference (correlation, least squares,
ratios) is `stats`' (`math/stats`), below it. It names no domain it may be
used in: particulars depend on it, never it on them.

## Nonsense-correlations: Yule (1926)

Two series that each move smoothly in time correlate, over a short
stretch, near +1 or −1 far more often than near the correlation they would
show over a long one. G. Udny Yule put it to the Royal Statistical Society
in his presidential address, "Why do we Sometimes get
Nonsense-Correlations between Time-Series? A Study in Sampling and the
Nature of Time-Series", *Journal of the Royal Statistical Society* 89
(1926), 1–63 (delivered November 17, 1925). The paper comes first here, as
printed; our simulation follows, marked as ours. In `nonsense`.

### The paper, as printed

The copy: the Society's journal, vol. LXXXIX, scanned by the Digital
Library of India, from the Internet Archive, archived by sha256
(`data/documents.tsv`, `yule-1926`; the paper is pp. 1–63, PDF pages
11–73). The scan's OCR is too broken to quote, so every figure used is
transcribed from the page images, with its page and printed line, in
`data/yule_1926.tsv` (528 figures); the `canon` tests check each value
against its quote and recompute it from his printed inputs.

His sections and what `nonsense` takes from each:

- §I (pp. 2–4). "The proportion of Church of England marriages to all
  marriages for the years 1866–1911 inclusive" against "the standardized
  mortality per 1,000 persons for the same years": r = +0·9512. Fig. 1 is
  a graph; the annual figures are not printed, so only r and his ordinary
  tests are reproduced: (1 − r²)/√n = 0·0140 with n = 46, and 1/√46 =
  0·1474 if the true r were 0, of which 0·9512 is 6·45 times
  (`standard_error`).
- §II and Appendix I (pp. 6–13, 54–55). Two sines of the same period,
  correlated over a segment u ± h (his equations (2)–(4),
  `harmonic_segment_correlation`): a segment's correlation is drawn
  towards ±1, and the distribution over the segment's position is
  U-shaped. His worked case, 60° apart (correlation over a whole period
  +0·5), segments 0·2 of the period.
- §III (pp. 13–29). Serial correlations (a sine of period 360 years: r_k =
  cos k°, `harmonic_serial_correlation`); the deviations from a sample's
  mean in samples of 10 from a series with random differences (a sum of
  random terms, Tables II–IV) and from one with random second differences
  (a second sum, Tables V–VII): `sum_weights`, `deviation_coefficients`,
  `deviation_sds`, `deviation_correlations`, `regressions_on`. His names:
  random, conjunct, disjunct and oscillatory series (pp. 24–26).
- §IV (pp. 30–40). The experiment: cards −9 to +9 with two zeros (σ =
  √28·5), random series, their sums (random differences) and series with
  correlated differences, correlated in samples of 10: Tables VIII, IX, XI
  and XII, summarized with `grouped_moments`, "Professor Pearson's
  symmetrical limited range-curve" (`limited_range_curve`,
  `curve_frequency`) and χ² (`chi_squared`, `chi_squared_two_rows`, P from
  `math::special::chi_squared_tail`).

§V (Beveridge's wheat prices, Greenwich rainfall) and Appendix II are not
transcribed.

Pearson appears in the paper only as the curve's author: "I calculated
Professor Pearson's symmetrical limited range-curve with the theoretical
value of the standard deviation" (p. 32), "Pearson's symmetrical curve of
limited range with the same range and standard deviation" (p. 35). Yule
does not cite Pearson's spurious correlation of indices (1897,
`stats::ratios`), so nothing here links to it.

His figures, printed against ours from his own printed inputs:

| | printed | recomputed | |
|---|---|---|---|
| §I, p. 4: (1 − r²)/√46, 1/√46, ratio | 0·0140, 0·1474, 6·45 | 0.01404, 0.14744, 6.451 | agree |
| §II, p. 12: limits of r, 60°, length 0·2 | −0·85055, +0·98221 | −0.850547, +0.982213 | agree |
| §II, p. 13: per cent positive, negative, > 0·9, < −0·8 | 68, 32, nearly 48, 13 | 67.7, 32.3, 47.6, 13.1 | agree |
| §III, p. 14: r1 … r10 = cos k° | 0·99985 … 0·98481 | | r5 printed 0·99169, cos 5° = 0.99619 |
| Table II, s.d. coefficients | 1·688 … 0·922 | the same | agree |
| Table III, rows 1–2 (17 correlations) | | | r2,5 printed −0·01, row 5's copy 0·04; recomputed −0.038 |
| Table IV, expectation | +1000 … −579 | the same | agree |
| Table V, s.d. coefficients | 2·635 … 3·513 | ours ÷ √10 | his are the root mean, not sum, of squares |
| Table VI (45 correlations) | | | r4,6 printed +0·012 (both copies), recomputed −0.012; r4,5, r7,9 a unit off in the 3rd place |
| p. 20: most negative is r2,8 or r3,9, −0·988 | | r3,8, −0.98944 | his Table VI prints r3,8 −0·990 too |
| Table VII, expectations (20) | | | agree |
| p. 30: σ of the pack | √28·5 = 5·3385 | 5.33854 | agrees |
| Table VIII: M, σ of each set and together | −0·019, 0·3191; −0·0075, 0·3263; −0·013, 0·3227 | grouped: the same | agree |
| p. 32: standard errors | 0·0183, 0·0129; 0·0129, 0·0091 | the same | agree |
| p. 32: y = 69·846 (1 − x²)^3·5 | | 69.846, 3.5 | agree |
| p. 33: χ² against the curve, P | 29·36, 0·015 | 29.36, 0.0144 | agree |
| p. 33: χ² of the two sets, P | 6·40, 0·97 | 8.39, 0.91 | differs; P from his 6·40 is 0.972 |
| Table X: r within one s.e., 1–2 s.e., beyond | 47, 13, 0 | the same | agree |
| p. 33: normal expectation | 41 : 16 : 3 | 40.96 : 16.31 : 2.73 | agrees |
| p. 33: σ of A1–C1, D1–F1, combined | 0·500, 0·601, 0·553 | 0.5003, 0.6008, 0.5528 | agree |
| p. 35: X1, M and σ | +0·0093, 0·513 | 0.00933, 0.51278 | agree |
| p. 35: m of X1's curve | 0·40152 | 0.39992 from σ 0·513; 0.40153 from 0.51278 | he used σ to more places |
| p. 35: χ² of X1 against it, P | 21·69, 0·30 | 21.72, 0.298 | χ² near, not to his last digit |
| p. 36: χ² of A1–C1 against D1–F1, P | 38·57, 0·01 "roughly" | 38.58, 0.005 | agree |
| p. 36: beyond ±0·8 in Table XI | about 58 per cent | 58.2 | agrees |

What the differences are, as far as the paper shows. r5 = 0·99169 is a
misprint for cos 5° = 0·99619 (two digits transposed; it breaks the
descent from r4 to r6). In Table III row 2's r2,5 and row 5's r5,2 should
be the same correlation and are printed differently; the recomputation
takes row 5's side. In Table VI the one real difference is a sign, r4,6,
the same in both copies, so likely his own arithmetic; and his text names
r2,8 and r3,9 as the most negative while his table and ours put r3,8
lower. His Table V standard deviations are ours divided by √10, which
leaves the correlations and regressions unchanged. The two-row χ² for
Table VIII is not reproduced by any pooling we tried (16 classes give
8.39, 14 give 6.53); the one for Table IX is, to the second decimal. His
curve's exponent for X1 came from σ to more places than he printed. Each
is a note on its row of the table; no figure is changed.

### Ours: his experiment, simulated

`nonsense`'s `ours` tests run §IV again with his pack and a seeded stream
(`math::random::SplitMix64`), 100,000 independent pairs where he had 600,
each pair drawn independently (his Series X1 scheme, p. 34, rather than
his crossed sets).

- Random series, samples of 10 (Table VIII): σ of r 0.3326. The exact value
  for normal variables is 1/√(n − 1) = 0.3333 (E r² = 1/(n − 1)); he takes
  1/√10 = 0·3162, the large-sample form, and his 600 gave 0·3227.
- Random differences, a random walk (Table IX): σ of r 0.511, against his
  X1's 0·513 (± about 0.015); not U-shaped.
- Correlated differences as he made them, each difference the sum of 11
  successive random terms (p. 30; Tables XI–XII): beyond ±0·8, 0.583
  against his 0.582; beyond ±0·9, 0.42 against his 0.367, 2.8 of his
  standard errors. Second sums, which §III proposes, are more extreme
  still (0.49 and 0.64): their differences are more closely correlated.
- §I's length, 46 terms: |r| > 0·9512 never happens between two random
  series in 100,000 pairs, in 0.09% of pairs of random walks, and in 34%
  of pairs of second sums. The marriages and mortality need no common
  cause to correlate at 0·95; two independent smooth series of 46 terms
  do it a third of the time.
