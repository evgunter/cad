---
id: a-side-off-a-spline-face-is-taken-from-its-tangent-plane-alone
kind: issue
title: A side off a spline face is taken from its tangent plane alone, at any slope
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## Finding

The reading of one solid's link at a recorded self-touch
(`crates/topo/src/link.rs`, `rest::first_order`) takes an edge's side of a
face from the face's tangent plane, where that side is strict. It holds the
side to the bend that turns the edge back into the face
(`crates/topo/src/link/second_order.rs`, `outlasts_bend`): the most that the
two can bend toward each other over the edge's run must not bring them back
together inside the band.

A spline face has no such bound there. `geom_brep::min_radius_of_curvature_toward`
is poison on one, and the link holds no certified arm of its chart. So
`outlasts_bend` answers yes for every spline face, and the side is taken from
the tangent plane alone.

So a body that overlaps itself can pass: an edge that leaves a spline wall by a
slope of a few zeros over its length, where the wall bends back over it by many
times that. On the other surfaces the same pose refuses in band
(`link/tangent_rows.rs`,
`a_slope_that_the_bend_turns_back_inside_the_band_is_no_rest`). No such spline
body has been built yet; this is from the code.

## What would close it

A bound on a spline face's bend over the run. The boolean's sectors have one for
their own charge, the chart's certified arm (`boolean/sectors.rs`,
`PierceLever::Within`). Carry it, or the like, on the link's face, and drop the
spline arm of `outlasts_bend`. The row to add is the one above with a spline
wall, at three ε.

