---
id: a-folded-run-with-no-tie-and-no-slit-refuses-every-op
kind: issue
title: A ring run that folds back on itself with no tie and no slit is reached through public doors, and all six ops refuse
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the second review of PR 10104 (its fuzz, seed 6436).

## What

`join::fold_record` orders a ring run that goes back along its own chord
by a tie or by a glued slit. A run with neither has no record to order it,
and refuses `JoinDesync` ("a ring run that folds back on itself passes no
tie and no slit to order it"), the voice of a kernel bug. That arm is
reached through public doors:

- `x` is three wedges and a pyramid along one line, `y` a slab with a face
  through that line, united with a fourth wedge;
- `x ∪ y`, `x ∖ y`, `x ∩ y` and the three the other way round all refuse
  there. Before PR 10104 the same six refused `JoinDesync` "ring-run
  winding is degenerate (zero enclosed area)", so nothing that built is
  lost.

Red scene: `FROM=6436 TO=6437` of
`fuzz_ops_along_one_line::lumps_against_flush_slabs` (`crates/topo/tests/`).

A smaller one: `FROM=10091 TO=10092` of `slit_slabs_against_slit_slabs`
there. A slab less a wedge under the line over `x ∈ [0, 0.5]`, united with
a wedge over it on the same span, against a slab standing on the first and
less a wedge over `x ∈ [1, 1.5]`: both unions refuse so.

## Owed

Which fact says what side such a run's sliver is on: whether the reduction
holds it and drops it, or never records it. Then the join orders the run by
that record, or the operation refuses before the join, in words that are
not a kernel bug's. The scenes are a fuzz's, so the least one that shows it
comes first.
