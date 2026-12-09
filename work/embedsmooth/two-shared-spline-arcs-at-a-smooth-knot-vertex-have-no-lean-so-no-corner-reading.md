---
id: two-shared-spline-arcs-at-a-smooth-knot-vertex-have-no-lean-so-no-corner-reading
kind: issue
title: Two shared spline rows meeting smoothly at a knot vertex read no lean, so neither face's corner there has a reading and the pair refuses at the vertex
status: dispatched
opened: 2026-12-09
priority: P0
cost: M
refs: [a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm]
branch: embedsmooth/spline-corners
---


## Finding

Found by lane `embedsmooth/spline-image` (2026-12-09), measuring the
at-rest gate (`topo::clearance::embedded`, at `f64`, band
`Band::linear(Tol::witness())`, default depth, 65 536 pairs) on
`a_foreign_carrier_splits_at_each_c0_knot::a_knot_vertex_nothing_else_meets_survives_the_closing_join`
(step-import, `seam_edge.step`), with spline rows read as `Form::Row`
and the spline chart's line corner read (the PR closing
`a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm`).

The body refuses `Uncertified { a: FaceKey(5v1), b: FaceKey(6v1),
shared: Vertex(VertexKey(9v1)), arm: Departure }` at its first cell
pair (receipt: 11 splits, 1 refused, 22 abandoned), before and after
that PR. Face 5 is the spline wall, face 6 the front plane; they share
the front edge's two sub-arcs, edges 8 and 13, both `Pcurve::General`
on the wall, meeting at vertex 9, the knot the closing join keeps
(Ev's PR 5913 ruling), where the curve is smooth. Both faces present
`Err(Structural(Vertices([9v1])))`.

`reading_in`'s both-shared arm (`c.on == OnShared::Both`,
`crates/topo/src/injective.rs`) needs `corner_lean` to read
`Lean::Undecided` there to admit the two as one run. It reads every
other guard true (both curved, both `reads_curve`, no wall image, not
`lies_back`, `runs_through`) and `corner_lean` `None`: `curves_lean`
returns no lean at vertex 9. Which of its reads gives out (the rows'
rate boxes at the knot's end parameters, the chart's jet there, a
chord) is not yet traced.

## What is needed

Trace `curves_lean` at vertex 9 on both faces, and read the two arcs as
one run where the lean is within the band.
