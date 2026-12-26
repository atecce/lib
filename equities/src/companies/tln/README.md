# Talen Energy (TLN)

Notes from 2026-12-26: Talen Energy's statements by XBRL element
(`src/companies/tln/`), one of the physical chain's companies: what
generates the power.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl tln
cargo test -p equities --lib tln
```

## Who it is

An independent power producer in PJM, the grid of the mid-Atlantic. Its
largest plant is the Susquehanna nuclear station in Pennsylvania. In 2024
it sold the data-center campus beside it to Amazon, and it sells Amazon
the plant's power. Its gas plants are the rest; in 2025 and 2026 it
bought more (Freedom, Guernsey, Cornerstone). It went bankrupt in 2022,
emerged in May 2023 with fresh-start accounting, and registered its stock
with the SEC again in 2024.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "statements of operations" |
| Balance sheet | each quarter's end |
| Cash flows | the year to date |
| Revenue by kind | each quarter, the revenue note's "Summary of Disaggregation of Operating Revenues (Details)" (2024's 10-Qs), then "Schedule of Components of Operating Revenues (Details)" |
| Revenue by segment | each quarter, the segment note's "Segments and Reconciliation (Details)" |

From the reorganized company's first 10-Q (the quarter to June 30, 2024;
it filed none for the first quarter) to the latest cached (September 30,
2026): ten filings, every one read, no warnings. `generated.txt` reads
from 2024 (`since`). The cache also holds seven 10-Qs and a 10-K from 2015
and 2016, before Riverstone took the old Talen private: a different
company's books, with other elements and "statements of income" for a
title, left out.

Tested: capacity, energy and derivatives revenue add to revenue; fuel,
nuclear fuel and unrealized derivatives add to energy expenses; operating
income, income before taxes and net income follow; assets are liabilities
and equity; equity's parts add to Talen's own; the cash flows add to the
change in cash, and the year's starting cash and the change to the
period's end; revenue from contracts adds up by kind, and the kinds, and
the segments, add to revenue.

## Fresh-start accounting

The 2024 filings print the 2023 comparatives as a predecessor column (to
May 17, 2023) and a successor column (from May 18). The reader takes each
filing's own period, so neither 2023 column reaches a statement and no
filing went unread. The bankruptcy's lines (reorganization items, debtor
in possession financing, exit financing, prepetition debt repaid, warrants
repurchased) are fields because the 2024 filings print them for 2023; in
every statement read they are zero or absent. The glue's `labels` and
`elements` count the predecessor column's period (2023-05-17) as a date.

## Known gaps

- Expenses and the tax are signed as they add ("Income tax benefit
  (expense)"), not as costs: the tests add them.
- Equity, the item, is total equity including the noncontrolling
  interests (the reader takes the last of equity's elements); Talen's own
  is `total_stockholders_equity`, a field only where a minority held some
  (2024, and from 2026's second quarter).
- The minority's share of net income is printed as a "Less:" whose sign
  the report page doesn't mark; the test accepts either.
- Net income is tagged `ProfitLoss` in some filings, `NetIncomeLoss` in
  others, or both: two Option fields, the first quarter of 2026 having
  only the first and the third quarter only the second.
- Capacity revenue on the revenue page is two fields
  (`revenue_operating_revenue_capacity` from contracts, and
  `..._operating_revenues`), since both elements are the Revenue item;
  they are equal.
- The nuclear production tax credit and other revenue are one line in
  2024's 10-Qs (`nuclear_production_tax_credit_and_other_revenue`) and
  two from the 2024 10-K (`nuclear_production_tax_credit`,
  `other_income`). The 10-K's PTC used against federal income tax is a
  memo line, not revenue.
- The segment members were renamed in 2025's second 10-Q ("PJM Segment"
  and "All Other Segments" to "PJM" and "Other"): a field each, one line
  in the breakdown.
- The segment page's other lines (Adjusted EBITDA, operating expense,
  interest and capital spending by segment) come through too, Adjusted
  EBITDA twice per member in 2024's filings: thirty-odd fields, mostly
  empty, kept as read and not tested.
- Cash at the period's end is the beginning's element with the end's
  label, a field of its own with a long name.
- Megawatt-hours generated, capacity cleared in PJM's auctions, and the
  Amazon contract's terms are in the filings' prose and tables, not read.
