---
id: a-spline-edge-at-a-corner-on-a-crease-has-no-direction
kind: issue
title: A spline edge that leaves a corner on its spline face's crease has no direction, and the touch there is undecided
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found 2026-12-26 (CENSUSREAD, `spline-face-direction`), and built as
`a_spline_edge_at_a_crease_corner_has_no_direction` in
`crates/topo/src/census/self_touch_curved.rs`.

A spline edge's direction beside a spline face needs a bound on how the face's
normal turns about the point, read off the chart's cells
(`ground::Sheet::on_chart` in `crates/topo/src/census/ground.rs`). Where the
point is on a crease of the chart, or in a cell along one, no arm is read, so the
edge has no direction and a touch at that corner is undecided. An edge that is a
row of both its faces' nets needs no arm and is read there, unless the row turns
a corner at the point. The edge's fitted slope
stood there before, which nothing vouches for: the sound body of that row was
read as a rest by it.

No operation of the kernel writes such a wall: a loft is cut into faces at its
creases. A STEP file's face can have one, with a vertex on it.

The sector there reads its normal on its own side of the crease already
(`geom_brep::chart_normal_beside`). What is missing is the arm on one side: the
cells of the chart on the edge's side of the crease alone, with the sheet
continued past it as it is past a chart's end.

## Done when

- The direction and its error are read off the edge's own side of the crease,
  the row above reads its two bodies as a crossing and a rest, and the *Not yet*
  in `crates/topo/src/link/README.md` ("A spline edge's direction") is gone.
