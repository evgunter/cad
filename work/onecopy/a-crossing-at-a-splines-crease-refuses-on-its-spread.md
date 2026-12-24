---
id: a-crossing-at-a-splines-crease-refuses-on-its-spread
kind: issue
title: A crossing at a spline's crease refuses, though it is one point
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `onecopy/walk-touch-spread` (PR 10371). `curve_pair::walk::placed` answers a meeting at no proved angle only where its closest pair is proved within the band of it, and that proof reads a bound on the two curves' curvature about the pair. Across a spline's crease (a knot of full multiplicity) there is none, so a crossing within `2e` of a crease refuses on `EdgePairPose::TouchSpread`, whatever its angle. Before that PR it was answered, undecided in kind.

Pinned as it stands by `curve_pair/placed_rows.rs`, `a_crossing_at_a_crease_refuses_on_its_spread`. No other test reached one in geom-brep, topo, sweep or editor-core.

**The shape that reaches it**: a spline that is a polyline (degree one, or an import with full knots at its corners) crossed at a corner by any edge that `meet` sends to the walk, which is every curve but another spline of the same net.

**What would answer it**: the arcs either side of the crease are each smooth, with a tangent at the crease. Where every direction the first curve takes about the pair stands at a proved angle to every direction the second takes, a chord along either is at least the sine of that angle of the difference, so two pairs within `G` of touching lie within `2G/sin ψ` of each other. The same reading would prove a **crossing** there (`walk::crosses`), or a touch where the crease turns back on the other curve, which is OVOID's kind to say.

That takes the creases in the box, the one-sided tangent and curvature at each, and the angle over the hull of each curve's directions, for every pair of signs. The bound is on the gap `G` and not on the slack, so it is looser where the two stand apart.

**Done when** the pose of that pin answers one meeting, and a crease that touches the other curve and turns back is read by the same rule.
