---
id: main-red-ledger-row-f105-states-a-picks-kind
kind: issue
title: Main red (slow set): ledger row F105 states a pick's kind, and no pick cites it
status: open
opened: 2026-12-29
priority: P1
---


`geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
fails on main (run 2026-12-29 over PR 11018's branch with main merged, which
touches neither file):

```
the ledger:
F105 states `**Kind: search.**` and no door that says so cites it
```

F105 (`docs/predicate-dimension-audit.md`) came with `5037227edf`. Its one site is
`k_stats::check_unlogged` in `ends_square` (`crates/topo/src/shell.rs`). The census
keeps `Kind:` for the rows that a pick's doors cite (`kinds_unmatched`), and
`check_unlogged` is none.

Likely fix: F105 leaves out its `Kind:` line, as the other rows of
`check_unlogged` do.
