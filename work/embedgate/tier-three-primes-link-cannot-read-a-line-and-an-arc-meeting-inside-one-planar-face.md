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

## Diagnosis (2026-12-22, at gate tip `9053a00a6d`; no fix built)

Branch `embedgate/line-and-arc`. Probe row: `record_ties::line_and_arc::a_planar_face_holding_a_line_and_an_arc_at_a_point_is_refused`, ignored. Prototype: `probes/line-and-arc/prototype.patch`, throwaway.

**The row's Next asks for a body that cannot be valid.** Its pin is "a line crossing an arc inside one planar face of a solid". Two rim edges of one face cannot cross at first order inside both. Beside each edge the face lies on one side along its whole length. Take the two quadrants on the face's side of the line: the arc runs between them, so the face lies on both sides of the arc there, and the arc bounds nothing. Only a tangent meeting can bound a face. So the reading this row needs is the second-order one, never a sector between two different tangents.

### Does it reproduce

At the default ε, 1e-6 and 1e-12 alike, no body reaches the refusal today:

| Body | Answer |
|---|---|
| the bridge, `face_face_touch` | `SelfContactUnread { kind: EdgeMeetingTangent }`, ahead of the link |
| a bored plate whose top edge **crosses** the bore's rim | tier 3 refuses the face, `RingMeetsOuter`; asked past it, the link refuses `Degenerate`, not `Unreadable` |
| the same plate, its edge **tangent** to the rim | tier 3 refuses the face, `RingMeetsOuter`; asked past it, `EdgeMeetingTangent` |

With the tangent refusal switched off, the bridge gives the row's refusal at the default ε: `BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`. The tangent plate's link gives the same at all three.

### Cause

`FaceSector::cleared` (`crates/topo/src/link.rs`) is not where it ends. `census::held_verdict` answers any curved refusal of the planar link by reading the tangent link, and that is the one that refuses, in two steps:

1. **`census::tangent_sectors`** gives a face one half-plane per edge it is held inside, each reading its own edge alone. The bridge's floor comes out as two half-planes, together the whole plane, where the face is two thin horns. `rest::first_order` then finds bounds that do not part (`second_order::parts`) and refuses.
2. **`second_order::thorns`** refuses next. With the floor read as its two horns (prototyped), step 1 passes and `thorns` refuses `Curved(Unreadable)`: it reads a horn only in a closed ring of horns, and here each horn lies between two sectors, the plate's face and the rod's wall.

### The fix

1. **Two passes of one face through a point, read as corners**: each edge's ray out paired with the other's ray in, through the corner reading `FaceSector::tangent` already has, whose cusp arm orders them by their bends. Prototyped; about 30 lines.
2. **A horn between two sectors**: a new arm beside `thorns`. Not prototyped, and the larger part.

On the bridge the plate and the rod also touch along a line that ends at the point, so step 2's two sectors lie on each other there. That case needs the touch's record as well.

### Local or a fork

- **The link reading is local**, in my view. DESIGN: "At the gate tier 3′ confirms each record and reads the sides at every tie". The argument against: step 2 is a new arm, not a tighter one, so it needs its own soundness argument in `crates/topo/README.md`.
- **Whether the body is legal is an open fork, and it comes first.** DESIGN says of a face's boundary: "Its cycles are simple and disjoint". The bridge's floor is one loop that touches itself. `work/restfront/tier3-never-checks-a-planar-loop-is-simple.md` (`design: true`, PR 9602) holds that question and counts these four `face_face_touch` bodies among what it decides. Its option 2 refuses every self-contact, and this row would then have no body. Tier 3 already refuses the same tangency when the arc is on a second loop.

### Must-refuse neighbours

- **One loop whose line and arc cross at first order.** Tier 3 has no check for it (the RESTFRONT row), so the link would be the first reader of the face. The bored plate stands in for it: today and with the prototype, `Degenerate`. A fix that read "the sector between the two tangents" would take one quadrant and lose this.
- **The tangent plate**: refused at tier 3, which must stay so while its loops must be disjoint.
- **Line and arc bending apart by less than the band**: `EdgeMeetingTangent` holds it today. Not built.

### Reach

No test on its own. Three `face_face_touch` tests are red at the tip at every ε, on `EdgeMeetingTangent`, for the edges 31v3 and 42v1:
- `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`
- `a_cut_reads_the_records_its_tools_solids_hold`
- `a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`

The refusal pin `a_bridges_floor_pinched_at_the_rods_touch_refuses_its_decided_tangent_typed` is the same body. All four need, in order: the RESTFRONT ruling, the tangent tie (`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`), this link, and the `FaceFace` tie.

### Overlap with `embedgate/pinned-two-face-pair`

None. This is `census.rs` (`tangent_sectors`), `link.rs` and `link/second_order.rs`. The tangent tie that must land before it is a different matter: its departure is an order-two contact at a shared vertex, which is that branch's ground.
