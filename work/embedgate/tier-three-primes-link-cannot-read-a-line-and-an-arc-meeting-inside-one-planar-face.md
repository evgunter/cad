---
id: tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face
kind: issue
title: Tier 3′'s link at a line and an arc meeting inside one planar face refuses Curved(Unreadable)
status: closed
opened: 2026-12-17
priority: P1
closed: 2026-12-24
---

## Finding

`face_face_touch::a_bridges_floor_pinched_at_the_rods_touch_refuses_on_its_lines_unrecorded_end`
(`crates/sweep/tests/face_face_touch.rs`) bridges the rod on the
plate. The bridge's floor `z = 0.6` is pinched where the rod's wall
meets the plate's face. Two of its rim edges meet at (0, 2, 0.6),
inside both and at no vertex: the plate's line and the rod's arc,
tangent there. The door decides that meeting and records it.

With the circle cut (`census::ties::cuttable`), the arc is an edge the
question can cut: a circle on the floor's plane and a coordinate line
of the rod's cylinder. Tier 3′ ties that meeting by how its two edges
part to second order (`tied_vertex::read_meeting`) and reads its link at
the point, and the link refuses:

`BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`

At the pinch, the floor holds both the line and the arc at the point.
`FaceSector::cleared` (`crates/topo/src/link.rs:2912`) refuses a
curved edge held, and two edges held at once, as
`CurvedUnread::Unreadable`. The drum pin
`record_ties::a_tangent_on_a_drums_rim_is_tied_by_its_parting_each_way`
reads a crossing and a tangent meeting on a rim cleanly: each of its faces holds one
of the two edges there, never both.

It is the first refusal of all 15 tests the landing census counted at
the tangent refusal (cause TIE-tangent), a line and an arc or two arcs in
one planar face. Behind it each holds a `FaceFace` record.

## Next

Read a planar face's sector at a point where it holds a line and an
arc that meet there: the face's sector between the two edges'
tangents, with the arc's curvature on the side it bends. The tangent
cone reading (`FaceSector::tangent`) may carry it. Pin it with a line
crossing an arc inside one planar face of a solid, tied.

## Closed

A planar face held inside two edges is the sectors, or the horns, between
them (`census::tangent_sectors`, `link::ends_at_other`). What still refuses
the 15 tests is behind it, at the ends of the touch line the rod and the
plate share.

## A test owed when this builds

`face_face_touch::the_void_and_material_pinches_read_alike_at_every_pose`
(`crates/sweep/tests/face_face_touch.rs`) lost an assertion where main came
into the gate, since the bridge handed its record does not build here. On
main the row builds the bridged rod with the touch recorded, asks the census
of that body less its face–face record, and holds it to exactly one
`UnrecordedContact` of a `FaceFaceTangent`, the tangent line. It asks so
at three poses: scale 1e-2 at the origin, scale 1e2 at the origin, and scale
1 five hundred units off. The gate's row reads the refusal at the bridge's
finish and the bore, at the same three. Once the bridge builds, the
assertion comes back at all three.
