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
