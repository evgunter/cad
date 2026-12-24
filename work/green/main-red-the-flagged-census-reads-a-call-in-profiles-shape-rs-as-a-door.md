---
id: main-red-the-flagged-census-reads-a-call-in-profiles-shape-rs-as-a-door
kind: issue
title: Main red (slow set): geom-core's flagged_census panics at profile's path/shape.rs, reading a call there as a door that cites its ledger row as an expression
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---

Read on PR 10081's gate (run 51448088853, "slow set"), whose diff touches
neither file. `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
panics (`crates/geom-core/tests/flagged_census.rs:487`):

> `crates/profile/src/path/shape.rs:1052`: a door's site cites its ledger
> row as an expression, not a string literal.

The line is `walk.done(walk.filled > filled);` in the PR's tree, a method
of `shape.rs`'s own walk that takes a `bool` and reads no ledger. Not
replayed on main alone.

**Likely cause, not traced:** the census keys a door by its name alone, so
some door or forwarding wrapper named `done` would make every `done(` call
a site. It misread `classify(` in the same way
(`work/green/main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-door-citing-an-expression.md`,
closed).

## Closed

`k_stats::supersede`, `step` and the one-sided doors take a site's reason as
`why: &'static str`, which the census's `row_like` read as a ledger row.
`curve_pair::span`'s `Walked::done(why)` forwards to `supersede`, so it read
as a wrapper named `done`, and every `done(` call in the tree as a site.
`NON_ROW_DOORS` now names the doors whose text is a reason. Behind it stood a
second red, a row in `solid_contain.rs` that cited no ledger row; it cites
F23. (ATTEMPTS, `attempts/one-sided`, PR 10499)
