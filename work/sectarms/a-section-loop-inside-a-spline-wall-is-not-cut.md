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

- The split refuses `SplitReduceError::WallSection { why:
  Carry(Refused(Unminted(ChartLoop))) }`: the section value mints no seat
  for a loop closed inside the chart.
- The boolean refuses `FallbackExtentUnsupported`, "a closed loop interior
  to both faces, … cutting it in is not built".

Were the loop carried, the split would refuse it by
`WallSectionFault::InnerLoop` (`splitting::wall_runs`), since no null edge
starts it: a loop a face's boundary does not meet is cut in as a new ring,
which neither engine does for a spline wall.
