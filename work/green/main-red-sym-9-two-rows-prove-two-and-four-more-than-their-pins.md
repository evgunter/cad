---
id: main-red-sym-9-two-rows-prove-two-and-four-more-than-their-pins
kind: issue
title: Main red: two sym_9 rows prove two and four theorems more than their pins
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`crates/editor-core/tests/sym_9_retry_interval.rs`, both in the slow set, at ε 1e-9:

- `sym_9_the_brackets_leaf_needs_no_rung`: symbolic, numeric, retried, frozen `[1464, 2270, 0, 4]` against the pinned
  `[1462, 2272, 0, 4]`: two decisions that were numeric are proved.
- `sym_9_the_drive_writes_the_ladders_receipt`: 1597 theorems against the pinned 1593.

Measured on 2026-12-26 on main of about 23:00Z, with the change of `boxfinish/the-door-reads-the-early-form` in the tree and
with it switched off: the numbers are the same. Which change of main moved them is not traced. More is proved in both, so
nothing is lost by them.
