---
id: the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous
kind: unit
title: Whether a shallow wedge passes the embedding question depends on its pose, because between two faces that share an edge a pair of cells off the edge is read by distance, which refuses or convicts where only the angle's reading may speak
status: closed
closed: 2026-12-15
opened: 2026-11-22
priority: P1
cost: H
branch: embed/wedge-clears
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

## Measured (2026-12-05, main `00b58e1e4`; probes on `origin/embed/wedge-trace`, `7ee97de006`)

- **The edge of failure is twice the clause's.** With the far end 19.9ε
  apart the body refuses `Budget { Depth 40 }` in every pose that
  builds, at `f64` and `Interval`; at 20.1ε it is `Embedded` in every
  one. The clause's number at 19.9ε is 19.9ε, past K·ε, so a valid body
  refuses whatever its pose. At exactly 20ε the outcome is rounding of
  a margin equal to the band, which is the pose dependence first filed.
- **The cause is the distance reading on the half the first cut leaves
  off the edge.** The walk halves the narrower face at its chart
  middle, 5 m out. The half holding the edge is certified at once by
  the angle (sine 1.99e-9 levered at 9.61 m, asked once, definite in
  every run). The far half's ball is clear of the edge, so it is read
  by distance, and its gap runs from K·ε at the cut to 2·K·ε: never
  clear. The walk converges on the cut and ends at depth 40.
- **Routing alone moves the refusal, as the designers found**, to
  `Uncertified { Departure }`: the routed far half holds no shared
  edge, and `sign_on`'s `Zero::None` arm reads the separator's value
  over the cell against the band, where its low end is exactly K·ε.
- **Routing plus the strip passes.** The certificate asked on the
  cell's rectangle grown to hold the shared edge (the existing
  certificate on a larger rectangle of the same window): 19.9ε and 20ε
  are `Embedded` in all seven building poses at both scalars in 13
  splits; 500ε and 25ε are unchanged.
- **What else it moves.** The tour walk's 85 bodies keep every verdict
  (receipts move on 22, mostly fewer splits; summed time 48.5 s against
  48.2 s). No valid body newly refuses in what was run. Seven rows of
  main hold a verified crossing between faces that share a cell; under
  the prototype five of them read `Uncertified { Departure }` where
  main reads `Crosses`, and none reads `Embedded`:
  `the_carvetail_fold_is_refused_at_its_seam_and_never_holds` and
  `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded` (the
  faces share an edge), and three `a_flap_through_…` rows (the faces
  share one vertex only). The sweep's fast set took 36 to 50 s under
  the prototype against 9 to 10 s on main; not attributed.
- **A curl-back that touches is built by no door found**: at height 0
  the profile refuses, at 5ε it escalates. Curl-backs standing 2e-8 m
  to 1e-2 m clear are `Embedded` on main and under the prototype.

## Spec

Letter H. Tier: dual, under `docs/SECOND-REVIEWER-PROTOCOL.md`: the
strip is a new way for the certificate to certify, and the routing
changes what five crossing bodies are told.

1. **`Bound::pair` (`clearance.rs`)**: for two different faces that
   share an edge, a pair of cells that distance does not clear goes to
   the certificate with every shared feature as near. For such a pair
   the distance branch offers no violation and no terminal refusal.
2. **The strip, in the certificate (`injective.rs`), not in
   clearance**: where a piece holds no shared feature, the pair is
   asked on the hull of the piece's rectangle with the shared cell's
   chart box (the boundary rows' boxes, not their ends only), and a
   certificate on the hull discharges the piece. The site's doc carries
   the argument: what the certificate claims of a pair of pieces, and
   why a claim on a larger piece of the same window holds on the
   smaller. `Zero::None`'s value-against-the-band arm stays for pairs
   that share no cell.
3. **Faces that share a vertex only** are routed by the same rule only
   if a body's verdict comes to rest on it: the taper of
   `a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget`
   `Embedded` in every pose that builds. If the strip to a vertex does
   not certify it, vertex-only pairs stay as on main, the three flap
   rows keep `Crosses`, and that row stays open with the measurement.
4. **Pins**: the 19.9ε and 20ε wedge `Embedded` in every pose that
   builds at both scalars; the 500ε and 25ε wedge unchanged; a
   curl-back body standing clear `Embedded`; each row that moves from
   `Crosses` to a refusal re-pinned at the refusal it reads, by name,
   with the faces and the shared cell in the assertion; a crossing body
   beside a shared edge never `Embedded`.
5. **Mutants, built, red by name**: the routed pair certified without
   being asked (red on the carvetail fold and the tipped base); the
   hull's presentation not recomputed; the strip without the routing
   (the wedge stays refused).
6. **Cost**: the sweep's fast-set time under the change is attributed
   before the report, each added row is timed alone in the gate's
   profile, and the fast sets are compared with base.
7. **Not in the unit**: a zone or any new extent read; a change to
   `parts`' lever; the census.

Filed with the unit: a real crossing between faces that meet is refused
without a witness (Ev was told on PR 7994); whether a reading that is
not distance's can point at it, such as a certified change of side away
from the shared cell, is a design row.

## Closed

Landed with PR 8359 (`embed/wedge-clears`), merged 2026-12-15 (`a9b26d2807`) after its review (`docs/second-reviewer-log/rows/PR-8359.md`). Between faces that share an edge, a distance between their cells only clears, and a crossing is shown by its change of side. The row was left `dispatched` at the merge; it is closed here, 2026-12-20.
