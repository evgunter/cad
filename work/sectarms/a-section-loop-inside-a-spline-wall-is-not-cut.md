---
id: a-section-loop-inside-a-spline-wall-is-not-cut
kind: issue
title: A plane whose section closes in a loop inside one spline wall refuses, at the split and at the boolean
status: open
opened: 2026-12-24
priority: P2
cost: H
---

A round loft (radii 1, 1.4, 1 at z = 0, 1, 2, degree 2) cut by
`x + y = 1.838`, near its belly, at ε 1e-9: the section is one closed
curve inside one wall and meets none of its edges.

- The split refuses `SplitReduceError::WallSection { why: InnerLoop }`
  (`splitting::wall_runs`), since no null edge starts the loop.
- The boolean refuses `FallbackExtentUnsupported`, "a closed loop interior
  to both faces, … cutting it in is not built".

A loop a face's boundary does not meet is cut in as a new ring, which
neither engine does for a spline wall. The section value also mints no
carrier for one yet (`CarryRefusal::Unminted(NoCarrier::ChartLoop)`).

## A ball inside one wall refuses the same way (2026-12-25)

`subtract` and `intersect` of the lofted cylinder (radius 1, height 2, four
quarter walls joined at 0°, 90°, 180° and 270°) and a ball whose section is
one closed curve inside one wall refuse with that same
`FallbackExtentUnsupported`, at ε 1e-9. Three poses, the ball's centre in
cylindrical coordinates:

| ball | centre (radius, angle, z) |
|---|---|
| 0.3 | 1.1, 45°, 1.03 |
| 0.3 | 0.9, 135°, 1.03 |
| 0.3 | 1.1, so far round that the ball clears the joint at 0° by 1e-3 rad, 1.03 |

Not every such ball refuses: the 0.3 ball at 1.1, 135° and the one at 0.9,
45° build and hold their volumes. What tells them apart is not traced. A
ball whose section crosses a joint built at every pose tried.

## Two lofts, a loop beside an open arc (2026-12-29)

The pair of walls meets in a closed curve inside both **and** in an open arc
elsewhere, and all three operations refuse `CurvedPairUnsupported` at
`InteriorLoopGuard`, in 5 s in release (ε 1e-9, PR 11582). A is five squares of
half-width 1 at `z` 0, 0.5, 1, 1.5 and 2, quadratic, the side `x = 1` bulged by
0.4 (its tangent of a quarter of the arc) at `z` 0.5 and 2 and straight at the
rest. B is a block with walls that are splines, `x` 1.2 to 3.2, `y` −2 to 2 and
`z` −1 to 3.
