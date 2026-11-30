# The device's cache: which companies it keeps

The apps keep companies in a local store (SQLite: atecce/optimates' data/sqlite), read
before anything else. A company not there comes from `atec.pub` if it's up
(a cache of what the batch jobs fetched, so the devices don't ask the
authorities for the same filings again), else from the sources themselves,
and is written into the local store either way. The store can't keep every
company it has ever been asked for, so this is how it decides what to
drop, without asking anyone to pick favorites.

## What's kept, and what goes

- **The unit is an issuer:** a company that files (Apple, CIK 320193), with
  its filings, facts and its listings' prices, kept or dropped whole.
  Tickers resolve to it (BRK-A and BRK-B are one issuer).
- **A budget:** the store's size on disk. Under it, nothing goes. Over it,
  issuers are dropped, lowest rank first, until it's under again. The
  budget is a setting; the default is generous (a few hundred megabytes,
  about a hundred companies with their prices).
- **Every visit is recorded:** opening a company's screen, on the device,
  in the local store (a table of its own: these are the device's habits,
  not observed data, so they aren't in `equities::schema`). Refreshing in
  the background, or reading a company for a panel (an industry's
  medians), isn't a visit.

## The rank: LRU-2

Plain least-recently-used ranks by the last visit, so one afternoon of
browsing twenty companies would push out the five visited every week.
LRU-2 (O'Neil, O'Neil and Weikum, 1993) ranks by the **second-most-recent**
visit instead:

- A company visited once has no second visit: it ranks lowest, oldest
  first, and is the first to go.
- A company visited twice or more ranks by when it was visited the time
  before last: one returned to regularly ranks high, however long ago the
  one-off visits around it were.
- Ties go to the larger issuer, so the fewest are dropped.

So favorites come up on their own: whatever has been come back to, kept;
whatever was glanced at, gone first.

## Favorites, and the pin

A company is **kept** when it has two or more visits and is within the
budget at its rank: the companies the cache would drop last. The app shows
this on the company's pin, highlighted when the cache has picked it up.
Nothing needs marking; the highlight says the cache noticed.

The pin can also be changed by hand:

- **Unmark a highlighted pin** to mark the company for deletion: it goes
  first the next time the store is over budget, whatever its visits, and
  its pin stays plain until it's marked again.
- **Mark a plain pin** to keep the company whatever its rank: it's never
  dropped, and its size counts against the budget like any other.

Marks are rare by design: the rank does the work, and a mark only
overrules it. They're kept with the visits, on the device.

## Where it's done

The rule is pure Rust in `equities` (no files, no database): given each
issuer's last two visits, size and mark, and the budget, which issuers to
drop and which are kept. The local store records the visits and marks and
deletes what the rule says; the app draws the pins from "kept" and marks.
The same rule, so the same answer, on every device.
