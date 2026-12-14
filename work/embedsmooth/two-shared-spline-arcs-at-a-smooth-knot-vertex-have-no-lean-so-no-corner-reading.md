---
id: two-shared-spline-arcs-at-a-smooth-knot-vertex-have-no-lean-so-no-corner-reading
kind: issue
title: Two shared spline rows meeting smoothly at a knot vertex read no lean, so neither face's corner there has a reading and the pair refuses at the vertex
status: closed
opened: 2026-12-09
priority: P0
cost: M
refs: [a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm]
branch: embedsmooth/spline-corners
pr: 8830
closed: 2026-12-10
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

## Traced (lane `embedsmooth/spline-corners`, 2026-12-09)

Measured on main + orchestrator with a probe in `curves_lean`
(`crates/topo/src/injective.rs`) and in `ChartCurve::rate`, asking the
gate of `seam_edge` at rest.

`curves_lean` gives out at its first read, the two tangents: on both
faces `tangent_away` reads `[−∞, ∞]` on both axes, so `cross` and the
sine are the whole line and the lean is refused as unbounded
(`lean.is_certified() && Real::is_bounded(lean)`). Each edge's end
parameter at vertex 9 is the point `0.5` (`end_param`), and
`ChartCurve::rate` asks `Pcurve::rate_box(0.5, 0.5)`, which refused
`NetUnbounded` on both rows: the wall's `General` sub-arcs and the
plane's `Projected` images of them
(`crates/geom-brep/src/pcurve_cache/rate.rs`, `net2_rate_box`;
`crates/geom-brep/src/pcurve_cache/projected.rs`,
`ProjectedImage::frame_rate_clipped`). Both restrict the net to the
asked span (`net_stretches_over`) and difference the restricted
controls over the stretch's width (`net_rate`); a point restricts to a
stretch of no width, which `net_rate` refuses (`positive(width)`).
`rate_box`'s doc stated that refusal. So every net row read at a point
parameter had no rate, and every corner lean of two net rows whose end
parameters are points was `None` (the chords and the jet read fine:
`l1 = l2 = 1.0308`).

The knot is not the cause: any point parameter refuses. The
C-prism's corner (`a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth`)
meets the same refusal in its coarse cells, but not at its depth
floor, which has a cause of its own (traced there).

## What was built (PR 8830)

A net read at a point reads its derivative there: `net2_rate_box`
and the projected net's piece read `ders1_from` from below and from
above at the point and hull the two (`rate::point_rate`), one value
where the net is C¹ there and both one-sided derivatives at a crease;
an edge's tangent at its end (`tangent_away`) reads its own side alone
(`Pcurve::rate_from`).
With it the two arcs' lean at vertex 9 is undecided (a straight
angle), the both-shared arm reads them as one run on both faces, and
`seam_edge` reads `Embedded` at rest.
