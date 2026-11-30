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
Tesla's, which has no lender. Composed as Berkshire's statements are
(`src/companies/brk/mod.rs`), each car maker is two parts that sum to the whole:
**financial**, the lender, and **automotive**, the rest (Ford's "Company
excluding Ford Credit"), with the eliminations between them
(`equities::captive`).

```sh
cargo run --release -p store --example captives      # every year, every company; r = 9%
```

### Where each split comes from

| Car maker | Lender | Source of the split | Years | Every year in |
|---|---|---|---|---|
| Ford | Ford Credit | Ford Credit's own 10-K, subtracted from Ford's (`store-equities CIK38009`) | 2011–2025 | `src/companies/f/README.md` |
| GM | GM Financial | GM Financial's own 10-K, subtracted from GM's (`CIK804269`) | 2014–2025 | `src/companies/gm/README.md` |
| Toyota | Toyota Financial Services | Toyota's own split in its 20-F, transcribed (`src/companies/tm/mod.rs`) | fiscal 2004–2026 | `src/companies/tm/README.md` |
| Honda | its finance subsidiaries | Honda's own split in its results summaries (PDFs, not on EDGAR), transcribed (`src/companies/hmc/mod.rs`); before tax | fiscal 2018–2026 | `src/companies/hmc/README.md` |
| Tesla | none | | 2011–2025 | `src/companies/tsla/README.md` |

Toyota Motor Credit and American Honda Finance (`CIK834071`, `CIK864270`,
also in Postgres) are only the US lenders, in dollars, while their parents
report worldwide in yen, so the parents' own splits are used instead.

### The comparison

Ranges over the years above. ROE is earnings to the parent over equity at
the year's start (Toyota's and Honda's parts: net assets); D/E is debt per
dollar of equity; ω is residual income's persistence (next year's on this
year's, both over this year's assets, $`r = 9\%`$).

| | Lender's share of assets | Lender's D/E | Lender's ROE | Car business's D/E | Car business's ROE | ω, car business | ω, lender |
|---|---|---|---|---|---|---|---|
| Ford | 53–63% | 8.7–10.2 | 9–17% (2021: 32%) | 0.6–1.4 | −33% to +90% | −0.21 ± 0.34 | 0.50 ± 0.21 |
| GM | 27% (2014) to 50% | 5.1–8.5 | 8–16% (2021: 28%) | 0.3–0.6 | −13% to +32% | −0.00 ± 0.31 | 0.82 ± 0.21 |
| Toyota | 37% (2004) to 51% | 13.0 (2009) to 6.2 | −6% to +23% | 0.1–0.2 | −3% to +18% | 0.56 ± 0.18 | 0.29 ± 0.22 |
| Honda (before tax) | 45–52% | 2.4–3.9 | 8–17% | 0.1 | −7% to +16% | −0.11 ± 0.74 | 0.59 ± 0.30 |
| Tesla | no lender | | | 0.1–3.6 | −177% to +42% | 0.91 ± 0.20 | |

**What it says:**

- **The lenders look alike.** Each holds about half its group's assets
  and earns low teens on its equity. Consolidated, a car maker's leverage is
  the average of a lightly levered manufacturer and a bank, and describes
  neither: most of the debt that makes Ford look fragile, about $140bn, is
  Ford Credit's.
- **The car businesses don't.** Toyota's and Honda's carry almost no
  debt (0.1 of net assets; Toyota holds about ¥10tn more cash than debt) and
  earn steadily: Toyota's lost money in one fiscal year of 23 (2009), Honda's
  in one of 9 (2026, its electric vehicle charges). Ford's and GM's carry
  more debt and swing far more, Ford's from −33% to +90%.
- **Persistence follows the car business, not the lender.** Toyota's car
  business carries residual income from year to year (0.56); Ford's and
  GM's don't at all (−0.21, 0.00), and at Ford and GM it is the lender that
  persists. With the lenders taken out, the difference between these
  companies is the car businesses themselves.
- **Tesla, which has no lender, compares with the car businesses**, and
  its persistence (0.91) is above all of them; nine of its fourteen years
  are losses, though (`src/companies/tsla/README.md`).

**Caveats:**

- **Eliminations.** Ford's and GM's automotive parts are residuals, so they
  carry what consolidation eliminated between maker and lender. Small for
  Ford (its segment note puts Ford Credit's assets at $161.9bn in 2025,
  against $162.5bn in its own 10-K); for GM the segments sum to $73bn more
  than the consolidated total, so GM's automotive assets are approximate.
  Toyota and Honda give their eliminations; they sit with the car business.
- **Equity.** Toyota and Honda give equity only for the whole company;
  each part's here is its net assets, minority holders included.
- **Honda's split stops at profit before income taxes**, so its ROE is
  before tax and higher in level than the others'.
- **Short runs.** Honda's ω rests on eight pairs of years and GM's on
  eleven: the standard errors say how little they settle.
- **Restatements.** Each year is as first reported (Ford's 2016 10-K, for
  one, recast 2013–2015 for mark-to-market pension accounting).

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
