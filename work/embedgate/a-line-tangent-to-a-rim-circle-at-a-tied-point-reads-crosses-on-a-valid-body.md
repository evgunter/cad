---
id: a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body
kind: issue
title: A line tangent to a rim circle at a tied point refuses typed (EdgeMeetingTangent): the faces part to second order, and the shared-vertex departure reads first order
status: open
opened: 2026-12-17
priority: P1
---

## Finding

A line edge tangent to a drum's rim circle at a point inside both, one
solid, refuses at tier 3′ `SelfContactUnread { kind: EdgeMeetingTangent }`
(`census::ties::crosses_at_first_order`): the tie is not granted where
the two edges are not shown to cross at first order. The body is
valid: the drum and the wedge meet at that point alone. Pin:
`record_ties::tier_three_prime_refuses_a_decided_tangent_on_a_drums_rim_typed`.

**Why the tie is refused.** Granted, the question reads it wrongly.
With the meeting kept by hand as a tie, the question answers:

`Crosses(Coincidence { faces: (3v1, 5v1), stations: [(−3.05e−5, −1.0), (−0.25, −3.05e−5)], distance: 0.0 })`

There `3v1` is the drum's top and `5v1` the wedge's face `y = −1`,
two faces that share only that point.

**The pose** (`record_ties::tangent_wedge`):
- the unit drum, `z ∈ [0, 1]`;
- a wedge whose edge runs `(t, −1, 1)`, tangent to the top rim at `(0, −1, 1)`, its material on `y ≤ −1`, `z ≥ 1`.

The two faces part only to second order. Near the point the top's rim
is `y = −1 + x²/2`, so its distance to the plane `y = −1` grows as
`x²/2`, and within `√(2ε)` of the shared vertex the coincidence finder
finds two points within ε. The departure that would excuse them at the
shared vertex reads first order (`injective::departure`), and the two
tangent cones meet along the line, so it does not part them. A false
certified `Crosses` on a valid body, so the tie refuses before it.

**Bodies it holds.** The four `face_face_touch` bodies' line–arc touch
at (0, 2, 0.6) has this shape and refuses `EdgeMeetingTangent` there.
Past it they would meet their other blockers (`FaceFace`, the edge–face
point, and tier 3′'s link where the bridge's floor holds both edges:
`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`).

## Next

Spec a second-order reading at a shared vertex where the two faces'
tangent cones meet along a line: the faces' curvature across it, the
cusp reading's analogue at a point. Then grant the tangent tie
(drop `crosses_at_first_order`'s refusal for it) and pin the tangent
drum `Embedded`.

**A second body waits on that reading** (PR 10239's review, 2026-12-23): a part
cornered inside a drum's wall, one edge tangent to the wall square to its ruling. The
corner's tie is granted, since a cylinder face is punctured, and the edge leaves the
wall at second order. The question refuses it `Uncertified { Departure }` after 76 s in
an unoptimised build, where the gate refused `VertexCurvedFace` at once before.
