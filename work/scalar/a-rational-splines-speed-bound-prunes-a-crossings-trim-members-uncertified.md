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

Every other bisection that steps by the same bound has the same gap
(`carrier_touch::Walk`, `carrier_distance`'s runs); this is the first that
drops a member by it. No body is known to reach it. What would close it is
an outward-rounded bound at `f64`, or a prune that reads the member against
the run's own points.
