---
id: a-ball-whose-cut-meets-a-square-spline-wall-has-no-decided-side
kind: issue
title: A ball of radius 1.5 and a rounded square spline wall refuse every operation: the side of a face of the result is not decided
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by the last drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`
(2026-12-30, main with PR 12285).

The solid is `topo::test_support::barrel_solid(&wall, cuts, tol)`: one spline wall closed in `u`,
held as two faces. `straight_barrel()` is a rounded sixteen-gon of radius 1;
"the square" is a rounded square 2 m across, the same knots with the control points
(1, 0), (1, ±0.25), (1, ±0.75), (±0.75, 1), … on its sides, z = 0 to 1 (a probe's net, in no fixture).

The square and a ball of radius 1.5 at (1.7, 0.1, 0.52), its poles on the y
direction, refuse under every operation, at ε 1e-9 and 1.37e-12, parted at 0 and
0.5 or 0.05 and 0.95, and `subtract` at 1e-6:

`ResultInvalid { NotFinished { VolumeUncomputable { … Escalated { predicate:
FaceRead::AreaSide } } } }`, the margin's enclosure [−0.26, 0.72].

The operation has made the body, and the finish does not read which side of the
face its loop bounds. The enclosure is about 1 m wide at every ε, so it is a
bound that is too loose and no close call. By the source, the reading is the
one of a sphere's face bounded by spline arcs
(`crates/geom-brep/src/props/quad/rotational.rs`), which refines until its rounds
run out; which arc keeps it wide is not traced. The same ball builds on the
round walls.

Done when the poses build, each with its volume against a second path.
