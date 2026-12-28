---
id: main-red-the-flagged-census-reads-the-sym-questions-proved-as-a-door
kind: issue
title: Main red (slow set): the flagged census takes a one-argument proved in sym/question.rs for a door
status: closed
opened: 2026-12-26
closed: 2026-12-27
---

`geom-core`'s `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` stops on main with
"crates/geom-core/src/sym/question.rs:201: `proved` call with fewer than 3 arguments"
(`crates/geom-core/tests/flagged_census.rs:481`). The call is a helper of that name in a unit test, whose
one argument is an expression, and no site of the ledger. Seen in PR 11125's hosted slow set (job
160428425991, 2026-12-26); `question.rs` was last changed on main on 2026-12-24 (915a71b807d), and that PR
does not touch it. No bisect was run.

**Done** when the census passes over it, by the helper's name or by the reader's rule for test code.

- 2026-12-26 — The census reads past that call now and still stops, on PR 10386's merge with
  `04eeb5c3625` (job 160617126287): "F36 does not state `**Kind: spelling.**`, which a door that cites it
  says", twice. Main's `docs/predicate-dimension-audit.md` has no kind line under F36, and
  `geom-brep/src/intersect/conic_arc.rs` cites it through `k_stats::respell`; that PR touches neither.
  (CURVE)

## Closed (2026-12-27)

The census reads past that call, and F36 states its kind.
