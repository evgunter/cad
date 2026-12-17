---
id: tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face
kind: issue
title: Tier 3′'s link at a line and an arc meeting inside one planar face refuses Curved(Unreadable)
status: open
opened: 2026-12-17
priority: P1
---

## Finding

`face_face_touch::a_bridges_floor_pinched_at_the_rods_touch_refuses_its_decided_meeting_off_planes`
(`crates/sweep/tests/face_face_touch.rs:385`) bridges the rod on the
plate. The bridge's floor `z = 0.6` is pinched where the rod's wall
meets the plate's face. Two of its rim edges meet at (0, 2, 0.6),
inside both and at no vertex: the plate's line and the rod's arc,
tangent there. The door decides that meeting and records it.

Before the circle cut, the gate refused the meeting typed,
`SelfContactUnread { kind: EdgePointOffPlanes }`, because the arc
bounds the rod's cylinder wall and the question cut only a line
between planar faces. The circle cut makes that arc cuttable: it is
a circle on a plane and a coordinate line of a cylinder
(`census::ties::cuttable`). So tier 3′ now ties the meeting and reads
its link at the point, and the link refuses instead:

`BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`

At the pinch, the floor holds both the line and the arc at the point.
`FaceSector::cleared` (`crates/topo/src/link.rs:2905`) refuses a
curved edge held, and two edges held at once, as
`CurvedUnread::Unreadable`. The drum pin
`record_ties::tier_three_prime_reads_a_decided_tangent_on_a_drums_rim`
reads cleanly: each of its faces holds one of the two edges there,
never both.

The finding is a refusal either way: before, a typed unread; now,
undecided. Nothing that built now refuses.

## Next

Read a planar face's sector at a point where it holds a line and an
arc that meet there: the face's sector between the two edges'
tangents, with the arc's curvature on the side it bends. The tangent
cone reading (`FaceSector::tangent`) may carry it. Then re-pin the
bridge test to whatever the next stop is (the question's second-order
tangent,
`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`,
or `FaceFace`).
