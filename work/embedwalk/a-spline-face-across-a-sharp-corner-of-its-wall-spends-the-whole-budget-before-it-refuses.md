---
id: a-spline-face-across-a-sharp-corner-of-its-wall-spends-the-whole-budget-before-it-refuses
kind: issue
title: A spline face across a sharp corner of its wall spends the embedding question's whole budget before it refuses
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` refuses a face that lies across a corner its closed
spline wall turns at the closing line, past about a right angle. It gets there
by splitting until its pairs are gone: `Budget { stop: Depth }` with every pair
spent. On `topo::test_support::barrel_solid_closed_in` over `barrel_moved(1.0,
[(1, (0.4, 0.35)), (16, (0.4, -0.35))])`, cut at 0.3 and 0.7, the face across
the 117° corner takes 2,047 splits at a budget of 2,048. Where 82° is
`Embedded` it takes 104. The shipped budget is 65,536 pairs
(`CAVITY_MAX_CELL_PAIRS`, `crates/topo/src/shell.rs`), and a user of a door that
asks the question waits for all of it.
@@TIME@@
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

The body above refuses within a few dozen splits, naming the corner, and the
walls at 44° and 82° are still `Embedded`.
