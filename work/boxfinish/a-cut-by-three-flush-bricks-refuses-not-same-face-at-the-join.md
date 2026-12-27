---
id: a-cut-by-three-flush-bricks-refuses-not-same-face-at-the-join
kind: issue
title: A cut by three flush bricks, two of which cover the block's top half, refuses Join(NotSameFace)
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Measured**, on main `d2adb32702` and on PR 11872 alike. The block `[3, 4] × [3, 4] × [2, 4]` cut by one body of the
bricks

- `[0, 4] × [3, 4] × [3, 4]`,
- `[0, 3] × [0, 4] × [2, 4]`,
- `[2, 4] × [2, 3] × [1, 3]`

refuses `Join(BooleanJoin(Euler(NotSameFace)))`. The answer is the block's lower half, of volume 1. With any one of the
three left out the cut builds, at its right volume. All corners are whole numbers, so nothing is near the tolerance.

Drawn by `a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`) at `CAD_FUZZ_EFFORT=1500
CAD_FUZZ_SEED=0x543e075986ae2f27`. That row lets only an intersection refuse `Join`, so it goes red at a seed that
reaches this. Not traced.

## Done when

The cut builds, and has a row.
