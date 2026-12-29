---
id: a-spline-face-across-a-sharp-corner-of-its-wall-is-split-to-the-floor-before-it-refuses
kind: issue
title: A spline face across a sharp corner of its wall is split to the floor before the embedding question refuses it
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` refuses a face that lies across a corner its closed
spline wall turns at the closing line, past about a right angle. It gets there
by splitting to its floor, `Budget { stop: Depth }`. On
`topo::test_support::barrel_solid_closed_in` over `barrel_moved(1.0,
[(1, (0.4, 0.35)), (16, (0.4, -0.35))])`, cut at 0.3 and 0.7, at the shipped
budget of 65,536 pairs (`CAVITY_MAX_CELL_PAIRS`, `crates/topo/src/shell.rs`),
optimised, `f64`, ε 1e-9:

| asked | the wall with no corner | with the 117° corner |
|---|---|---|
| the face across the line | `Embedded`, 42 splits, 0.3 s | refused, 18,900 splits, 14.8 s |
| the whole solid | `Embedded`, 789 splits, 3.6 s | refused, 19,576 splits, 20.2 s |

Before PR 10576 the walk stopped after 176 splits, at a false `Crosses`.

## Why no split helps

The one-to-one arm (`injective::monotone`) holds on a rectangle where the
chart's partials all lie within a half space of one frame. On the line the wall
has two `S_u`, one on each side, and past a right angle on a wall that bulges
they lie in no such half space, however small the rectangle. A cell that holds a
piece of the line is one, whatever its size. So the answer is known at the first
cell that holds the line and whose two sides are read there.

## Fix

Where a spline face's window holds a line that its net is not C¹ across (a
seam between two laps, on the repeated net), read the two sides' partials on it
at a point: where they fail the arm by themselves, refuse at once, naming the
line. The refusal is the same; only its price goes. `chart_normal_at`
(`crates/geom-brep/src/dihedral_side.rs`) reads how far the normals part there,
which is near to what is asked but not the same: the arm fails by `S_u` and
`S_v` together.

Not needed if no face may lie across such a corner
(`work/topo/a-corner-at-a-closed-charts-closing-line-is-cut-by-no-door-and-refused-by-no-tier.md`).

## Done when

The face above refuses within a few dozen splits, naming the corner, and the
walls at 44° and 82° are still `Embedded`.
