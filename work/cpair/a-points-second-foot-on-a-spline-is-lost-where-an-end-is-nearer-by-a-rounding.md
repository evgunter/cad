---
id: a-points-second-foot-on-a-spline-is-lost-where-an-end-is-nearer-by-a-rounding
kind: issue
title: A point's second foot on a spline is lost where the spline's end is nearer by a rounding
status: open
opened: 2026-12-29
priority: P2
---


The walk reads a point's feet on a spline from one seed for each run of pieces
near it (`crates/geom-brep/src/curve_pair/walk.rs`, `polished_feet`), and polishes
each by `Curve3::foot`. That foot is held to the whole carrier: where an end is
nearer than the settled foot, it settles from the end instead
(`crates/geom/src/curves/on_carrier.rs`, `foot_within`'s doc). So where the
spline also ends at the point, a seed at its other passage gives the end again
if the settled foot is off by a rounding and the end is not.

Seen on a line from `(0, 0)` to `(1, 0)` and the degree-one spline through
`(1, 0)`, `(1.3, 0.6)`, `(2, 1)`, `(2, 0)`, `(0.5, 0)`, knots a unit apart: the
seed at 3.6667 gives 0, the run from `x = 0.5` to `1` is not found, and the pair
is refused `Exhausted`. The same spline run back is read, one run and one
meeting beside it, and so is either with its corners at `x = 1.5`, where the
passage's parameter is exact.

It costs a refusal here. Whether a crossing alone can be lost so was not looked
at: the bisection reads the pieces about it whatever the feet are.

## Done when

A seed's foot is held to its own run of pieces (`Curve3::foot_within`), and the
pose above is read alike both ways round.
