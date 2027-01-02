---
id: a-spline-face-whose-boundary-row-collapses-to-a-point-has-no-singular-row
kind: issue
title: a spline face whose boundary row collapses to one point lists no singular point, so its lattice CDT can join that point to two nodes of one column
status: closed
opened: 2026-11-17
priority: P3
cost: M
closed: 2026-12-24
branch: loftmatch/point-rim
---


Found by PR 7049's §5 sweep (`a-cone-face-met-on-its-axis-meshes-a-triangle-wound-against-it`).

## The shape

The T1 triangle was a corner at a chart's singular point and two
corners on one column through it, on a ruled chart triangulated in its
raw chart: three points of one straight line. The chart lane's analytic
arms cannot make it (the cone triangulates in its development, where a
ruling is an exact line through one apex point). The spline arm
triangulates in the lattice plane (`trimmed::CdtPlane::Lattice`) and
lists no singular points (`ChartRow::Spline`), so a NURBS face whose
boundary row collapses to one point (a spline cone or a spline pole)
would put that point on every column, and a triangle of that point and
two nodes of one column is possible. Whether it is of no area depends
on the column being straight; a degree-1 ruled spline's is.

## Not measured

No body is known. The grep of `crates/mesh` and `crates/geom-brep` for
collapsed or degenerate spline rows, spline poles and spline apexes
found no fixture, door or row building one. It did not search the doors
most likely to make one: STEP import (a `B_SPLINE_SURFACE` with a
degenerate edge) and loft (a section shrunk to a point). `[mesh.winding]`'s
refusal at the join is the backstop if one arrives. The settling run is
a body from either door, meshed, with its triangles' corners read.

## Closed (2026-12-24, LOFTMATCH, `loftmatch/point-rim`)

The loft builds such a wall now (a side to a corner of the next section),
and it refused `UnresolvedWinding` at δ = 1e-2 as this row predicted: the
apex and two nodes of one column. A spline face that is affine in `v` with
a collapsed `v` row triangulates in the cone's development
(`trimmed::CollapsedSides::apex_row`), where a column is a ray. It has a
certificate of its own (`NurbsCellGrid::cert_about`), since the chart
box's charges a triangle for its reach along the rulings. Rows:
`trimmed_collapsed_rows`' `the_class`, "corners below arcs" and "corners
above arcs".

Left as it was: a collapsed `u` column, which is walked
(`trimmed::SidePoints`), and a collapsed row of a patch that is not affine
across it. The class's `u` columns mesh at every δ tried.
