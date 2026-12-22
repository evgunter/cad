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

## Diagnosis: the three `face_face_touch` landing blockers (2026-12-22, at gate tip `9053a00a6d`; no fix built)

- `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`
- `a_cut_reads_the_records_its_tools_solids_hold`
- `a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`

**All three are the same meeting**: the plate's line `31v3` and the rod's arc `42v1`, tangent at (0, 2, 0.6). The landing census lists the third as "Plane, Plane", but its refusal names the same two edges.

**Three refusals stand in a row**, the same on all three. Each was measured with the ones before it switched off (default ε, throwaway):

1. `SelfContactUnread { EdgeMeetingTangent }`: this row.
2. `BoundaryCrossesItselfUndecided { witness: "(0.0, 2.0, 0.6)", why: Curved(Unreadable) }`: tier 3′'s link (`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`).
3. `SelfContactUnread { FaceFace }`, the plate's face on the rod's wall: `work/embedgate/the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid.md`.

A fourth follows, at the touch line's other end: the chain's spec, linked below, has the question's own answer.

### The reading that would accept the first

The two edges' parting at the point, one order down: the difference of their curvatures square to the common tangent, as a sagitta at the shorter edge's extent, decided past the band. `tied_vertex::read_tie` (`crates/topo/src/tied_vertex.rs`) already does this for two edges leaving a vertex. Here no vertex is there, so:
- `census::ties::meeting_of` would ask it for the two ways along the tangent, in place of refusing, and keep the meeting only where both are decided;
- `MeetingTie` would carry the two facts;
- the question would hold them at the cut point as it holds a tied vertex's (`Facts::ties`), where `tied_apart` and the horn readings look.

A parting in band, or two arcs that curve alike, keeps refusing. Not prototyped: whether `tied_apart` then parts every pair at the point is unknown.

### The neighbouring fixes

- **The line-and-arc plane** (`the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc`) is no step towards these. It reads two edges that leave along different rays, and here they share one.
- **Tier 3′'s link** is the second step.
- **`embedgate/pinned-two-face-pair`** likely is a step: this point has two ties, one each way along the tangent, and `tie_between` returns only the first. That branch's spec needs both.

### What DESIGN licenses (main's text)

I read it as licensing tier 3′ to read this, from: "At the gate tier 3′ confirms each record and reads the sides at every tie, point keys included, and the verdict keeps where the tie lies and how the sheets leave it; the injectivity question reads each tie as it reads a shared edge or vertex, from those facts". The order is licensed too: "Orders one and two are read".

PR 9753's sentence, "Where **tier 3** has not read a tangency of the body, the question refuses", does not stand against this (orchestrator, 2026-12-22). Main's text assigns the job: tier 3 "finds" a touch, "hands it to the gate and keeps no fact of it", and at a tie tier 3′ is the reader and the verdict holds the fact. The sentence is there so that the question never certifies a tangency nobody has read. A fact read at the tie and kept in the verdict meets it. A tie whose sheets were not read at order two does not, and must still refuse.

Whether the pinned floor is legal is answered as well: a cycle touching itself is, by main's `[topology.tiers]` (Ev, 2026-12-21).

The three tests' whole chain, the question's own answer included, is specified in `work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`.

**The tie is granted only with its order-two fact** (orchestrator, 2026-12-22). The question certified the bridge's floor pairs with no fact kept, so nothing downstream would notice one missing. The tie's constructor takes the fact, so a tie without one cannot be built. The build owes a mutant that grants the tie unread, which must turn the tangent drum's row red.
