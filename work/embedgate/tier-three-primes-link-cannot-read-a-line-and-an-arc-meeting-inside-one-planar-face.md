---
id: tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face
kind: issue
title: Tier 3′'s link at a line and an arc meeting inside one planar face refuses Curved(Unreadable)
status: open
opened: 2026-12-17
priority: P1
---

## Finding

`face_face_touch::a_bridges_floor_pinched_at_the_rods_touch_refuses_its_decided_tangent_typed`
(`crates/sweep/tests/face_face_touch.rs:387`) bridges the rod on the
plate. The bridge's floor `z = 0.6` is pinched where the rod's wall
meets the plate's face. Two of its rim edges meet at (0, 2, 0.6),
inside both and at no vertex: the plate's line and the rod's arc,
tangent there. The door decides that meeting and records it.

With the circle cut (`census::ties::cuttable`), the arc is an edge the
question can cut: a circle on the floor's plane and a coordinate line
of the rod's cylinder. Before the tangent refusal
(`UnreadTie::EdgeMeetingTangent`) was added, tier 3′ tied that meeting
and read its link at the point, and the link refused:

`BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`

At the pinch, the floor holds both the line and the arc at the point.
`FaceSector::cleared` (`crates/topo/src/link.rs:2912`) refuses a
curved edge held, and two edges held at once, as
`CurvedUnread::Unreadable`. The drum pin
`record_ties::tier_three_prime_refuses_a_decided_tangent_on_a_drums_rim_typed`
reads a crossing meeting on a rim cleanly: each of its faces holds one
of the two edges there, never both.

Today this limit sits behind the tangent refusal: the bridge's meeting
is tangent, so tier 3′ refuses it `EdgeMeetingTangent` before reading
the link. A line crossing an arc inside one planar face, at first
order, would reach it.

## Next

Read a planar face's sector at a point where it holds a line and an
arc that meet there: the face's sector between the two edges'
tangents, with the arc's curvature on the side it bends. The tangent
cone reading (`FaceSector::tangent`) may carry it. Pin it with a line
crossing an arc inside one planar face of a solid, tied.
