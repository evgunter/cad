---
id: a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it
kind: issue
title: A plane that holds a spline edge whole refuses as a tangency, so a round loft is not halved along its own axis
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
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
the plane as the section (`chord_join::edge_is_paired_section`), and its
finish holds one (`splitting::finish::edge_held`).

**The second stage** (measured 2026-12-24, ε 1e-6 and 1e-9, round and
square lofts of both degrees, split and boolean). Since PR 10300 (a spline
whose net lies in the plane lies in it), every cut above gets past the pose and refuses at the next reader:
`ConicBendRead::Bend`, margin 0, as `SliverSector` at the split and
`Escalated { decision: ConicBend }` at the boolean. `geom_brep::ConicBend::of`
gives a spline carrier `BendBounds::Unbounded`, so the wall's side at the
vertex, whose edge leaves along the plane, has no answer. The pose already
holds the fact: an edge that lies in the plane is `Tangent` to it. What
refuses past that stage is not known.

## Closed (2026-12-24)

A spline edge's departure carries how far its cover runs from the vertex
along three directions square to one another (`geom_brep::BendBounds::Within`),
and `conic_bend_side` reads the edge `Tangent` where they show it whole
within the band of the plane, as it does for a conic. A spiric edge, which
had no bound either, is read by the same reaches. Nothing refuses past that
stage: the round lofts halve through their axis, the square ones
through their corners, and a five-walled one through one edge, on the axes and
turned off them, at the split and at the three Booleans in both orders (`sweep`
`a_plane_through_a_lofts_edges_halves_it`).

What still refuses:

- An edge bowed off the plane by a third of the band's zero or more, though
  it is within it: the three reaches are summed. It refuses as a sliver.
- A plane through the seam of a wall closed on itself:
  `every-driven-boolean-on-a-closed-spline-wall-refuses`.
- A round loft's halves do not unite again, at the smooth seam of their
  walls: `sectarms/a-smooth-seam-between-spline-walls-has-no-second-order-reading`.
  The square loft's do.
