---
id: main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-door-citing-an-expression
kind: issue
title: Main red: geom-core's flagged_census panics at cone_pair_search.rs's classify call, reading it as a door that cites its ledger row as an expression
status: closed
opened: 2026-12-03
closed: 2026-12-05
priority: P1
cost: E
---



Filed by GERM's `[sizes]` S5 lane (`germ/sizes-s5`, PR 8072), whose
hosted kernel job ran geom-core's tests and read this red. Replayed red on
a clean `origin/main` worktree at `140aaa45e`.

## Measured

`crates/geom-core/tests/flagged_census.rs`
`every_shipped_site_cites_a_ledger_row_that_exists` panics:

> `crates/topo/src/boolean/section_cert/cone_pair_search.rs:1102`: a
> door's site cites its ledger row as an expression, not a string
> literal.

Line 1102 is `check`'s call `classify(&cone, partner, &reach,
region_of(k), …)`. The census reads `classify` as a ledger-row door
(`flagged_census.rs`, the `Arg::Other` arm), and its cited argument is
an expression. The file's last change is S4's (PR 8014,
`2ca385839`); whether the census or the call moved is not traced.

## What a fix has to supply

Either the census resolves which `classify` this is (a fn of the same
name that is not a door), or the site's row is cited as a literal.

## Closed

The census misread a parameter. `k_stats::margin_watch::note` (`pub(super)`, under `test-support`) took the predicate name as `predicate: &'static str`. `row_like` excludes only a parameter spelled `name`, so `note` read as a ledger-row door of the home. `classify_quoting(name, …)` hands its `name` to `note`, so it read as a forwarding wrapper; `k_stats`'s private `classify(name, …)` hands its `name` to `classify_quoting`, so it did too. A wrapper is keyed on its name alone, so every `classify(` call in the tree read as a site, and `cone_pair_search.rs`'s `check` (its section classifier, `classify(&cone, …)`) failed on an expression at argument 0.

The arrival is commit `54e7f8eaf7` (S3b fix F3, the margin watch), which reached main by PR #8015 (`germ/sizes-s3b`).

`green/census-batch` renames `note`'s parameter to `name`, the predicate-name spelling the census already reads as no row. No door table moved. Verified green on the branch by probe run 47580470802. The duplicate row `main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-ledger-site-citing-an-expression` is closed into this one. A note is on GERM's log.
