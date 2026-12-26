---
id: a-foots-point-goes-through-its-angle-where-the-direction-gives-it
kind: issue
title: A foot on a circle is the circle evaluated at the point's angle, where the direction to the point gives the same place with no angle
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`Curve3`'s closed foot on a circle (`foot_at`, `crates/geom/src/curves/on_carrier.rs`)
reads the angle of the point's direction and evaluates the circle there. The
nearest point is `c + r·w/|w|` for the direction `w`, with no angle between. The
round trip costs an ulp at `f64`, and over a box it leaves the remainder of
`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`
(measured in a scratch build: with the gap in closed form, a vertex on a turned
disc's rim reads on it at ±1e-4 where the foot's own gap refuses).

About seven sites evaluate a carrier at an angle they took from a point (that row
lists the files, sorted by reading). A clean-up: it cures no document alone, since
the vertex that splits the rim is then certified from its stored angle.

**Done** when a circle's foot hands on its point from the direction, its angle
beside it, and no reader evaluates the carrier to get it.
