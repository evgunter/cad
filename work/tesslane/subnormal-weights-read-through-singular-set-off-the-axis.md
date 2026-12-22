---
id: subnormal-weights-read-through-singular-set-off-the-axis
kind: issue
title: a net whose weights are the least subnormals (5e-324, 1e-323) refuses ThroughSingularSet for a curve standing off the axis
status: open
opened: 2026-12-05
priority: P4
cost: E
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033), on the orchestrator's ruling.

## What

A quadratic net over `[0, 1]` with controls `(1, 0.5, 0)`, `(2, 0.6, 0.1)`,
`(3, 0.7, 0)` and weights `5e-324, 1e-323, 5e-324`, read as a projected
image on a cylinder chart about `z` (hand-built, as
`pcurve_cache::speed_net_rows`' `image` builds one):
`speed_bound(0, 1)` and `speed_bound(0.3, 0.6)` refuse
`NoSpeedBound::ThroughSingularSet`. The curve stands at least half a unit
from the axis. Its homogeneous controls underflow, so the restricted
controls at `Interval` round to a box that reaches the axis.

The refusal is sound and its cause is false: the mesh would name it
`SphereTrimShape { ThroughPole }` on a sphere. Only the least subnormals
do it: weights `1e-320, 3e-320, 2e-320` on the same controls answer, and
both reviews of PR 8033 found no other (none in 5,400 drawn nets with
weights over ±1 to ±20 decades; from about ±8 decades a net refuses
`NetUnbounded`, which is true of it).

Read on PR 8033's tree at a halving depth of 6 and not re-read at 20. No
door of the kernel mints such weights.

## What a fix owes

`NetUnbounded` for a part whose restricted controls lost their weights to
underflow, with this net as its row; or a sentence at `hull_levers` that
it is left.

