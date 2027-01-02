---
id: a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation
kind: issue
title: A recorded tangency past the tangent certifier's set is held on its citation at tier 3: the census has no lane that confirms it
status: open
opened: 2026-11-22
priority: P1
cost: M
---


Found in the review fix pass of PR 7124 (`embed/records`, 2026-11-22),
ruled by the EMBED orchestrator the same day against the unit's
ratified text ("its result names the bar it paid (tier 3, or 3′)").

**The shape.** A plate (−2..2)²×(0..1), a neighbour (2..300) flush
with it along x, and a rod of radius 0.5 leaning 0.1·ε rad toward the
plate's y = 2 face, tangent to it within the band over the pair's own
extent (`crates/editor-core/tests/union_fold_face_face_touch.rs`,
`a_merged_face_far_longer_than_the_pair_holds_the_pass_s_line`). The
union's fold decides the tangency over the pair's extent and records
the face–face touch, citing its row. The neighbour's face merges with
the plate's, so the record lies on a face 298 long.

**What the census answers.** The plate and the rod alone, either
order: confirmed. Any of the four member orders with the neighbour:
`CensusUnsupported { FacePair, ContactLane(NotCertifiable { "a
face-face record on two carriers with no closed-form tangent locus
(plane x cylinder along a ruling, parallel cylinders)" }) }`. Over the
merged face's extent the leaning carriers have no tangent locus the
certifier holds, so it reads nothing.

**What the gate does** (`census::confirm_only`'s `reading`,
`crates/topo/src/census/confirm_only.rs`): this is the one cause it
classes as no lane. The record is held on its citation and the body's
bar is `Bar::Tier3`, pinned by
`union_fold_face_face_touch::a_record_no_lane_reads_is_held_at_tier_3`.
Every other cause the confirmation can raise refuses.

