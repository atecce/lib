# Car makers as lenders, and the US auto loan market

Notes from 2026-11-21, for the auto industry dashboard
(`grafana/auto.json`) and a possible auto finance one. Figures
marked "about" are approximate; the precise ones are in the reports cited.

## Captive finance companies

Every big car maker owns a **captive finance company**, a lender whose main
job is financing its parent's cars:

- **Ford Credit**
- **GM Financial.** GM's original lender, GMAC, was spun off after the 2008
  bailout and became Ally Bank. GM rebuilt its lending arm in 2010 by buying
  AmeriCredit, a subprime lender.
- **Toyota Financial Services** (金融事業, *kin'yū jigyō*, "financial services
  business", in Toyota's own filings)
- **Honda Financial Services**, **Stellantis Financial Services**, and
  **Ferrari Financial Services** (small, for luxury buyers)
- **Tesla** is the exception. It mostly passes loans to partner banks but
  keeps leases on its own balance sheet, which is the "vehicles on operating
  leases" line on the dashboard.

### What they lend for

1. **Retail loans** to car buyers.
2. **Leases.** The lender owns the car and bets on its **residual value**,
   what it will be worth when the lease ends. If used-car prices fall, the
   lender loses.
3. **Dealer floorplan**, also called wholesale. Dealers borrow to hold their
   inventory: the car maker ships cars to dealers, and its lending arm
   finances them until they sell.

### Why car makers do it

- **To sell cars.** "0% APR" deals are *subvention*: the car maker pays its
  own lender the interest the customer doesn't. It's a price cut dressed as a
  loan.
- **To keep dealers stocked** through floorplan financing.
- **Profit and stability.** Interest income is steadier than car sales.

### How they fund it

They pool loans and leases into **asset-backed securities (ABS)** sold to
investors, and issue bonds and commercial paper. That's why a car maker's
balance sheet looks like a bank's. From our own data (items
`FinancialServicesRevenue`, `FinanceReceivablesCurrent` +
`FinanceReceivablesNonCurrent`):

| Captive                                    | Revenue | Finance receivables |
|--------------------------------------------|---------|---------------------|
| Ford Credit (FY2025)                       | $13.3B  | $110.6B             |
| GM Financial (FY2025)                      | $17.0B  | $89.7B              |
| Toyota Financial Services (FY to Mar 2026) | ¥4.8T   | ¥39.0T              |

The lending arm is small in revenue and huge in assets. Most of the car
makers' debt funds these loans, which is why Ford's balance sheet looks so
leveraged.

### The risk

It showed in 2008. Captives depend on capital markets for funding, and when
those froze, GMAC and Chrysler Financial needed bailouts, which nearly took
their parents down with them.

## Taking the lenders out

