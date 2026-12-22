---
id: tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face
kind: issue
title: Tier 3′'s link at a line and an arc tangent inside one planar face refuses Curved(Unreadable): the face is read as two half-planes where it is two horns, and no arm reads a horn between two sectors
status: open
opened: 2026-12-17
priority: P1
---

## Finding

The rod is bridged on the plate (`crates/sweep/tests/face_face_touch.rs`). The bridge's floor `z = 0.6` is pinched where the rod's wall meets the plate's face: two of its rim edges, the plate's line and the rod's arc, are tangent at (0, 2, 0.6), inside both and at no vertex. The face there is two horns, one each way along the tangent. The door decides the meeting and records it.

Tier 3′ refuses the tie first (`EdgeMeetingTangent`, `work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`). Past that, its link at the point refuses:

`BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`

Main's `[topology.tiers]` says of a cycle that meets itself: "the parts of the face beside the meeting (its sectors there) either lie apart, a **touch**, or two of them overlap, a **crossing**. Tier 3 refuses a crossing". The two horns lie apart, so this is a touch, which "tier 3 finds …, hands … to the gate", and "the gate reads the tie that states the touch".

Two rim edges of one face cannot **cross** inside both on a valid body: that overlap is tier 3's to refuse (`work/restfront/tier3-never-checks-a-planar-loop-is-simple.md`). Until that lands on the gate, the link must keep refusing it.

## Next

1. Read a face held inside two tangent edges as the corners between its passes, not as a half-plane per edge.
2. Read a horn that lies between two sectors.
3. Pin the bridge, and a one-loop face whose line and arc cross at first order, refused.

## Diagnosis (2026-12-22, at gate tip `9053a00a6d`; no fix built)

Branch `embedgate/line-and-arc`. Probe row: `record_ties::line_and_arc::a_planar_face_holding_a_line_and_an_arc_at_a_point_is_refused`, ignored. Prototype: `probes/line-and-arc/prototype.patch`, throwaway.

**The row's Next, as first filed, asked for a body that cannot be valid.** Its pin is "a line crossing an arc inside one planar face of a solid". Two rim edges of one face cannot cross at first order inside both. Beside each edge the face lies on one side along its whole length. Take the two quadrants on the face's side of the line: the arc runs between them, so the face lies on both sides of the arc there, and the arc bounds nothing. Only a tangent meeting can bound a face. So the reading this row needs is the second-order one, never a sector between two different tangents.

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
- **Whether the body is legal is answered**: Ev, 2026-12-21, in the `[topology.tiers]` text quoted in the Finding. (This section first said it was open, off an older copy of main's DESIGN and the gate's copy of the RESTFRONT row.) Two loops of one face touching is still open, and tier 3 refuses it.

### Must-refuse neighbours

- **One loop whose line and arc cross at first order.** Tier 3 has no check for it (the RESTFRONT row), so the link would be the first reader of the face. The bored plate stands in for it: today and with the prototype, `Degenerate`. A fix that read "the sector between the two tangents" would take one quadrant and lose this.
- **The tangent plate**: refused at tier 3, which must stay so while its loops must be disjoint.
- **Line and arc bending apart by less than the band**: `EdgeMeetingTangent` holds it today. Not built.

### Reach

No test on its own. Three `face_face_touch` tests are red at the tip at every ε, on `EdgeMeetingTangent`, for the edges 31v3 and 42v1:
- `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`
- `a_cut_reads_the_records_its_tools_solids_hold`
- `a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`

The refusal pin `a_bridges_floor_pinched_at_the_rods_touch_refuses_its_decided_tangent_typed` is the same body. All four need, in order: the tangent tie (`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`), this link, and the `FaceFace` tie.

### Overlap with `embedgate/pinned-two-face-pair`

None. This is `census.rs` (`tangent_sectors`), `link.rs` and `link/second_order.rs`. The tangent tie that must land before it is a different matter: its departure is an order-two contact at a shared vertex, which is that branch's ground.

## Spec for weighing: the chain to three green `face_face_touch` tests (2026-12-22)

Nothing here is built.

### Two things to settle first

**A. RESTFRONT's arm refuses this body.** Measured on `restfront/loop-crossing` (`f7f4328602`, unfinished): the three tests refuse `LoopCrossesItself { face: 19v1, parts: [Edge(31v3), Edge(42v1)] }`, and `the_void_and_material_pinches_read_alike_at_every_pose` fails too. Its row `two_interiors_tangent` pins the rule: "two voids kissing across the face cross". The floor is that shape. The same program's spec says every recorded self-touch still finishes, and names these tests.

The cause is that it reads each pass's half-disc. The arc bends into the line's half-disc, so one holds the other. On this face the arc's void cuts that half-disc, and the face's parts at the point are two horns, which lie apart.

The point alone cannot settle it. Two lobes that overlap, tangent at the point, pass it the same way, with the face covering the horns twice. What tells them apart is the face's winding beside the point: one here, two there. (My derivation, not tested.) So the arm needs that reading, and so does link 3 below.

