---
id: part-distance-searches-a-spline-foot-by-its-own-rule-across-a-seam
kind: issue
title: The parts' distance searches a spline's foot and carries it across a seam by its own copy of the projection's rule
status: open
opened: 2026-12-24
priority: P2
---

Found by the review of PR 10397, which gave the projection one rule for a
seam (`geom::NurbsSurface::project_across`). By reading; not driven.

`Feet::search` (`crates/topo/src/clearance/part_distance.rs`) finds a spline
foot by a Newton of its own (`settle`) and carries it across a seam by a rule
of its own (`Feet::across`): a search that ends on a side of the domain goes
on from the opposite side, and the nearer foot is kept. A search that starts
beside a seam and ends inside the domain is not run from the other side. So
at a seam that is a crease the foot may be read on the wrong branch, which is
the case PR 10397 found and mended in `project`. The search does go on to its
next starting place while its foot is farther than the level.

Nothing here is certified from the foot (`chart_place`'s docs), so what a far
one should cost is a head or a reading cut short, and no wrong answer. That
is argued from the docs too.

It was left out of PR 10397 because it runs in enclosures over places cached
for the head, and `project_across` runs at the caller's scalar over a
translated net.

## Done when

The search takes its rule from `project_across`, or a row at a creased seam
(a teardrop's trailing edge, 20 degrees inside) shows its foot on the nearer
branch.
