# Eaton (ETN)

Notes from 2026-12-26: Eaton's statements by XBRL element
(`src/companies/etn/`), one of the physical chain's companies: what
carries the power from the grid to the rack.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl etn
cargo test -p equities --lib etn
```

## Who it is

A power management company: switchgear, power distribution units,
busway, circuit breakers, uninterruptible power supplies and transformers
for data centers, utilities, buildings and factories; with them aerospace
components and vehicle drivetrains. Its segments in 2025: Electrical
Americas, Electrical Global, Aerospace, Vehicle and eMobility; from 2026
the last two are Mobility. An Ohio company for a century, Eaton Corporation
plc has been domiciled in Ireland since November 30, 2012, when it bought
Cooper Industries (itself an Irish plc) and the new parent took both.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "Consolidated Statements of Income" |
| Balance sheet | each quarter's end, "Consolidated Balance Sheets" |
| Cash flows | the year to date, "(Condensed) Consolidated Statements of Cash Flows" (anchored) |

From the 10-Q for the quarter to June 30, 2015 to the latest cached
(September 30, 2026): 46 filings, every one read, no warnings.

Tested: sales less costs, interest, other expense and the one-off lines is
income before taxes; net income and Eaton's own follow; Eaton's equity and
the noncontrolling interests are total equity, and its parts add to
Eaton's where the page prints them; assets are liabilities and equity; the
cash flows add to the change in cash, and the year's start and the change
to its end.

## Where it starts, and why

Filings under this CIK (1551182) start with the plc. Its first 10-Q, for
the quarter to September 30, 2012, was filed before the Cooper deal
closed, when the plc was a shell with no sales and a shareholders'
deficit: not Eaton's books. Its 2012 10-K is the first with them, the old
Ohio Eaton Corporation its predecessor, so the plc's statements carry
Eaton's history (2010 and 2011 beside 2012) with no break.

The reader can't read the plc's filings from the 2012 10-K to the 10-Q for
March 31, 2015, though; `generated.txt` starts at June 30, 2015
(`since`):

- Their pages say "(USD $) In Millions" in the title, where the newer
  ones say "$ in Millions": Elemental.pm's scale looks for the latter
  only, so the figures come through in millions, not dollars.
- The 2014 10-K's and the first 10-Q of 2015's pages (the viewer's
  version 2.4.1.9) put each element's name in a hidden span inside its
  figure's cell ("$ 22,552us-gaap_SalesRevenueNet"): no figure reads, and
  the statements come through empty.

Both are the shared reader's, not fixed here. With them fixed, the 2012
10-K to March 2015 (ten filings) would read with `since` 2012-12-31; the
Q3 2012 shell 10-Q would still be left out.

## Not read: revenue by segment

The segment note's pages aren't in the cache for any filing: only the
statements' (R1.htm to R8.htm or so) are. Its "Business Segment
Information (Details)" page would be R60.htm of 0001551182-26-000040 (the
10-Q to September 30, 2026), R117.htm of 0001551182-26-000007 (the 2025
10-K), R120.htm of 0001551182-24-000006 (the 2023 10-K), R114.htm of
0001551182-19-000045 (the 2018 10-K) and R47.htm of 0001551182-15-000018
(the first filing read); the page's short name changes ("Business Segment
Information (Details)", "Business Segment and Geographic Region Information
- Business Segment Information (Details)", "BUSINESS SEGMENT INFORMATION -
Schedule of Business Segment Information (Details)"). The segments
changed too: Electrical Products and Electrical Systems and Services
before Electrical Americas and Electrical Global, Hydraulics until its
sale, and from 2026 Mobility, the Vehicle and eMobility segments together,
which Eaton announced in January 2026 it would spin off. A
`filed_segments.rs` waits on the pages. The 2025 10-K's own document
(etn-20251231.htm, its inline XBRL) is cached and tags sales by segment
(`etn:ElectricalAmericasSegmentMember` and the rest) for 2023 to 2025, but
it is one filing, and the reader reads report pages.

## Known gaps

- Net interest is one line, "Interest expense - net", under three
  elements: `InterestIncomeExpenseNet` (`net_interest_income`, to June
  2024, an expense despite its item's name), `InterestExpenseOperating`
  (`interest_expense_operating`, September 2024 to June 2025) and
  `InterestExpenseNonoperating` (`interest_expense`, from September 2025).
  Fields of their own; the test takes whichever is there.
- "Other income - net" (some filings) and "Other expense (income) - net"
  (others) are one element, `other_income_net`, always an expense as
  filed: the test subtracts it.
- `gain_loss_related_to_litigation_settlement` is "Litigation settlements"
  to 2016 and "Arbitration decision expense" from 2018: the $275 million
  arbitration decision of the quarter to September 30, 2018, an expense.
- Gains on businesses sold: the quarter to September 30, 2017's $1,077
  million "gain on sale of consolidated subsidiary and remaining
  investment in joint venture" (the year Eaton formed its transmission
  joint venture with Cummins) is
  `deconsolidation_gain_or_loss_amount` in its 10-Q and
  `gain_loss_on_sale_of_business` in the 2017 10-K; the later sales
  (Lighting and Hydraulics among them) the latter.
- Net income is `ProfitLoss`; Eaton's own is `NetIncomeLoss`; the
  minority's share ("Less net income for noncontrolling interests", in
  2016 to 2019 sometimes "net loss") is printed negative, so added.
- Equity, the item, is total equity including the noncontrolling
  interests (the reader takes the last of equity's elements). Eaton's own
  is one element under two wordings: "Eaton shareholders' equity" in the
  10-Qs to September 2018 (`eaton_shareholders_equity`), which print no
  parts, and "Total Eaton shareholders' equity" in the 10-Ks and every
  filing from 2019 (`total_eaton_shareholders_equity`), under its parts.
- The balance sheet of March 31, 2021 has no cash: the filing's page
  leaves the current column's cell blank (it tags December 31, 2020's
  only). Assets still add up.
- Deferred taxes come under several elements as the filings change them
  (`deferred_income_tax_assets`, `deferred_tax_assets_net_noncurrent`,
  `deferred_tax_liabilities_noncurrent`, `deferred_income_tax_liabilities_net`).
- The cash flows' cash is cash alone to June 30, 2020, then cash with
  restricted cash: different fields, the end each by its label. From 2020
  to 2022 the change in the cash of businesses held for sale is a line of
  its own, added.
- Amended 10-Ks aren't read; Eaton filed none in this range.
- Orders, backlog, and data-center sales (the share of Electrical
  Americas' that goes to data centers) are in the results releases and
  the 10-Ks' prose, not read.
