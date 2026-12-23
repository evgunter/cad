---
id: main-red-the-flagged-census-does-not-end-since-pr-9245
kind: issue
title: The flagged-door census does not end on main since PR 9245: it took 12 s on the merge before
status: open
opened: 2026-12-23
---

Found by PCERT's closed-seam unit while running the slow set.

## What

`geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
(`crates/geom-core/tests/flagged_census.rs`) does not end. It is in the slow
set, so no fast run shows it.

One binary (its test code is main's; only the tree it reads was changed) was run
over main's merges in turn:

| tree | result |
|---|---|
| `0a15a2f8b` | passes, 12 s |
| `55400eaad`, the merge before PR 9245 | passes |
| `10324d64a`, PR 9245's merge | stopped at 45 s |
| `8247333d9` | stopped at 100 s |
| the closed-seam branch, which merges `8247333d9` | still running at 21 min, one core busy |

## Not known

Whether it loops or only grows steeply, and which file of PR 9245 does it. The
census follows an import that stays in its file to the one that leaves it
(`source_scope`), which is where a cycle would show first.