Notes from 2026-11-29. Consolidated, a lender's balance sheet is added
line by line to its parent's, so the parent's book value, earnings,
leverage and ROE describe neither business, and none of them compares with
Tesla's, which has no lender. Each lender files its own 10-K, so the
company can be composed as Berkshire's statements are (`brk/mod.rs`):
`equities::captive` (`src/captive.rs`) splits a year's consolidated totals
into **financial** (the lender's own statements) and **automotive** (the
rest: Ford's "Company excluding Ford Credit"), and the two sum back to the
whole.

```sh
store-equities CIK38009 CIK804269 CIK834071 CIK864270   # the lenders, issuers with no listing
cargo run --release -p backtest --example captives      # r = 9%
```

The four lenders are in Postgres as issuers without a listing (Ford Motor
Credit, General Motors Financial, Toyota Motor Credit, American Honda
Finance), 2009–2026 from their 10-Ks and 10-Qs.

**Ford** (selected years; every year in `f/README.md`, and GM's in
`gm/README.md`. ROE on equity at the year's start; A/E assets per dollar
of equity; D/E debt per dollar of equity):

| Year | Consolidated ROE | A/E | Automotive ROE | A/E | D/E | Ford Credit ROE | A/E | D/E | Ford Credit's share of assets |
|---|---|---|---|---|---|---|---|---|---|
| 2013 | 45% | 7.7 | 90% | 5.5 | 1.0 | 15% | 10.9 | 9.3 | 57% |
| 2016 | 16% | 8.2 | 19% | 5.6 | 1.0 | 12% | 11.4 | 9.9 | 61% |
| 2019 | 0% | 7.8 | −10% | 5.2 | 0.8 | 15% | 11.3 | 9.8 | 62% |
| 2020 | −4% | 8.7 | −17% | 6.5 | 1.4 | 13% | 11.3 | 9.8 | 59% |
| 2021 | 58% | 5.3 | 81% | 3.4 | 0.6 | 32% | 10.9 | 9.5 | 53% |
| 2022 | −4% | 5.9 | −11% | 3.7 | 0.6 | 16% | 11.7 | 10.0 | 54% |
| 2024 | 14% | 6.4 | 16% | 4.1 | 0.7 | 9% | 11.5 | 10.0 | 56% |
| 2025 | −18% | 8.0 | −33% | 6.0 | 1.0 | 16% | 11.0 | 9.6 | 56% |

**GM:**

| Year | Consolidated ROE | A/E | Automotive ROE | A/E | D/E | GM Financial ROE | A/E | D/E | GM Financial's share of assets |
|---|---|---|---|---|---|---|---|---|---|
| 2014 | 9% | 5.0 | 9% | 4.6 | 0.3 | 9% | 6.5 | 5.1 | 27% |
| 2017 | −9% | 6.1 | −13% | 4.7 | 0.5 | 8% | 9.4 | 7.8 | 46% |
| 2021 | 22% | 4.1 | 20% | 2.8 | 0.4 | 28% | 8.2 | 6.7 | 46% |
| 2023 | 15% | 4.2 | 15% | 2.9 | 0.3 | 15% | 8.5 | 6.8 | 48% |
| 2025 | 4% | 4.6 | 1% | 3.1 | 0.4 | 14% | 8.9 | 7.2 | 50% |

**Residual income's persistence** ($`\omega`$, next year's on this year's,
both over this year's assets, $`r = 9\%`$):

| | Consolidated | Automotive | Lender |
|---|---|---|---|
| Ford, Ford Credit (13–14 years) | −0.18 ± 0.31 | −0.21 ± 0.34 | 0.50 ± 0.21 |
| GM, GM Financial (11 years) | 0.15 ± 0.33 | −0.00 ± 0.31 | 0.82 ± 0.21 |
| Toyota, Toyota Financial Services (22 years, fiscal 2004–2026) | 0.51 ± 0.19 | 0.56 ± 0.18 | 0.29 ± 0.22 |
| Honda, its finance subsidiaries (8 years, before tax) | 0.09 ± 0.63 | −0.11 ± 0.74 | 0.59 ± 0.30 |
| Tesla (no lender, 14 years) | 0.91 ± 0.20 | | |

**What it says:**

- **The lender is most of the balance sheet.** Ford Credit holds 53–63%
  of Ford's assets, and GM Financial grew from 27% of GM's in 2014 to 50%.
  Each runs at 8 to 11 dollars of assets to one of equity, as a bank does.
  Consolidated A/E of 5–9 is the average of a lightly levered car maker and
  a bank, and describes neither.
- **Without its lender, the car maker carries little debt.** Ford's
  automotive debt is 0.6–1.4 of its equity, and GM's 0.3–0.5. Most of
  what made Ford look so leveraged, about $140bn of debt, is Ford Credit's.
  (Ford's automotive A/E stays high, 3.4–6.5, for other reasons: pensions,
  warranties, payables.)
- **The steady part is the lender.** Ford Credit's ROE runs 9–16% most
  years and GM Financial's 8–16%, with 2021's used-car boom the exception,
  28–32%. The car businesses swing from −33% to +90%. Persistence says the
  same: the lenders' residual income carries from year to year (ω 0.50 and
  0.82), and the car makers' doesn't at all (−0.21 and −0.00). Their
  consolidated figures are a blend, so they understate how cyclical the
  car business is.
- **So the fair comparison with Tesla is the automotive part**, and on it
  Tesla's persistence (0.91) is far above Ford's and GM's. Tesla's lack of
  a lender also explains its D/E of 0.1: that isn't conservatism against
  Ford's 9.6, because Ford's 9.6 is the bank's.

**Caveats:**

- **Eliminations.** The automotive part is a residual: it carries what
  consolidation eliminated between maker and lender (the maker's
  investment in its lender, intercompany receivables), which the filings
  don't give year by year. Ford's segment note puts Ford Credit's assets at
  $161.9bn in 2025 against $162.5bn in its own 10-K, so it is small for
  Ford. For GM the segments sum to $73bn more than the consolidated total,
  so GM's automotive assets here are only approximate.
- **Restatements.** Ford's 2016 10-K recast 2013–2015 for mark-to-market
  pension accounting (2013 net income from $7.2bn to $12.0bn). Each year
  here is as first reported.
- **Toyota Motor Credit and American Honda Finance are only the US
  lenders**, in dollars, while their parents report worldwide in yen, so
  they can't be subtracted from their parents. Toyota is composed from its
  own split instead (below); Honda isn't yet.

### Toyota, from its own split

