---
id: a-corner-bound-tied-against-a-spline-face-reads-on-with-no-bend-shown
kind: issue
title: A corner bound tied against a spline face reads On though no bend was shown
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What

A corner's bound that ties at first order against a face descends to the
bends of the two (`crates/topo/src/bound_side.rs`, `Tie::descend`).
Against a spline face there is no certified bend, and the descent answers
`Descent::Unresolved(Unresolved::Uncertified)`: neither decided nor
riding. `boolean::sectors::measured_read`
(`crates/topo/src/boolean/sectors.rs:871`) reads that as `SideCode::On`,
the same code as a bound shown to ride the face. So a corner is told that
an edge lies on a spline face where nothing showed it.

The departure, which reads an edge's side past the vertex, does not cover
it: `geom_brep::curve_face::carrier_distance::departure` has no distance
to a spline or a cone and reads nothing there.

An edge whose own face was glued one carrier with the spline face no
longer reaches this reading: `sectors::side_read` takes its `On` from the
glue's record. What is left is an edge tangent to a spline face it is not
glued to, which can leave to a side at second order.

BY INSPECTION: no fixture was built, and no pose is known to finish with a
wrong body. One that does makes this P0.

## Done when

A bound tied against a face with no certified bend reads a side, or `On`
from something that shows it, or refuses by name; with a row for an edge
tangent to a spline wall that leaves it at second order.
