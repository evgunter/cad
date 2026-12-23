---
id: the-flagged-census-does-not-finish-its-time-goes-in-source-scopes-path-resolver
kind: issue
title: geom-core's flagged_census::every_shipped_site_cites_a_ledger_row_that_exists does not finish on main: its time goes in source-scope's path resolver
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Found by READREACH's `readreach/one-view-of-ends` lane running geom-core's
slow set locally (2026-12-23).

**What it reads.** `geom-core::all`
`flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
(`crates/geom-core/tests/flagged_census.rs:645`), one binary (opt-level 0)
run alone over three trees, each run stopped by hand:

| tree | stopped after |
|---|---|
| main `35139514a2` | 80 s |
| PR 9946's head `8d43c80e37` | 100 s |
| `readreach/one-view-of-ends` `b4502c84b0` | about 54 min, 3,230 s of it CPU |

It is recorded at 0.41 s and 1.143 s
(`work/ciw/fast-set-tests-over-one-second-are-not-enforced.md`). That is
also why no PR gate shows this: the default filter leaves it out.

**Where it is.** A debugger's stack in the longest run repeats
`source_scope::Reader::head_in_node` and `Reader::path_from`, each called
from the other's closure, for the 25 frames read. That is the resolver
following imports from node to node.

**Not established:** which commit or which imports set it off, and whether
it is unbounded or only exponential.
