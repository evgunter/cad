---
id: a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it
kind: issue
title: A plane that holds a spline edge whole refuses as a tangency, so a round loft is not halved along its own axis
status: open
opened: 2026-12-24
priority: P1
cost: H
---

A plane through a loft that holds some of its spline edges whole refuses,
at the split and at the boolean alike. Measured at ε 1e-9 on lofts through
z = 0, 1, 2 with half-width or radius 1, 1.4, 1:

| loft | plane | split | boolean, against a box on either side |
|---|---|---|---|
| square, degree 2 or 1 | x + y = 0 (two corner edges) | `CrossingEscalated { Method { SplineComposite, Unsettled(Tangency) } }` | `SplineCrossingUnsettled { why: Tangency }` |
| round, degree 2 | y = 0, and x = 0 (two seam edges each) | the same | the same |

The planes a round loft is most naturally halved by are among them. A
plane 1e-7 beside one builds.

`geom_brep::curve_face::pose` answers `Pose::Lies` for a line or a conic
in the plane and `Pose::Isolated` for every spline
(`crates/geom-brep/src/curve_face/pose.rs`, `Door::SplineComposite`), so
the composite walks a residual that is zero throughout. A spline whose
control net lies in the plane within the band lies in it.

Past that reading both engines have the in-plane edge of a line or a
conic to follow. The split's join already reads a spline edge that rides
the plane as the section (`chord_join::between_edge_is_section`), and its
finish holds one (`splitting::finish::edge_held`).
