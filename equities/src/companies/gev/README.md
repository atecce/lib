# GE Vernova (GEV)

Notes from 2026-12-26: GE Vernova's statements by XBRL element
(`src/companies/gev/`), one of the physical chain's companies: what
generates the power and what carries it.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl gev
cargo test -p equities --lib gev
```

## Who it is

General Electric's energy businesses, spun off on April 2, 2024 and listed
on the New York Stock Exchange as GEV. Three segments: Power (gas
turbines, the largest; nuclear, hydro, and steam, a unit of its own
through 2025), Wind (onshore, offshore, and LM Wind Power's blades, a
unit of its own through 2025) and Electrification (transformers,
switchgear, grid systems and their software).

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "statement of income (loss)" |
| Balance sheet | each quarter's end, "statement of financial position" |
| Cash flows | the year to date |
| Revenue by segment and business unit | each quarter, the segment note's "Segment Revenue by Business Unit (Details)" |

From its first 10-Q (the quarter to March 31, 2024, filed after the
spin-off) to the latest cached (September 30, 2026): eleven filings, every
one read, no warnings. The statements' titles are GE's, not the usual
"statements of operations" and "balance sheets", so `generated.txt` names
them rather than `@statements`.

Tested: equipment and services add to sales; sales less cost of sales is
gross profit; operating income, income before taxes and net income follow;
assets are liabilities and equity (GE Vernova's and the minority's); the
cash flows add to the change in cash; the segments, and the business units,
add to revenue.

## Known gaps

- Its first 10-Q (the quarter to March 31, 2024) is GE's carve-out,
  "combined" statements from before the spin-off, with a net parent
  investment of $9.7 billion in place of common stock and retained
  earnings; the filings through the 2025 10-K are "consolidated and
  combined", that line zero.
- Equity, the item, is total equity including the noncontrolling
  interests (the reader takes the last of equity's elements); GE Vernova's
  own is `total_equity_attributable_to_ge_vernova`.
- The minority's share of net income is printed as a deduction whose sign
  the report page doesn't mark; the test accepts either.
- The cash at each period's end is a field per wording ("as of March 31",
  "as of June 30", and so on), since the label carries the date.
- The business units were regrouped in 2026: Steam Power and LM Wind
  Power are no longer their own; Electrification's Grid Solutions, Power
  Conversion, Electrification Software and Solar & Storage became Power
  Transmission, Grid Systems Integration, Power Conversion & Storage and
  Grid Automation & Software (the 2025 10-K already merging the second
  and fourth): no unit's series spans the change, the segments' do.
- "&amp;" in a member's name becomes `_amp_` in its field
  (`revenue_power_conversion_amp_storage`).
- Segment EBITDA (its segment profit measure) isn't read: its page changed
  shape with the 2024 segment disclosure rules, from a table by segment to
  segment expenses and a reconciliation, and the reader gives it seventy
  fields, mostly empty.
- Orders and backlog (remaining performance obligations) aren't read yet.
