---
id: a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body
kind: issue
title: A line tangent to a rim circle at a tied point refuses typed (EdgeMeetingTangent): the faces part to second order, and the shared-vertex departure reads first order
status: closed
opened: 2026-12-17
priority: P1
closed: 2026-12-23
branch: embedgate/tangent-tie
---

**Closed by `embedgate/tangent-tie`.** The tie brings how the two edges part each way along their tangent (`tied_vertex::read_meeting`, `rest_facts::MeetingPart`), with the distance between their two points at the meeting counted against it, and each face takes the two as ordinary ties between the cut pieces (`clearance::boundary_of`). The first witness reads `Embedded` (`record_ties::a_tangent_on_a_drums_rim_is_shared_by_its_parting`). The finding below is as it stood.

**What the census's 15 tests do now.** Every tangent meeting in them ties, and none is freed by this alone. All 15 next refuse `BoundaryCrossesItselfUndecided { why: Curved(Unreadable) }`: tier 3′'s link at a planar face that holds both edges at the point (`tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face`). Behind that each holds a `FaceFace` record, and `a_bridges_minted_edges_meeting_is_quiet_under_its_gap` an edge along a curved face too (`EdgeFaceOffPlanes`).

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

## Spec

The second-order reading this waited for exists: the question reads a face tangent to another's surface at a vertex they share alone at order two (`injective::tangent_at`, PR 10025), and holds it to a fact of tier 3's (`held_to_facts`). At a meeting inside both edges there is no vertex of the body, so tier 3 kept no fact. The tie has to bring it.

**What the record states.** A confirmed edge–edge record of a decided point meeting: the two edges meet at one point inside both. It says nothing of how they part. Unchanged.

**The fact it is built from.** How the two edges part at that point, decided one order down, exactly as a tied vertex's is (`tied_vertex::read_tie`): the difference of their curvature vectors square to their one tangent, as a sagitta at the shorter extent, read at that extent from below and from above and acted on only where the two agree. The extents are from the meeting's parameter to each edge's ends, so there are two arms, one each way along the tangent.
- `census::ties::meeting_of` reads it where `crosses_at_first_order` is not `Some(true)`. A `MeetingTie` holds either the crossing or this parting, so none can be made with a tangency unread.
- `clearance::PointTies` cuts each rim at the meeting's parameter already. Each face's facts then get two ties at the cut's name, one for each way along the tangent, between the two cut pieces that leave it that way, with each piece's end (`injective::Tie`).

**What must refuse**
- a parting in band, or read apart by the two bounds; two edges that curve alike there: `EdgeMeetingTangent`, as today;
- a meeting whose tangency is undecided (`crosses_at_first_order` `None`) and whose parting is undecided;
- a tie whose parting lies within one face's own surface, for that face's pair: `held_to_facts` already reads the part along `∇ψ` alone;
- two faces that do cross at the tangent point: tier 3′'s sides, and the question's bend and depth over the cell.

**First witness.** `record_ties::tangent_wedge` on the unit drum: tier 3′ ties the decided tangent, and the question reads `Embedded`. Granted unread, the same body reads a false `Crosses`. Its must-refuse neighbours: the wedge's edge bent to hug the rim within the band, and the wedge sunk so that it cuts the drum.

**Mutants:** the tie granted with its parting unread; one of the two arms used both ways; a piece's end swapped; the parting's sign turned over.

**What comes after, on the census's bodies.** Tier 3′'s link at a planar face that holds both edges at the point refuses `Curved(Unreadable)` (`tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face`), and the `face_face_touch` bodies also hold a `FaceFace` record. The census's 15 tests are counted at their first refusal, so how many this alone frees is not known.

**A second body waits on a fact for that reading** (PR 10239's review, 2026-12-23): a part
cornered inside a drum's wall, one edge tangent to the wall square to its ruling. The
corner's tie is granted, since a cylinder face is punctured, and the edge leaves the
wall at second order. The question still refuses it `Uncertified { Departure }` with PR
10025's reading in, after 11 to 13 s alone in CI's build settings. The gate refused
`VertexCurvedFace` at once before. Which fact the vertex's tie would have to bring was not
traced.