**Owed.** A reading that confirms a recorded tangency where it was
decided: over the extent its op decided it at (a record "is read where
it is minted and carried by lineage", `[ev]` PR 4951), or a certifier
whose set holds a tangency within the band over a longer face. Until
then a body holding such a record is tier 3, and nothing downstream
may read it as tier 3′. Population on 2026-11-22: one test in the fast
set reaches this class; the slow set, the tour and the demos are
logged in PR 7124's body.

**After PR 7124's second fix pass (2026-11-23): what the reviewers
showed, what closed, what remains. P0** (EMBED's orchestrator;
HELDRECORDS may re-band): it is the unit's own property, bounded.

*Demonstrated.* `sweep review_7124_delta_probes::red_no_record_between_bodies_that_touch_nowhere_is_held`,
red on `bbb6955172`: a rod and a block 9.5 apart, two rods 19 apart,
joined; of 560 planted records, one cell from each body, 24 were held
at `Bar::Tier3`. Their lanes answered "not mine" having read no
distance. A caller's `Built::recording(...)` reaches the gate with
such a record, so a public call made a finished body holding a false
one.

*Closed.* "No lane" is no longer one cause's name.
`ContactRefusal::NotCertifiable` carries `reach`, stated where it is
raised, and a gate holds a record only on `ContactReach::NoLane`, and
only once the pair's separation is read (`census::confirm_only`): the
Boolean's narrow phase over the two cells' covers (the axis between
them, the world's axes, each planar cell's normal) and their boxes. A
pair decided apart refuses stale. Everything else that was
`NotCertifiable` is a reading that ran and did not decide
(`ContactReach::Unread`: a trim the containment door does not read, a
face with no extent or no surface, a span bound the schedule did not
reach, a meter that refused, a torus outside its convention) and
refuses. The two shapes the tangent locus names needed nothing more:
a plane parallel to a cylinder's axis and two parallel cylinders
already read their carriers' gap and contradict a record of a pair
apart (`sweep a_record_no_lane_reads`, four rows). The reviewer's row
is green.

*What can still be held unconfirmed.* A record of a kind that says
`NoLane`, whose two cells no separating direction above parts. The
kinds: two carriers with no closed-form tangent locus (a plane across
a cylinder's axis, cylinders whose axes are not parallel, any other
pair of kinds: this row's shape, the one a suite reaches with a true
record); a kind outside the rest inventory; a pair outside the jet
certificate's span-bound lane, or with no span bounds; an edge lying
on a face's carrier away from a conventional vertex. Demonstrated,
and asserted as held so that it goes red when this row is done:
`sweep a_record_no_lane_reads::a_false_record_no_lane_reads_and_no_axis_parts_is_still_held`,
a rod standing in the notch of an L-shaped prism, its foot circle on
the carrier plane of the prism's top and 0.25 clear of the top,
recorded as touching it and held at tier 3. A second shape, in the
same file: `a_wall_against_the_cap_of_a_block_it_touches_along_a_ruling_is_still_held`,
a rod against a block's side, whose wall and the block's cap meet only
at a point on both boundaries; the wall recorded as touching the cap
is held at tier 3. A caller's `recording(...)` reaches both.

*The fix is the census's missing lane*, not anything about the
citation: the ratified end state is that the census confirms the
record (`crates/topo/README.md`, tier 3), so each kind above owes a
reading, and "held on its citation" is the shortfall until it has
one. The citation is the document's trail and is not what certifies a
record.

**Nesting defeats the axis set** (PR 7124's last review, 2026-11-24).
The separation reading tries the axis between the two cells, the
world's axes and each planar cell's normal. A planar face across a
cylinder's axis that lies inside the cylinder's footprint is parted by
none of them. Demonstrated by a reviewer and pinned as held: a tube
joined with a block, or a thin rod, wholly inside its bore, 0.3 clear:
a planted record between each of the tube's cylinder faces and each
inner cap is held at tier 3, 16 of 16
(`sweep a_record_no_lane_reads::a_cap_nested_in_a_bore_is_still_held_against_every_wall`
pins the block's eight). A pin in a bore is the commonest assembly
there is. The notch has a second shape too, the rod's wall against the
L's top (4 and 8 of 532 held in the same reviewer's plants;
`…::a_wall_in_the_notch_of_a_plane_across_its_axis_is_still_held`).

*The first thing to try*: the cylinder's radial direction as a
separating axis in `census::decided_apart` (through the nearer cell's
anchor, perpendicular to the cylinder's axis), which parts a cap in a
bore from the bore's wall by the 0.3 between them. Not added in PR
7124 by ruling: it is this row's.

*More kinds say "no lane" since that review*: a face whose trim the
containment door has no reading for (four sites, one constant,
`census::TRIM_OUTSIDE_THE_CONTAINMENT_DOOR`), and an edge and a face
the curve × face reading has no arm for (an unbuilt pair, a spline
arm). Each was `Unread` and refused; a kind outside every lane is not
a reading that ran, and refusing it would refuse a true record of that
kind for good. Neither reviewer could construct a record at either.

## 2026-12-06 — the kinds a suite reaches are read; what is still held

`heldrecords/held-tangency` reads the kinds the pinned rows reach:

- **The true record over the merged face** confirms. The census reads a
  face pair's carriers once, over the two faces' meet, what their covers
  share (`boolean::common_reach`): the extent a touch is used over, as
  `[ev]` PR 8582 rules (the topo README's tier 3′ clause: a pair's number
  is read over the extent its verdict is used over; a touch over the
  faces' meet, a coincidence over their union). The 298-long neighbour
  does not lengthen that lever, so the union is tier 3′
  (`union_fold_face_face_touch::a_tangency_recorded_over_a_merged_face_confirms_at_tier_3_prime`).
- **A plane across a cylinder's axis** (a cap against a wall, in a
  bore, in a notch, at a ruling's end) is tangent to it nowhere: the
  lane's own tilt row decided nonzero (`TangentLocusError::Unsupported`, `crossed`)
  contradicts the record.
- **Two cylinders on skew axes** are read as a point touch on the axes'
  common perpendicular (`census::point::skew_cylinders`): apart or
  crossing there contradicts the record, a relative curvature in the band
  escalates.
- **An edge lying on a face's carrier** is stale where it is apart from
  every edge of the face's boundary and a point of it is placed `Out`.

The four "still held" rows of `sweep a_record_no_lane_reads` assert the
refusals now. **Still held**, each with `ContactReach::NoLane` at its
site, and each reachable by a caller's `Built::recording`: an edge
lying in a face's carrier inside it (a curve touch, certified by the
jet schedule along the edge, which the census has no lane for); two
carriers outside the locus, its coaxial circle and the point lanes (a
sphere against a cylinder off its axis, a cone, a torus off its
coaxial circle, a spline); a kind outside the rest inventory; a pair
outside the jet certificate's span-bound lane or with no span bounds,
and a scalar with no certification lane; a trim the containment door
does not read; a curve × face arm not built. A false record of the
second kind is pinned held:
`sweep a_record_no_lane_reads::a_ball_off_the_axis_of_a_bore_is_still_held_against_its_wall`.
So `Bar::Tier3` on a held record stays, for these kinds only.

## 2026-12-07 — PR 8476 merged; re-banded P2 (HELDRECORDS orchestrator)

The case a suite reached is built. The census reads a face pair's touch over the two faces' meet (Ev's PR 8582), and the TRUE record over editor-core's 298-long merged face confirms at tier 3′. A plane across a cylinder's axis is contradicted. Skew cylinders read on a point lane. An edge on a carrier is read outside the face. What stays held unread is the list `crates/topo/README.md` gives, each kind owing the census a lane; no suite reaches those today, hence P2. The door's own use of the union extent is P1 `a-glued-tangency-is-decided-and-consumed-over-both-faces-union-at-the-door`. Follow-ups from the delta review are P2: `two-constructions-of-where-two-faces-covers-meet` (which now carries `a-meets-ball-at-interval-holds-both-centres-where-two-radii-are-equal`) and `the-point-lanes-kappa-reorder-has-no-pin-on-the-sphere-arms`.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  the at-rest gate passes a record it could not confirm, on a measured
  body.

## 2026-12-23: an edge's wall tangent to a face, one of them a cone (REACHHOLD)

The confirm of a line edge in a curved face
(`census::edge_in_curved_face_sides`) reads the side of a wall tangent to
the face through the same `Tangent` table, whose line lane holds planes
and cylinders. Where the wall or the face is a cone the record is held on
its citation and the body stands at tier 3:
`sweep a_recorded_line_in_a_face_is_confirmed_with_its_sides::a_line_along_a_cones_ruling_reads_its_walls_lean`.
A cone lane in the table answers both.

## 2026-12-25: a solid's own curved point (CENSUSREAD)

The gate now reads the sides where one solid touches itself at a recorded
point. A point with a curved face or edge that no reading reaches is held on
its record as these are, and the body stands at tier 3
(`census/confirm_only.rs`, `reading`). The bridged rod is one:
`sweep face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`.

## 2026-12-25: false records on a donut, an everyday body (SCALAR)

Found by the reviewer of PR 11058, whose door does not read these pairs. The
bodies are a donut of one face, whole or with a notch, and a pad cut to its
tube. One face-face record is stated by hand, the tube against a face of the
pad, and `finish` is asked:

| Pad | Record on | `finish` |
|---|---|---|
| at rest on the tube | each of its 7 flat faces, none of which rests on the tube | finishes 10 of 14, 4 stale |
| lifted by 1e-6, 1e-3, 0.01 or 0.1, so that it touches nowhere | all 8 faces | finishes 48 of 64, the hollow each time; 16 stale |
| lifted by 0.5 | all 8 faces | stale, 16 of 16 |

The rows are `c8_` and `c10_which_false_records_the_finish_takes` on
`scalar/review-loop-that-winds` @ `5a8b139f61d`.

It is this row's second kind: a plane and a torus, or two tori off their coaxial
circle, which no lane reads, and no axis of `decided_apart` parts a hollow from
the tube that it surrounds. Two faces on **one** torus are the region door's, and
there a false record is refused (3 of 3).

**The order it leaves**: with PR 11058 the true record of a pad's hollow on a
notched donut is refused as unread (`SeamBranch`), and a false one of the same
hollow lifted by 1e-6 is held. A lane for a plane and a torus, and one for two
tori, would answer both rows here.
