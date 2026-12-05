---
id: the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous
kind: issue
title: Whether a shallow wedge passes the embedding question depends on its pose, because between two faces that share an edge a pair of cells off the edge is read by distance, which refuses or convicts where only the angle's reading may speak
status: open
opened: 2026-11-22
priority: P1
cost: H
---

## Finding (2026-12-01, two designers; replaces the row's first reading)

Terms. ε is the tolerance (1e-9 m at the default); the band is past ε
and not past K·ε (1e-8 m); at most ε is a Zero. The embedding question
(`topo::clearance::embedded`) reads two faces that share an edge in two
ways: beside what they share it reads how they part, an angle levered
at how far the narrower face runs (`[topology.tiers]`); elsewhere it
reads the distance between them.

**The line between the two readings is drawn per cell of the walk.** A
pair of cells goes to the angle's certificate only while a cell's ball
touches the shared edge (`injective::Local::of`, within K·ε of it;
`Bound::pair` in `clearance.rs` tests `Near::of`). Two faces parting at
a small angle θ are within the band of each other out to about
K·ε / sin θ from the edge, far past that tube. A cell that lands in
between gets the distance reading, which cannot clear it (the faces are
within the band there) and so splits to the depth floor, or, on one
unmerged head, found a gap at most ε and answered `Crosses`.

**Measured on main `18fa612a7`, by both designers independently.** The
body is the `∩` of
`contact9_side_codes::a_sector_parallel_at_a_short_arm_is_coplanar_only_if_its_bounds_read_on`:
two flat faces sharing a 1 mm edge, opening at 5e-8 rad, running 10 m.
- As the test builds it (far end 500ε apart): `Embedded` in every pose
  tried, 9 splits. Tier 3 passes it. It is a valid body: the clause's
  number is the run times the sine, 10 m × 5e-8 = 5e-7 m, fifty times
  the band.
- With its far end 20ε apart (the clause's number is 2·K·ε, so it
  holds): `Embedded` in 2 poses (130 and 146 splits), refused
  `Budget { Depth 40 }` on the two faces in the others (274 to 280
  splits); in two more poses the boolean that builds it escalates
  first. At 25ε and deeper every pose passes.
- The lever is not the cause: in every pose the levered decision is
  asked once and is definite (sine 1.99e-9 at an arm of 10.05 m).

So whether a valid body passes depends on how the walk cuts it.

## The design

**Between two faces that meet, distance may only clear a pair of cells
(they are definitely apart). It never convicts and never refuses.
Whatever distance does not clear is the angle reading's.** That is what
`[topology.tiers]` already says ("there the question cannot ask for
distance between what meets"); it reads no extent and keeps nothing new
on the verdict.

Prototyped by both designers (in `Bound::pair`, a pair of meeting faces
that distance does not clear goes to the certificate with every shared
feature as near): the 500ε body is unchanged; the 20ε body is
`Embedded` in the same two poses in about half the splits, and in the
others the refusal moves from the distance path to the angle reading,
`Uncertified { Departure }` at the shared edge. So the routing alone
does not make the body pass. The angle reading must certify a pair it
owns from the one levered decision already made, including a cell that
does not touch the edge (a proof over the strip from the edge to the
cell). Which step inside `certify_pair_in` fails at 20ε and passes at
25ε is not traced; one candidate is a value read over a cell against
the band (`sign_on`'s `Zero::None` arm) where the levered decision
should stand.

**Not taken: a zone.** Marking the neighbourhood of a shared edge where
the faces are still within the band, and asking distance outside it,
would let a face that curls back and touches its neighbour be pointed
at with a witness. Under the design above that body is refused with the
angle's words instead; it is never accepted either way. The zone is
exactly the extent Ev's ruling on PR 4335 says nothing should read
("That extent (about Kε / sin α) is a level set, not a decision"), so
it is not built unless Ev asks for that message.

## What the unit owes

- First a trace of the root pair's outcome at 20ε, on the tree it will
  build on, before anything is written.
- The routing in `Bound::pair` and the certificate's completion; the
  pin is the 20ε body `Embedded` in every pose that builds, with the
  500ε body unchanged and a curl-back body pinned at its refusal.
- The tour walk and the suites under the routing: a pair that today
  ends in a verified `Crosses` between two faces that meet becomes a
  refusal, and the census's crossings at "a seam between faces a small
  dip apart" are the population to re-measure.
- `embedded`'s and `Embedding::Crosses`'s doc comments say "a
  separation in the band is a coincidence"; the code decides a
  coincidence at Zero and declines a gap in the band. The comments are
  corrected with the unit.
- Wording `Crosses` and the `Sliver` refusal alike is the gate's
  (`[tolerance.recourse]` (i)); not this row.

## How this row was first filed, and what was wrong in it

Filed 2026-11-22 from one verdict that moved on an unmerged head of PR
7334: the 500ε body read `Crosses` at a station pair 4.78e-10 m apart,
9.6 mm from the shared edge. The row asked which text the body should
be told, `Crosses` or "ambiguous". Three things in it were wrong:
- It took the 20 mm over which the two faces stay within ε of each
  other for the clause's lever and concluded the body is not a finished
  body. The clause's run is how far the narrower face runs out from
  what the faces share, 10 m here. `[topology.census]` says of the
  stretch beside a shared cell that it "is not a coincidence, and its
  extent is not a number the census reads".
- It said the verifier reads a separation inside the band as a
  coincidence. The code answers `Crosses` only at Zero; a gap in the
  band is declined.
- It called tier 3's pass and the test that asserts it a conflict with
  the question. Both are right.
The `Crosses` was a false rejection, the same defect as the measured
refusals seen from another head.

**Ev's answer (PR 7994, 2026-12-02):** the fix "sounds good". The
clarifying line offered for `[topology.tiers]` is not taken: "the band"
already means the space between ε and K·ε, so the sentence stands as it
was. The zone is not asked for. The row is a unit to cut, with the
trace first.
