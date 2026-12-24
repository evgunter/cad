---
id: a-ringed-walls-pocketed-pair-against-the-plate-holds-its-line-contact-unrecorded
kind: issue
title: The rod and square joined along a ruling, pocketed, then joined to the plate come out one solid whose rod wall and square face touch along the ruling with no contact record, which the at-rest gate reads as a crossing
status: closed
opened: 2026-11-22
priority: P2
cost: M
refs: [a-carried-line-contact-an-op-cuts-is-dropped, a-finished-body-holds-its-contact-records-at-every-door]
closed: 2026-12-23
pr: 10042
---


## Finding

Found by EMBED's lane `embed/iso-end` (2026-11-22), measuring the
at-rest gate on `embed/iso-end-measure2` (`origin/embed/gate-measure`
at `ebb2e6f8e` plus that lane's diff). It was masked until then: the
test's eighth ask refused first (`Uncertified { a: 3v1, b: 14v1,
shared: Edge(12v7), arm: Departure }`, a cylinder carrier read that
lane fixes).

`sweep::all a_pierce_held_in_a_curved_face::a_ringed_wall_holding_the_pierce_builds_either_operand_first_and_pocketed_last`.
The rod and the square prism touch along a ruling of the rod (the
square's edge lies on it, at bearing 0.5 rad), which the joined pair
records (the asks of the join hold `records=2`). The tenth gate ask, at
the Boolean door, is a body of 19 faces and **one solid** whose door
holds **`records=0`**. It reads

`Crosses(Crossing { faces: (3v1, 7v1), stations: [(0.5, 1.28), (−0.2121, 0.655)], distance: 1.29e-15 })`,

where 3v1 is the rod's cylinder wall, 7v1 a plane side of the square,
and the station on the wall is the ruling at chart height 1.28 above the
rod's base, world `z = 1.78`, inside the contact's span (the rod over
`z ∈ [0.5, 2]`, the square over `[0.44, 1.81]`). The pocket, at bearing 2 rad, does not reach the
ruling.

So the witness is the pair's line contact, a true touch, not a false
witness. The body that reaches the gate has lost the contact's record
somewhere between the join and the plate's union (the pocketing
subtract's asks also hold `records=0`). That is either a record an op
dropped (the family of `a-carried-line-contact-an-op-cuts-is-dropped`,
here with an op that does not cut the contact) or one the test's own
fold does not carry into the next op. Not traced to the op that drops it.

Under Ev's PR 7068 ruling, a solid with an in-solid contact refuses
typed for now. Held, this ask would refuse typed. Unheld, it reads a
crossing.

Moved from `work/contacthold/` to `work/heldrecords/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Its test's `joined` helper drops the union's records, and `AtRestBody` holds none yet: re-measure it on `a-finished-body-holds-its-contact-records-at-every-door` (PR 7124) and make it that unit's pin or close it as covered.

## 2026-12-06 — re-measured: not dropped downstream; the join never records the line

Re-measured on `heldrecords/records-on-operand` (PR 8483). The test's
`joined` returns the union's finished body, which holds its records,
and the pocketing `subtract` and the plate's `union` read each
operand's records off it, so no op after the join drops a record here.
But the join records no line. At turns 0.5 and 1.0 the rod ∪ square
pair holds two records, the ruling's ends: an edge–edge crossing of the
square's ruling edge (z 0.44..1.81) with the rod's bottom rim at z 0.5,
and a vertex–face record of the square's top corner (z 1.81) on the
rod's wall. The pocketed pair holds the same two. Each result against
the plate holds only the vertex–face record (the plate takes the lower
crossing). Above the plate the square's ruling edge, z 1..1.81, is an
edge of two of the square's planes lying in the rod's cylinder wall,
and no record backs that line contact at any stage.

Tier 3′ reads it as nothing: the census searches the body for no
meeting its records do not state
(`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`),
which is why the row's crossing no longer shows. The test now pins
what is held (one record, the ruling's top end on the rod's wall),
which goes red under PR 8483's review mutant (subtract dropping A's
records); it does not pin the line. Remaining owed here: the union that
joins the rod and the square along the ruling records the edge lying
in the wall (edge–face), or the row is ruled out of scope.

## 2026-12-06 — the door decides the whole line; recording it waits on the census's curve-touch lane (`heldrecords/ringed-line`)

The door: the sweep's curved arm, `boolean::reduce::curved_face_arm`
(`(Zero, Zero)` arm) and `boolean::reduce::lying_on`. `wall_crossing`
reads the square's ruling edge against the rod's wall as `cross`'s
`Pose::Lies(margin)` (`SpanVerdict::LiesOn`): the whole span lies on
the carrier, decided by a margin, not its ends alone. `lying_on`
splits it where it crosses the bottom rim and certifies each piece's
interior clear of the wall's boundary (`BoundaryCrossing::Clear`), so
the piece z 0.5..1.81 lies wholly in the wall. It mints no record
there: its caller pushes `LyingIn::Curved` and continues, by design,
since `census::point::edge_face` refuses an edge lying on a face's
carrier `NoLane` (`a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`,
parked on CENSUSREAD's design row
`an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane`).

Measured on `heldrecords/ringed-line`: `lying_on` recording the piece
edge–face, citing the `Pose::Lies` margin as an `OnCarrier` row with
its ends' records, gives the rod ∪ square pair three records (the
line's edge–face among them, held on its citation at tier 3), and the
pocketing subtract then refuses `CarryRefused { row: Carried(A),
refusal: Unread { record: 2, cells: [Edge(20v1), Face(3v1)] } }`: the
cut divides the wall, and the carry's confirm has no lane for the pair.
So this row is blocked on the same lane as the parked producer row.

## 2026-12-06 — parked behind CENSUSREAD's curve-touch design row, re-banded P2

The lane's measurement above shows the door decides the whole line, but
minting its edge–face record turns a built op into a typed refusal: no
census or carry lane confirms an edge lying on a curved face
(`work/reachhold/an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane.md`,
`design: true`). This is the third instance of CENSUSREAD's parked
`a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`,
which sits at P2 for the same reason, so this row parks beside it at the
same band rather than pull a design row on another slate up to P1. The
producer half is measured on `heldrecords/ringed-line` at `8d454e7db`
(evidence only, not merged): when the lane lands, that commit is the
door's half. (HELDRECORDS orchestrator)

## Closed (2026-12-23, REACHHOLD's `reachhold/line-in-a-curved-wall`)

The join records the square's edge in the rod's wall, and the pocketing
cut and the plate's union carry it in every order:
`sweep a_pierce_held_in_a_curved_face::a_ringed_wall_holding_the_pierce_builds_either_operand_first_and_pocketed_last`
pins the line beside its top end.
