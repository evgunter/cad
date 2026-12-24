---
id: an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane
kind: issue
title: The census refuses an edge-face curve touch typed, away from a conventional vertex: no lane reads an edge's carrier lying in a face (a circle in a plane, a line in a curved face)
status: closed
opened: 2026-10-10
cost: H
priority: P0
branch: reachhold/line-in-a-curved-wall
closed: 2026-12-23
pr: 10042
---


Found by CONTACTHOLD building `at-rest-records-are-unordered-cell-pairs`
(PR 2 of its stack).

`census::confirm_edge_face` (`crates/topo/src/census.rs`) confirms an
edge–face record on a line and a plane by reconstruction, and one off
them only at a conventional vertex of its edge lying in the face (the
case the boolean's carry writes when a vertex-on-face record's vertex
is a closed edge's conventional vertex). Anywhere else, such as a curved
edge whose interior rests on a face at a point the topology does not
hold, or a circle lying in a plane, it refuses
`CensusUnsupported(ContactLane(NotCertifiable))`, so a boolean carrying
such a rest refuses at its result gate where it used to refuse
`CurvedRestUnrecorded` at its carry. C3 says the locus of an edge–face
curve touch is the edge's carrier. What that lane certifies for an edge,
which has no normal of its own to oppose the face's, is a design
question: coincidence of the carrier with the face's surface over the
schedule, region confinement, and a point touch's isolation. The census
never clears on this record (it backs only the conventional vertex's
touch), so the refusal is the sound side.

## 2026-10-11 — the producer waits on this lane too (FLUSH)

The boolean now records a LINE edge's span lying in a plane face or
along a line edge (`boolean::ops::record_spans`, FLUSH's
`an-apex-edge-…`). It mints nothing for a curved edge lying in a face
(a circle in a plane) or for a line in a curved face (FUSE's parked
`a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`).
Minting either today would turn a correct body into this row's typed
refusal at the result gate. When the lane lands, the same function is
where the op records them.

## 2026-10-12 — a carried edge–face record now refuses the next op (CONTACTHOLD)

`contacthold/face-face-touch-row` gives an operand's edge–face and
face–face records a carried kind (`OperandRecords::ef`, `::ff`), so a
record that `ContactRecords::carried` used to drop now goes through the
one carry, whose landing is this census's confirm
(`records::landings`, `census::RecordConfirm::meets`). Where this lane
is missing, the carry refuses `CarryRefused { Unread }` instead of
dropping the record.

Measured: a rod (r 0.5, vertices off the ruling) resting on a plate's
side face unions into two solids whose records hold the face–face pair
and two edge–face pairs, the rod's cap circles each touching the plate
face at one point of the arc's interior with no vertex there. 3′ of
that union refuses `CensusUnsupported` on both cap edges (this row's
message), and a second union bridging the rod to the plate, carrying
every record, refuses `CarryRefused { Unread }` on the first. Carrying
the face–face record alone, the bridge lands it and passes 3′
(`sweep` `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`).

That is a point touch of a curved edge, not a curve touch: the lane this
row owes has to say what it certifies for both, and the CONTACTHOLD
brief that found it asked for the curve-touch entry at P1, since the
face–face record's own ends are such points.

## 2026-10-13 — the point touch reads; the curve touch is what is left (CONTACTHOLD)

`contacthold/point-touch-reading` builds C3's point-touch reading
(`census::point`): an edge–face record of a circle on a plane or a line
on a sphere is confirmed at the carriers' touch point (κ_rel definitely
positive, coincidence within ε, the point strictly inside both cells),
read stale apart or crossing. This row's measured case, the rod's cap
circles on the plate face, now reads: `plate ∪ rod`'s 3′ refuses
nothing on the cap edges, and the bridge carrying every record answers
with 3′ Ok. Narrowed to the curve touch: a circle lying in a plane away
from a conventional vertex still refuses typed (the message now says
"a circle lying in a plane"), and a line in a curved face, and the
other carrier pairs (a circle on a sphere or a cylinder, a line on a
cylinder) refuse naming the point lane's coverage.

## 2026-10-17 — parked on the D10 hold, moved from RESTREAD

RESTREAD read this row against the D10 hold (`docs/DESIGN.md`, State of
the build) and the open [ev] PR 4666 (the census records what it
decides): it stands on contact records, declared pairs or the shape of
at-rest findings, which INTENT stages 4 and 5 rebuild. Per RESTREAD's
plan (a row needing declared pairs or contact parks and moves to
CONTACTHOLD), it moved here by `git mv` with its id unchanged. Priced
`M` where it carried no cost. (RESTREAD orchestrator)

## 2026-10-25 — banded P2 (band rule)

`a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`
(P2) is parked on this row, and the line-in-a-curved-face case its title
names is the lane that row's producer waits for. A blocker inherits the
band of what waits on it (`work/README.md`, Priority), so this row,
unbanded until now, carries P2. Its own blocker, the D10 hold, is P0.
(band-rule triage)

