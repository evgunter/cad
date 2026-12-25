---
id: a-spline-cones-exact-affine-gate-misses-a-rounded-net
kind: issue
title: a rational spline cone whose bound rounds off zero in v is kept out of the cone's development, and can refuse to mesh
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of LOFTMATCH's PR 10577.

## The finding

A spline face that is a cone over one side (a collapsed `v` row, straight
along every ruling) triangulates in the cone's development. The lane takes
it only where the certified bound on the second `v` partial is exactly
zero (`trimmed::face_polygon`, `grid.patch().mvv == 0.0`). The bound is
taken on a rational net, and on 284 of 400 random rational cones it read a
rounding instead, up to 5e-12.

Such a face falls back to the chart's lattice, which can join the apex to
two points of one ruling and refuse `UnresolvedWinding`. So it refuses,
and is never meshed wrong.

No wall a loft builds missed the gate, over arcs of many widths and radii
(`trimmed::collapsed_rows::every_arc_to_a_corner_reads_affine_across_its_rulings`
pins that). A cone in an imported file could, and none has been seen to.

## What would settle it

The gate read off the net's structure and not off the bound: degree 1 in
`v` with one span, and each column's two weights equal, which is what
makes the wall affine. The gate stays exact until then, because
`NurbsCellGrid::cert_about` charges nothing for a bend along a ruling, so
a tolerance here would have to be charged there.