Toyota's 20-F presents its statement of financial position, income
statement and cash flows by business: "Non-Financial Services
Businesses" and "Financial Services Business", with the eliminations
between them. It's in the text (Item 5; the notes before 2025), not the
XBRL, so fiscal 2025 and 2026 are transcribed in full into `tm/mod.rs` as
Berkshire's statements are, and each year end since March 2003 by its
totals (`BY_BUSINESS_US_GAAP`, `BY_BUSINESS`; every year in `tm/README.md`), all tested to sum to
the filings' totals. Equity is given only for the whole;
each business's here is its net assets.

| Fiscal 2026 (to March 31) | Automotive (non-financial) | Toyota Financial Services |
|---|---|---|
| Assets | ¥51.8tn | ¥53.7tn (51%) |
| Debt | ¥2.8tn | ¥40.9tn |
| Net assets | ¥34.4tn | ¥6.6tn |
| A/E | 1.5 | 8.1 |
| D/E | 0.08 | 6.2 |
| ROE (net income to Toyota over net assets a year before) | 10% | 11% |

The automotive column includes the eliminations (¥−1.6tn of assets and
liabilities, ¥−16bn of net income).

**Against Ford and GM, the lenders look alike and the car makers don't.**
All three lenders hold about half of their group's assets: Ford Credit
56%, GM Financial 50%, Toyota Financial Services 51%. They run at 6 to 10
of debt to each of equity, Toyota's the least levered. Their ROE is 11–16%.
Their car businesses differ most. Toyota's holds ¥13.1tn of cash and
financial assets against ¥2.8tn of debt, net cash of about ¥10tn, at 1.5
of assets to each of net assets. Ford's carries a dollar of debt to each
of equity, at 6.0. Toyota's car business lost money in one year of 23 (fiscal 2009) and
earned 8–18% in most, with almost no leverage, and its residual income
persists (0.56, against Ford's −0.21 and GM's 0.00): with the lenders
taken out, the difference is the car businesses themselves;
Ford's car business lost a third of its equity in 2025.

### Honda

Honda's split isn't on EDGAR: its 20-F gives only the financial services
segment's assets and profit. It is in the "Consolidated Financial Summary"
PDFs on Honda's investor relations site, transcribed for March 2017–2026
into `hmc/mod.rs` (every year in `hmc/README.md`), with profit before
income taxes as the last line split. Honda's car business is built like
Toyota's (1.6 of assets to net assets, 0.1 of debt) and earned 8–16% before
tax until fiscal 2026, when charges on electric vehicles took it to −7%.
Its finance subsidiaries are the least levered of the four lenders (2.4–3.9
of debt to equity).

## The US auto loan market

- **About $1.6–1.7 trillion outstanding**, the third-largest kind of
  household debt after mortgages and student loans. The NY Fed publishes it
  quarterly in its *Household Debt and Credit* report.
- **Who lends:** banks, credit unions, captives (by far the largest share of
  *new*-car loans), independent finance companies (Ally, Credit Acceptance),
  and "buy here, pay here" dealers that lend to their own customers.
- **Conditions:**
  - Since 2022, rates have risen sharply: new-car loans average about 7%,
    used about 11%, and higher for subprime borrowers.
  - Average new-car monthly payments are over about $700.
  - Subprime delinquencies (60+ days late, tracked by Fitch's ABS indexes)
    have been at or near record highs since 2024.
  - The September 2025 bankruptcy of Tricolor, a subprime auto lender, with
    fraud allegations involving loans pledged twice as collateral, made the
    risk visible.

## Carvana

Carvana (CVNA) is as much a lender as a used-car retailer:

- **It makes loans** to its own customers, many of them subprime or
  near-prime.
- **But doesn't keep them.** It sells loans to Ally under a standing purchase
  agreement and packages others into its own ABS.
- **Its profit relies on those sales:** the *gain on sale* of loans is a large
  part of its gross profit. So its results depend on investors' appetite for
  subprime auto debt, not just on car sales.
- **The contrast:** CarMax (KMX) does the opposite, keeping its auto loans
  (CarMax Auto Finance) on its own balance sheet.

## Bringing it into the dashboards

Auto finance as its own lens rather than mixed into the car makers:

- **The lenders, side by side:**
  - the captives (Ford Credit, GM Financial, Toyota Financial Services,
    already partly in the data);
  - **Ally** (ALLY), the old GMAC and the largest independent;
  - **Credit Acceptance** (CACC), pure subprime;
  - **Carvana** (CVNA), which originates and sells;
  - **CarMax** (KMX), which originates and keeps.
- **Items** that tell the story:
  - receivables, and receivables held for sale (Carvana's pipeline);
  - gain on sale of loans;
  - provision for credit losses and allowance for loan losses: how much each
    lender expects to lose, and so the clearest signal of stress;
  - financial-services revenue.

A "lending arm" row on the auto dashboard limited to car makers (as now),
plus a separate auto finance list and dashboard for the lenders.
