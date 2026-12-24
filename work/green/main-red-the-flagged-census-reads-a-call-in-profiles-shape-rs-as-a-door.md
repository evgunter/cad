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

**Likely cause, not traced:** the census keys a door by its name alone, so
some door or forwarding wrapper named `done` would make every `done(` call
a site. It misread `classify(` in the same way
(`work/green/main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-door-citing-an-expression.md`,
closed).
