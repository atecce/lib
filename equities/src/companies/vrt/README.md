# Vertiv (VRT)

Notes from 2026-12-26: Vertiv's statements by XBRL element
(`src/companies/vrt/`), one of the physical chain's companies: what keeps a
data center's power on and its racks cool.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl vrt
cargo test -p equities --lib vrt
```

## Who it is

Emerson's network power business, sold to Platinum Equity in 2016 and
renamed Vertiv; listed on the New York Stock Exchange on February 7, 2020
by merging into GS Acquisition Holdings Corp (GSAH), a blank-check company,
which took the name Vertiv Holdings Co. It makes uninterruptible power
supplies, switchgear and busway, thermal management (room and row cooling,
chillers, liquid cooling), racks and monitoring, and services them. Its
segments are regions: the Americas; Asia Pacific; and Europe, Middle East &
Africa.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "statements of earnings (loss)" |
| Balance sheet | each quarter's end |
| Cash flows | the year to date, "statements of cash flows" (anchored) |
| Revenue by region, product line and timing | each quarter, the revenue note's "Disaggregation of Revenue (Details)" |

From its first 10-Q after the merger (the quarter to March 31, 2020) to the
latest cached (September 30, 2026): 27 filings, every one read, no
warnings; 26 cash flow statements (below).

Tested: products and services add to net sales, and their costs to cost of
sales; from 2021, sales less each operating expense is operating profit;
income before taxes and net income follow (2020's from the one list of
costs and expenses); equity's parts add to equity, and assets are
liabilities and equity; the cash flows add to the change in cash, and the
year's start and the change to its end; the regions, the product lines,
and the revenue by timing each add to net sales, which is the income
statement's.

## The merger

The merger was a reverse recapitalization: Vertiv Holdings, LLC (the
operating company) is the accounting predecessor, and GSAH's own books
(a trust account of cash) never appear in Vertiv's statements. So there are
no predecessor and successor columns: the first 10-Q of 2020 compares
Vertiv's quarter with Vertiv's of 2019, and its balance sheet's December 31,
2019 column is Vertiv's. The filings before it, the 10-Qs of 2018 and 2019
and the 10-K for 2019 (filed March 12, 2020, after the merger), are GSAH's
as a shell; `generated.txt` starts in 2020, and their titles ("statements
of operations") wouldn't match anyway. No column of theirs leaked.

## Known gaps

- **The 2020 restatement isn't read.** In April 2021 Vertiv amended its
  2020 10-K (a 10-K/A) to account for GSAH's warrants as liabilities, the
  SEC staff's statement of that month: 2020's net loss went from $183.6
  million to $327.3 million, a $143.7 million change in the warrants' fair
  value. The reader takes 10-Ks and 10-Qs only, so 2020's year and its
  quarters are as first filed, without warrant liabilities or their change
  in value; from 2021 every filing has both. (The 2021 10-Qs' prior-year
  columns hold the restated 2020 quarters, which a "prior" read would
  give: the second quarter's net income of $26.2 million as first filed
  is a loss of $56.0 million restated.)
- **The quarter to September 30, 2021 has no cash flow statement.** Its
  page (R6.htm of 0001628280-21-020992) is missing from the cache, as is
  that filing's R9.htm (a note). Unanchored, "cash flows?" fell through to
  the lease note's "Operating Lease Costs, and Cash Flow Information" page
  and read it as the statement; the spec is anchored, and the filing
  skipped.
- The first 10-Q of 2020 prints the cash at the quarter's end, $303.4
  million, in parentheses (a negated label): the field is negative there,
  and the test flips it for that date.
- 2020's income statements have no operating profit: "other deductions,
  net" (`other_general_expense`) sits among the costs; from 2021 it is
  split into amortization, restructuring, foreign currency, other operating
  expense and impairments, and there is an operating profit.
- Every line below operating profit is printed as a cost (interest, the
  loss on extinguishment of debt, the warrants' change in value, the tax
  receivable agreement's gain in parentheses, "other non-operating expense
  (income)" from 2026), so subtracted; `other_income_net` is that last
  line, an expense, despite its item's name.
- Net income is `NetIncomeLoss` throughout; no minority, so equity, the
  item, is the shareholders'. Treasury stock appears once (March 31, 2024,
  the shares bought back from Platinum Equity), retired by the next
  quarter.
- The revenue page's two-axis rows (region by product line, region by
  timing) aren't read whole: the reader names a row by the first of its
  axes' members, so they collapse into one field a region
  (`revenue_americas_segment_net_sales` and the like), each the last such
  row of the filing; they're left out of the breakdown. The same for the
  10-Q to June 30, 2021's "Restatement Adjustment" rows of the product
  lines, a reclassification between them tagged in the current quarter's
  column (the `..._net_sales` product fields, that quarter only).- The 2023 10-K's revenue page has no region-only rows, only each region's
  sales with its intersegment sales ("Americas | Operating Segments") and
  its product lines: the region fields there are gross, and
  `revenue_operating_segments` their total; the breakdown adds
  "Intersegment eliminations" so they still add to net sales, but that
  year's regions aren't comparable with the others'.
- Renamed product lines are fields of their own: the first 10-Q of 2020's
  "services & software solutions" and "I.T. & Edge infrastructure" are
  "services & spares" and "integrated rack solutions" from the next one;
  from 2024 the lines are products (`revenue_product_excluding_spares`)
  and services & spares.
- The 2021 10-K's E&I acquisition row ($67.4 million, the two months after
  buying E+I Engineering) is part of 2021's sales, not a line beside the
  others: in a field, out of the breakdown.
- The segment note's "Schedule of Sales By Business Segment" isn't read:
  from 2024 it is the new segment disclosure's matrix (each region's sales
  with intersegment ones, its expenses, its operating profit), and its page
  in the 10-Q to June 30, 2022 (R66.htm of 0001628280-22-020322) is
  missing. Segment operating profit, orders and backlog aren't read yet.
