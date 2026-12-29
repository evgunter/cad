---
id: a-rational-splines-speed-bound-prunes-a-crossings-trim-members-uncertified
kind: issue
title: A crossing's trim members are pruned by a rational spline's f64 speed bound, which is no bound at extreme weights
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Found in review of the trim-side unit (PR 9799).

`face_reading::boundary_near` (`crates/topo/src/boolean/face_reading.rs`)
leaves out of a crossing's reading every boundary member decided clear of
the ball about the run's middle that holds the run at the carrier's
greatest speed, `geom::carrier_speed::speed_range`'s. That function's docs
(`crates/geom/src/carrier_speed.rs`) say a rational spline's bounds are
certified at `Interval`, and at `f64` are the same expressions in
round-to-nearest, "not a bound at extreme weights". Where the computed
bound falls short, the ball may not hold the run's ends, a member the run
comes near is left out, and the crossing reads its own point's side of the
trim with no refusal.

**A second reader rests on it under a certificate.**
`curve_face::carrier_distance::between`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) says whether the
span stays on the surface between a crossing and a trim meeting. It bounds
each piece by `carrier_speed::speed_sup_between` and
`carrier_speed::curvature_hi_over`, both computed the same way. Where either
falls short, `Between::Stays` is no certificate, and a meeting the span
leaves the band on the way to can be read as the crossing's.

Every other bisection that steps by the same bound has the same gap
(`carrier_touch::Walk`, `carrier_distance`'s other runs); `boundary_near` is
the first that drops a member by it. No body is known to reach it. What would close it is
an outward-rounded bound at `f64`, or a prune that reads the member against
the run's own points.

- 2026-12-26 — from `importgate/conic-cut-cones` (IMPORTGATE): the bound this
  asks for exists, `geom::carrier_speed::ProvedSpeed`: proved at every
  scalar, one number a knot span, held with the curve. The chart-singularity
  reading takes it. `boundary_near`, `carrier_touch::Walk` and
  `carrier_distance` do not yet.
