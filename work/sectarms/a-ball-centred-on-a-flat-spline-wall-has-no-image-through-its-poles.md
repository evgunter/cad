---
id: a-ball-centred-on-a-flat-spline-wall-has-no-image-through-its-poles
kind: issue
title: A ball centred on the flat side of a spline wall, its poles in that side, refuses for want of an image on the sphere
status: open
opened: 2026-12-30
priority: P2
cost: M
refs: [the-pose-gap-cannot-tell-through-the-singular-set-from-beside-it]
---

Found by the last drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`
(2026-12-30, main with PR 12285).

The solid is `topo::test_support::barrel_solid(&wall, cuts, tol)`: one spline wall closed in `u`,
held as two faces. `straight_barrel()` is a rounded sixteen-gon of radius 1;
"the square" is a rounded square 2 m across, the same knots with the control points
(1, 0), (1, ±0.25), (1, ±0.75), (±0.75, 1), … on its sides, z = 0 to 1 (a probe's net, in no fixture).

The square and a ball of radius 0.3 at (1, 0, 0.5), its poles at (1, ±0.3, 0.5),
refuse under every operation, at ε 1e-9 and 1.37e-12, however the wall is parted:

`ResultInvalid { NotFinished { Pcurve { Certify { error: NoGeneralLane { chart:
Sphere, carrier: Nurbs, gap: Pose { channel: Azimuth } } } } } }`.

The wall's side is flat there and runs through the ball's centre, so the cut is a
great circle through both poles, which the wall's section gives as a spline. Its
image on the ball's chart jumps half a turn at each pole. The general lane reads
an arc that *ends* on a pole
(`a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart`); this
one runs through it, and nothing cuts it there. By reading, not traced.

Done when these poses build, each with its volume against a second path.