**B. None of the three tests can pass as written.** Each bridges the union with its face–face record alone, dropping the bottom cap's edge–face record: `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` in its first half, the other two through `bridge_posed`. The touch line's spec (`the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid`) refuses such a body `FaceFaceEndUnrecorded`, so the tests have to carry every record.

### The links, in build order

The order differs from the refusals' order, because link 3 needs link 2's cut.

| | Link | Reads | Order | Existing reading | Refuses | Local? |
|---|---|---|---|---|---|---|
| 1 | The tangent tie (`ties::meeting_of`) | how the two edges part, each way along the tangent | two | `tied_vertex::read_tie`, on sides from RESTFRONT's `tied_vertex::leaving_inside` | a parting in band or zero, still `EdgeMeetingTangent` | **Narrows a refusal**, and tier 3′ keeps a new fact |
| 2 | The touch line (`UnreadTie::FaceFace`) | where the plate's face and the rod's wall touch, and the side | two, across the line | `confirm_face_pair`'s chain; specified in its own row | as that row lists | **New reading**, specified, two designers agree |
| 2b | The touch line's other end, (0, 2, 0.25): a cap circle touching the plate's face | that the point is one, and named by its record | two | none; `EdgeFaceOffPlanes`, its own P2 row | as today elsewhere | **New reading**, no spec |
| 3 | The link's sectors (`census::tangent_sectors`) | the face's corners between its passes; the plate's and the wall's sectors cut at the touch line | one, and the cusp at two | `FaceSector::tangent`'s corner arm and `second_order::cusp` | passes that cross at first order (`Degenerate`, as today), or whose face winds twice there | The corners fix a misreading; the winding is A's |
| 4 | The horn between two sectors | the void between the two sheets | two | likely `second_order::lenses` | as it does today | None needed if this holds |

- **Link 4 may not be needed.** Cut at the touch line, each quarter of the plate's face faces a quarter of the wall. That is a lens closed by a horn at one end and a shared line at the other, and `lenses` already has both ends (`Close::Cap`, `Close::Pinch`). Not measured. A horn between two sectors at an angle would still refuse, but no body here has one.
- **What the question itself says** is measured below: past the three refusals, only the touch line's two pairs are left.

### The question with every tie refusal switched off (default ε, `probes/line-and-arc/gate-chain.patch`)

The tangent tie granted with no fact kept, tier 3′'s refusals skipped, and each face pair of the recorded bodies asked alone, on a budget of 3,000 cell pairs:

| Pair | Answer |
|---|---|
| the plate's face × the rod's wall | `Sliver`, naming the cap circle against the plate's face at 9.2e-9: the touch line |
| the plate's face × the rod's bottom cap | `Crosses(Coincidence)` at (0, 2, 0.25): **the touch line's other end, a fourth refusal** |
| every other pair, the floor's own and those at the tangent point included | `Embedded` |

- **The fourth is link 2b.** On the body that carries every record it shows at tier 3′ instead, as `SelfContactUnread { EdgeFaceOffPlanes }`, beside `FaceFace`.
- **Nothing follows it on two of the tests.** With the question's answer ignored too, `a_rod_on_a_plate_…` and `a_cut_reads_…` pass whole. The third could not show this: its first half expects an unrecorded touch to refuse. Its recorded half is the bridge again.
- **The question never needed the tangent tie's fact here**: it certified the floor's pairs with none. So the fact has to be a condition of granting the tie, since nothing downstream would miss it on these bodies. On the tangent drum the same omission gives a false `Crosses`.

### What each link waits for

- Link 1: `leaving_inside` is only on RESTFRONT's branch. Writing it here would be the second copy.
- `embedgate/pinned-two-face-pair`: nothing, for these three tests. The tangent drum needs it: there the top and the wedge's face share the point alone, with a tie each way along the tangent, and `tie_between` returns only the first (`ties_between` on that branch returns both).
- Link 3: A's answer. Reading the floor as horns with no winding check would take two overlapping lobes for a touch.

### What `read_tie` lacks at a recorded meeting

- **Its sides.** `tied_vertex::leaving` reads an edge out of its start vertex. Here the point is inside both edges, so each side is the edge from the point to one of its ends, with that part's extent. That is what `leaving_inside` gives.
- **Both ways.** The two edges leave along the tangent one way and the other, so it is asked twice. Either one undecided refuses the tie.
- **Names.** `TiedVertex` names whole edges and which end leaves. The question holds the pieces the cut makes, so the kept facts have to name the pieces.

### Rows it owes

- A tangent meeting granted with no order-two fact reads `Crosses` on the tangent drum: the tie is never granted without it.
- The three tests, carrying every record.
- One loop whose line and arc cross at first order: refused.
- One loop with two overlapping lobes, tangent at a point: refused.
- Two edges tangent whose parting is in band: refused `EdgeMeetingTangent`.
- The tangent drum (`record_ties::tier_three_prime_refuses_a_decided_tangent_on_a_drums_rim_typed`), which link 1 ties.
