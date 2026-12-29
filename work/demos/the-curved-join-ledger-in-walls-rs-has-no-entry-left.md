---
id: the-curved-join-ledger-in-walls-rs-has-no-entry-left
kind: issue
title: walls.rs keeps join_wall, JoinStop and CURVED_JOIN_STOPS for curved joins that all build, and a test reads a closed row for them
status: closed
opened: 2026-12-26
priority: P4
cost: E
closed: 2026-12-26
branch: demos/small-scenes
---


`demos/tour/src/walls.rs` has `join_wall`, `JoinStop`, `UMBRELLA` and
`CURVED_JOIN_STOPS`, which tie each curved demo join that refuses to the
tracker rows it waits on. Every one of those joins builds now:
`CURVED_JOIN_STOPS` is empty, nothing calls `join_wall`, and the umbrella
row (`work/splice/curved-demo-joins-build.md`) is closed with an empty
`blocked_on`. What is left is `demos/tour/tests/walls.rs`, which holds
one empty set to the other, and goes red when the closed row's directory
is deleted.

Delete the four, their test file, and the module doc's paragraph on them.
`demos/tour/src/lily.rs`, `wall8_measures`, names `CURVED_JOIN_STOPS` and
the umbrella in a panic's text, so that goes with them. `wall` itself
stays: `lily` calls it. `probe`, the function that the two share, goes
into it, and its `note` parameter goes, since only `join_wall` fills it.

## Closed

The four are gone, with their test file and the doc's paragraph, and `wall` holds what `probe` did. A panic of `lily.rs`'s `wall8_measures` now asks for the probe to be derived again and a row filed with SPLICE.
