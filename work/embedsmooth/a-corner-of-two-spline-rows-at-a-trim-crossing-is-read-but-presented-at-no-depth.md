---
id: a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth
kind: issue
title: A spline face's corner where its shared trim row meets the next spline row is given a reading but presented at no depth, so the pair splits to the depth floor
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
`a_foreign_carrier_splits_at_each_c0_knot::a_trim_crossing_the_knot_line_four_times_imports_in_three_pieces`
(step-import, `c_prism.step`), with spline rows read as `Form::Row`
and the spline chart's line corner read (the PR closing
`a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm`).

Before that PR it refused at once, `Uncertified { a: FaceKey(8v1),
b: FaceKey(11v1), shared: Edge(EdgeKey(17v1)), arm: Departure }`, the
spline face 11 `Structural` at vertex 11 (an iso line's corner with
its trim row). After it, that corner is read and the walk runs on to
`Uncertified { a: FaceKey(1v1), b: FaceKey(4v1), shared:
Edge(EdgeKey(22v1)), arm: Departure }` at the depth floor (receipt:
7 775 splits, 5 742 discharged, 203 certified, 2 081 abandoned; the
ask now takes about twice as long).

Face 1 is a top piece of the paraboloid, face 4 a side plane; they
share the trim edge 22, a `General` row on face 1. At vertex 12, where
the trim crosses the knot line, face 1's corner is edge 22 (shared)
and edge 26 (curved on face 1's chart, not shared). `corner_of` makes
the corner and `reading_in` gives it `Reading::Curve`, but the
presentation answers `Err(Local)` in every cell that holds vertex 12,
down to cells `2⁻¹⁰` wide, while the plane presents its row; so the
pair splits to the depth floor. Which step of the curve corner
(`present_corner`, `graph_read` with `curve_onward` or `leaves_curve`)
answers `Local` is not yet traced.

## What is needed

Trace the curve corner at vertex 12 on face 1 to the step that answers
`Local`; read it, or type it `Structural` so the pair refuses at once
rather than at the floor.
