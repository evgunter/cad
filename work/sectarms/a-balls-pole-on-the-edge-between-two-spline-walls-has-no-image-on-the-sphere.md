---
id: a-balls-pole-on-the-edge-between-two-spline-walls-has-no-image-on-the-sphere
kind: issue
title: a ball whose pole is on the edge between two spline walls refuses, host first for want of an image on the sphere
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the review of PR 10689 (2026-12-26), at ε 1e-9. A barrel (`Loft`
with a bulge of 1.25, `crates/sweep/tests/a_rod_through_a_lofted_wall.rs`)
and a ball of radius 0.2 with its pole at `(1.25, 1.25, 0.5)`, on the edge
where two of the barrel's walls meet:

| the pole's direction from the ball's centre | barrel first | ball first |
|---|---|---|
| `(0.6, 0.64, 0.48)` | union and subtract: `ResultInvalid`, `Certify`, `NoGeneralLane { chart: Sphere, carrier: Nurbs, gap: Pose { piece: 0, channel: Azimuth } }`; intersect: `Escalated { check: GeneralLane }` at `ProjectedRead::Sector`, margin 8.0e-9 | `PointSplitCarrierUnsupported` |
| `(1, 1, 0)/√2` | `CurvedPierceEscalated`, `Crossing(OnEdge)`, margin 2.1e-9 | the same |
| `(0, 0, 1)`, along the edge | builds, at the right volumes | the same |

The first row's refusal is the one that
[[a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart]] is
about.

## Cause of the first row, traced on the union

The arc's end is decided on the pole (`topo::pcurves::decision::singular_ends`:
the vertex is at distance 0 from it), and the image does not read it there. The
arc's net runs over the knots `(-1, 0)` and the edge over
`(-0.9999999999999998, -1.42e-16)`, a rounding inside them at both ends.
`net_ends_at_domain` (`crates/geom-brep/src/pcurve_cache/projected.rs`) asks an
end's parameter to be the net's domain end bit for bit, so it reads none, and
the first piece takes the lane that reads no end on the pole. Which step gives
the edge those parameters is not traced; on a wall's inside, where the poses of
PR 10689 build, the arc keeps its own ends.

Two ways on: the step that puts the vertex on the arc keeps the arc's own end
parameter where the vertex is that end, or the image reads an end within the
band of the net's own as that end, with the difference charged.

## Done when

The first pose builds in both orders at its volumes, or each order's refusal
names what it cannot do.
