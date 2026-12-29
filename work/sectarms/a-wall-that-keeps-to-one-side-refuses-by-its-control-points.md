---
id: a-wall-that-keeps-to-one-side-refuses-by-its-control-points
kind: issue
title: A cut along an edge whose spline wall keeps to one side of the face refuses SideTurns where its control points beside the edge stand on both
status: open
opened: 2026-12-28
priority: P2
cost: M
---

`spline_wall_inside` (`crates/topo/src/boolean/slit.rs`) reads which side of
a planar face a spline wall leaves its edge to from the wall's control points
beside the edge. One sign of all their heights shows one side. A wall that
does keep to one side may have a control point past the plane, and is refused
`EdgeInFace { SideTurns }`.

The pose, from the review of PR 11663, the same at ε 1e-9, 1.37e-12 and 1e-6:
the block `x` −3 to 1.4, `y` ±3, `z` −1 to 3, less a loft of three sections
at `z` 0, 1 and 2: the square of half-width 1 with one side an arc of bulge
−0.2, the square of half-width 1.4, and the first again with bulge 0.2. The
wall stays at `x` ≤ 1.2, and its arc's control point is at `x` = 1.4167. At
bulge 0.1 it builds. A loft of two sections with bulge 0.2 refuses, and so
does a waist with bulge −0.21.

The refusal is safe: a mixed row says nothing of the wall. A cure tightens
the row until it does: knots put into the net along the edge bring its
control points to the wall, and a wall that keeps clear of the plane by more
than the band is then shown to in a bounded number of them. One that does
turn has a point of its derivative across the edge on each side, which
answers the other way.