**Re-read 2026-10-29 (INTENT, D10 hold):** released, flagged `design`. Its D10 ground is built: stages 4 and 5 are done, and `census::confirm_edge_face` (`crates/topo/src/census.rs:9608`) still refuses the curve touch typed (`census/point.rs:301`). The open question is the row's own: what the lane certifies for an edge, which has no normal of its own. It is weighed before a lane builds it (INTENT orchestrator, on #6051).

## 2026-11-01 — the producer is the sweep now; a conic in a plane stays out (PARTING)

`parting/sweep-records-edge-in-face` retires `boolean::ops::record_spans`:
the reduction sweep records an edge-face record for each piece of a
line edge lying in a planar face that the face holds
(`boolean::reduce::settle_in_plane`, fed by the line lane's coplanar
arm, `LyingIn::Plane`). The sweep also decides a conic lying in a plane
face's plane (`ConicPlaneMeet::Parallel`, offset decided Zero in
`reduce::sweep_direction`) and keeps only its ends; it mints no record
there, because `census::confirm_edge_face` would refuse that record
`CensusUnsupported` (a circle in a plane away from a conventional vertex)
and the carry would refuse the op `CarryRefused { Unread }`. When this
lane lands, that arm is where the conic's record is minted, beside the
line's in `settle_in_plane`; curved faces (`LyingIn::Curved`,
`LyingIn::Along`) likewise.

## Merged in: `the-census-reads-no-conic-edge-lying-in-a-face` (2026-11-25)

Folded in at the CONTACTHOLD cleanup (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): the same mechanism, fixed by the same change. Its title was: The census's edge-in-face passes read straight edges only, so a circle lying in a face it does not bound passes unread. Its body follows, headings demoted.

Found by a PARTING designer (2026-11-01), read and measured: census
pass 4 and `sweep_edge_in_curved_face` (`census.rs`) take line edges
only, so a closed circle lying in a plane face it does not bound, with
both walls going into the face's material, passes the full census (the
fixture: a slab `brick((-3,3),(-1,0),(-3,3))` less the full revolve
about y of the triangle `(1,0),(0.5,-0.5),(1.5,-0.5)`, merged coplanar).
Also read: `sweep_edge_in_curved_face` leaves a touch from outside "to
the records", yet nothing demands that record, so the census passes a
contact it found with no record behind it.

The same designer reads the curve-touch confirm as "the edge's carrier
lies on the face's surface, and the face holds the piece" (C3 names the
locus as the edge's carrier), which `slit::carrier_on_surface` already
reads for a conic in a plane: worth handing to whoever weighs
`an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane`.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## 2026-12-23 — claimed by REACHHOLD at P0, with its producer

The door census (`boolean-door-runs-the-census-over-its-result`, P0) is
parked on this row. Measured on `87e0a5610` over the `ci` corpora
(branch `reachhold/measure-cross-solid`,
`analysis/reachhold/cross-solid/summary.md`): in 11 results two solids
touch along a line that one solid's edge draws in the other's curved or
plane face, and only its two ends are recorded, each on the other
solid's rim. By test: `two_tubes_in_the_zero_band` (6),
`a_cylinder_resting_on_a_box_top_grazes_along_a_line` (3) and
`a_notch_beside_a_tangent_ruling_reads_its_run` (2). Those bodies are
right. With the search between solids on (PR 9881) a meeting no tie
states refuses, so each would.

**The question the `design` flag held is answered by ratified text**, so
the flag is off:
- the locus is the edge's carrier, coincident with the face's surface
  within ε along the piece, and its ends are bounded by vertex records
  or the locus's closure (`crates/topo/README.md` C3);
- an edge has no normal to oppose the face's, so its side is its
  material wedge against the face's material (DESIGN D1, one check at
  every contact; `[topology.tiers]`, sides read at every shared curve,
  PR 9881).

The unit is this row, `a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`, and
the edge–face part of CENSUSREAD's
`the-edge-edge-and-point-record-confirms-read-no-material-sides`, which
is the same confirm. A conic lying in a plane face
(`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`)
is read by the same confirm; whether its producer lands with it is the
lane's call. Review tier: single, FULL. Difficulty: H.

## Closed (2026-12-23, `reachhold/line-in-a-curved-wall`)

`census::confirm_edge_face` confirms a line edge in a cylinder or cone
face along its own line: on the carrier within the band, a run of it
inside the face, each end of a run bounded by a record, and, at the gate
and for two solids in the census, the edge's wedge clear of the face's
material. A line in a plane has its sides read at the gate the same way.

What is left has a home:

- A curved edge lying in a face, both the confirm's lane and the census's
  search for one no record names (the merged-in row above):
  `work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`.
- A wall tangent to the face where one of the two is a cone, held on its
  citation: `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`.
