---
id: a-splines-rate-over-a-span-is-read-off-its-control-points-where-they-stand
kind: issue
title: A spline's derivative over an interval at a generic scalar is read off its control points where they stand, so far out a near run's piece of one keeps its cover's run-on
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Found while building `a-near-runs-chord-is-run-on-by-its-distance-from-the-origin`
(2026-12-23).

`near_run::runs_along` (`crates/geom-brep/src/extent/near_run.rs`) asks
the sign of a curve's rate over a piece by `Curve3::deriv` at the hull of
its two parameters. On a spline that is the located basis recurrence over
the control points as they stand, so its width grows with the distance
out. A cubic four units long is parted from its own curve run on, `1.1e-8`
off, in 21 cuts at the origin and a hundred units out; ten thousand out the
sign is not certified, the cover's run-on stands, and the low end reads
zero after 200 cuts. The direction is safe: the piece under-reads.

**It costs cuts where the knots are close, too** (PR 9867's review). The
enclosure is loose in the hull's width over the knot spacing: five control
points, a hull 0.2 wide on a spacing of 0.5, read an `x` rate of
`[-40430, 40710]` for a true 3.12, and past about half a spacing the
bracket is unbounded. So the sign certifies only on a piece well under a
knot spacing. Parting `1.1e-8` a hundred units out takes 24 to 26 cuts on 8
and 20 control points and 83 to 88 on 60. The row's knotted spline has 8.

`NurbsCurve3::span_deriv` (`crates/geom/src/curves/nurbs.rs`) reads the
same derivative about each piece's own middle, so its width does not move
with the curve, but it is a door of the `Interval` curve alone and the near
run is generic in its scalar. Every shipped caller of `NearRun::of` reads
at `Interval`.

**Done when** the spline case of
`an_edge_is_parted_from_its_own_curve_run_on_however_far_out` runs as far
out as the ellipse's.
