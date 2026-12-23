---
id: main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-ledger-site-citing-an-expression
kind: issue
title: main red: flagged_census reads cone_pair_search's classify call as a door site citing its ledger row as an expression
status: closed
opened: 2026-12-03
closed: 2026-12-05
priority: P1
cost: C
---


Found by EMBEDCORNER's `embedcorner/past-corner` (PR 8075), whose
edit to `crates/geom-core/src/predicate.rs` (a doc line) sends
geom-core's slow set onto the PR. Kernel job on head `8366843089`,
merge ref onto main `be5f1d42cf`:

`geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
panics at `crates/geom-core/tests/flagged_census.rs:487`:
`crates/topo/src/boolean/section_cert/cone_pair_search.rs:1102: a
door's site cites its ledger row as an expression, not a string
literal`. That line is `let sec = classify(` in `check`
(`cone_pair_search.rs`, unchanged on main since `704dec7567`,
2026-12-02), which PR 8075 does not touch. So the row is red on main
wherever it runs; it is in the slow set, so only a PR touching
geom-core, or the nightly, sees it. The class is CIW's
`tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site`.

## Closed

Duplicate of `main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-door-citing-an-expression`. It was greened there by `green/census-batch`, which renamed `k_stats::margin_watch::note`'s `predicate` parameter to `name`.
