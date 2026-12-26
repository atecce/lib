# Working in parallel

Several tracks (agents or people) at once, each on its own branch and
worktree off `labor`, landed by rebase. Never a merge commit.

## A track

- Branch `par/<track>`, worktree `~/lib-wt/<track>`:
  `git -C ~/lib-equities worktree add ~/lib-wt/<track> -b par/<track> labor`
- Its own build directory, seeded by an APFS clone (near instant):
  `cp -c -R ~/lib-equities/target ~/lib-wt/target-<track>` and
  `CARGO_TARGET_DIR=~/lib-wt/target-<track>`
- Verify with `cargo test -p equities --lib --tests`, not a bare
  `cargo test` (which builds every example and the rest of the workspace).
- Caches (EDGAR filings, EPA, makers' releases) live outside every
  worktree and are shared; fetchers write a temporary file and rename it.
- Nothing is pushed from a track. The integrator rebases it onto `labor`,
  fast-forwards, pushes, and removes the worktree, the branch and the
  build directory. A track pairing lib and Mercury work uses the same
  `<track>` in both (Mercury's `~/mercury-wt/<track>`; its PARALLEL.md).

## Generated files

- `companies/*/filed.rs`, `sources/*_filed.rs`, `mentions_table.rs`: a
  conflict is resolved by regenerating (`perl perl/regenerate.pl
  <tickers>`, or the source's `perl/*_rs.pl`), never by hand.
- A change to a shared reader (`perl/Elemental.pm`, `literals.pl`) is a
  track of its own: it lands alone and regenerates everything; other
  tracks rebase onto it and regenerate their own.

## Shared files

- Lists (`mod` lines, data files) are one item a line, sorted, each
  item's doc on its own line (a module's own `//!` preferred); insert by
  sorted position, never "before" a neighbor, and end with a newline.
- Data files (`*.tsv`, `*.txt` in `src/`) are sorted by their key, with
  nothing depending on row order.
- Restructuring is a track of its own, landed when no other track is in
  flight (or after they've been rebased onto it).
