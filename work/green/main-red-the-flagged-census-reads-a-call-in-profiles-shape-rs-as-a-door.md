---
id: main-red-the-flagged-census-reads-a-call-in-profiles-shape-rs-as-a-door
kind: issue
title: Main red (slow set): geom-core's flagged_census panics at profile's path/shape.rs, reading a call there as a door that cites its ledger row as an expression
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Read on PR 10081's gate (run 51448088853, "slow set"), whose diff touches
neither file. `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
panics (`crates/geom-core/tests/flagged_census.rs:487`):

> `crates/profile/src/path/shape.rs:1052`: a door's site cites its ledger
> row as an expression, not a string literal.

The line is `walk.done(walk.filled > filled);` in the PR's tree, a method
of `shape.rs`'s own walk that takes a `bool` and reads no ledger.
Replayed on main alone at ε 1e-6 (2026-12-24): it fails at 99b8b2679d
(`shape.rs:1052`) and at 616e9c61d4 (`shape.rs:1074`), with the same
message.

**Cause, read off the source (not replayed):** PR 9931 (`f770efc109`) gave
`Span::done` in `crates/geom-brep/src/curve_pair/span.rs` a parameter
`why: &'static str`, which it hands to `k_stats::supersede`. The census takes
every `pub` fn of `k_stats` with a text parameter for a door that cites a
ledger row (`row_like`, `home_doors`), so it reads `supersede`'s `why` as a
row. `done` forwards it, so `done` is a door too, and a forwarding door is
keyed on its name alone: every `done(` call becomes a site, `Walk::done(bool)`
in profile's `shape.rs` among them. Nothing in profile changed to cause it.
The nightly of 2026-12-24 (run 51517239357, at `b5f71c32d3`) fails the same
way at every ε, at `shape.rs:1074`.

`why` is an argument and no row, so `NON_ROW_DOORS` in the census should name
`supersede`, and any other fn of `k_stats` that takes a `why`. The census
stops at its first panic, so it may have more to say after that.

It misread `classify(` in the same way
(`work/green/main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-door-citing-an-expression.md`,
closed).
