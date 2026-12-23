---
id: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band
kind: issue
title: The rest of an edge that meets what two faces share is asked past where it first leaves the band of the other face (DESIGN [topology.tiers]'s second distance, not built by near-run)
status: dispatched
opened: 2026-12-14
priority: P1
branch: embed/rest-ask-wired
blocked_on: [a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim, placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe]
---


`docs/DESIGN.md` `[topology.tiers]` (its bullet "The rest of an edge
that meets what they share", under "Faces that meet, and a face read
against itself") asks three distances
beside what two faces share. `embed/near-run` (PR 8408) builds the first
and the third (`topo::clearance::part_distance::ask`: a part off what
they share, and neither face wholly inside the other's band). The second
is not built:

> **The rest of an edge that meets what they share.** An unshared
> edge that does meet what they share is followed from each of its
> ends on what they share to where it first leaves the band of the
> other face. The rest of the edge, past where it first leaves, is
> more than the band from that face. An edge that never leaves the
> band refuses.

**Waiters.**
- `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`
  may not merge before this: main's certificate gate (tier 3's kept far
  run) is what reads these edges today, so near-run with the gate in is
  no regression, and the gate's removal without this is one.
- EMBEDCORNER's
  `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`
  (P1) is parked on it. Its witnesses: `sweep`'s
  `a_box_along_a_fillets_line_arc_junction` tests
  `a_box_along_the_junction_at_rest`, `a_box_along_the_junction_turned`
  and `a_box_along_an_inflection_ruling` (EMBED log, 2026-12-12 22:50Z).

**The shapes it must read.**
- An edge with one end on what the two share that swings away and comes
  back within the band of the other face beside it (the shallow pinch,
  which superseded row
  `an-edge-that-meets-the-shared-edge-and-returns-into-the-band-beside-it-is-read-by-nothing`
  described).
- An unshared edge with both ends on shared vertices that bows into the
  band of the other face between them (both reviewers of PR 8408).

**What near-run gives it.** `part_distance::distance_to_face` reads any
piece of an edge (`PartAt::Edge` over a span) against the other face as
trimmed, by placement and then by cells, from below and from above; the
rest of an edge is such a piece once the place it first leaves the band
is found. Finding that place from each end on what is shared is this
unit's own reading.

**Dispatched 2026-12-20** (brief `briefs/brief-rest-of-an-edge.md` @ `244e322596` on `embed/w3-briefs`). The measure-first answer stopped on a design fork: where the edge leaves the band, its distance equals the band, so no finite reading decides that piece, and the clause does not say what a reading may concede there. Any concession either lets a return close to the leave go unread, or refuses an edge that leaves tangentially. The fork is with designers (`analysis/design-fork/where-an-edge-first-leaves-the-band`).

Measured on `0989f6cd3b`:
- The pinch (a neck prism, the top cap's edge returning to within 0.5 band of the cylinder wall) reads `Embedded` at its pair on both main and near-run. So main's gate does not read this shape either.
- The whole body is refused through another pair's part ask.
- An isolated return needs a free-form edge or a non-convex curved face.
- EMBEDCORNER's three witnesses read no `Crosses` on either tree.

## Ruled (2026-12-20, EMBED orchestrator)

Ev approved two levels on PR 9619 ("sounds good!"), merged 2026-12-20. Beside what two faces share, an unshared edge is read as a head within the band to the model's precision (today's means: greatest distance at most K·ε + ε, from above by points decided on the face) and a rest more than the band. Nothing locates the cut. An edge with no rest refuses, and an edge of no extent is asked nothing.

The build waits on `placement-decides-at-the-trims-certified-error-in-both-steps`. After it lands, this unit also owes:
- the stall stop for readings whose cuts stop paying with the low end
  in the band (built: `part_distance::STALL_CUTS`, refusing as
  `BandGap`). It does not stop the 4 pyramid rests at s = 1e-6 (4 at
  s = 1e-5 at ε 1e-9) that run to `RUN_CUTS`: their high end keeps
  creeping, so their cuts pay. Those rests are coplanar with the face
  and parted from it only through its trim, the case of
  `a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head`;
- the sign check on those 4 pyramid budget rests;
- the EMBEDCORNER witnesses.

## Wired once, measured, unwired (2026-12-20)

The reading lands without the ask. `Keyed::rests_beside`, `split` and
`within_band_from` are built, and the stall stop is in
`distance_to_face` (it stops the slit ring's edge at the band; the
pyramid's budget rests are the trim row's). `part_distance::ask` does not yet ask rests. A
trial wiring (commit `c4894d83d8` on `embed/rest-of-an-edge`) asked
them beside the part ask and the wholeness ask. Run on that head:
topo ci 5451/5453, sweep ci 3054/3055, the diff's slow set 63/70 in
topo. The failures fall into four groups.

- **A rest parted from the other face only through its trim** spends
  `RUN_CUTS`. This covers the fin crown at every pose and the
  vertex-alone pyramid at `s = 1e-5`. See
  `a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head`.
- **A head that stops short** leaves the rest starting inside the
  band, so it reads `InBand`. The from-above reading cannot place the
  edge's feet on the other face where they lie in a thin sliver beside
  its trim.
  - Example: the taper's control in `near_run_bodies`. Edge `5v1` runs
    0.001 rad in-plane from P's boundary edge. Its head stops at
    0.0029 against a true leave near 0.22, and its rest starts
    1.4e-10 above P.
  - The lens wall reads the same way, at 4.9e-10.
  - The EMBEDCORNER witnesses gain 52, 52 and 136 such `Sliver`s at
    6.8e-9 and 9.8e-9, where main has none.
- **Box-scalar families.** The rest is read decorrelated from the other
  face, so the family's width stands between them. At `Sym<Interval>`,
  h = 1 ± 1e-2, `a_box_family_holds_at_sym_interval` refuses
  `BandGap (0, 0.02)`.
- **Reasons the design changes.** The whole turned slab refuses at a
  strut's edge with no rest, before the caps' bracket. The band-thin
  face of `a_face_wholly_within_the_band…_refused_by_wholeness` refuses
  at an edge with no rest before the wholeness ask. Both refusals are
  what `[topology.tiers]` asks for, so those rows change with the
  wiring.

The wiring waits on the first three, each its own row (EMBED orchestrator, 2026-12-20):
- `a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head` (P1);
- `a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim` (P1, design);
- `the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier` (P2). When the wiring lands, the ask stands down at box scalars until that row is done.

The fourth group's row updates (the whole turned slab, the band-thin face) ride the wiring PR.

## The wiring dispatched (2026-12-22)

`embed/rest-ask-wired`, stacked on PR 9718 (brief `briefs/build-rest-ask-wired.md` on `embed/w3-briefs`). The trim's group is settled by PR 9713 and the short head's by PR 9718. The ask stands down at box scalars.

**Review tier: single, FULL, letter M**, logged before any draw: the ask can only add refusals, so a mistake costs a valid body and cannot admit a bad one; the reading it calls had two reviews. (EMBED orchestrator)

## Wired (2026-12-22, `embed/rest-ask-wired`), held for the readings under it

**Review tier: single, FULL, letter M** (EMBED orchestrator, 2026-12-22, before any draw): the ask can only add refusals, so a mistake costs a valid body and cannot admit a bad one; the reading it calls had two reviews.

`part_distance::ask` asks each pair's rests after its parts and before
the wholeness ask, which is asked only of a face with neither.
- An edge its heads hold whole refuses as a `Sliver` naming it
  (`StrangerPart::WholeEdge`).
- A rest read in the band refuses as a `Sliver` naming the edge only
  after heads that finished: a head that stopped at the cutter's floor at
  a point past the band. After any other head it refuses as a budget
  naming the edge and how far the head reached (`CellBudget::HeadCuts`,
  `HeadFloor`).
- `part_distance::RestAsk::at` decides the stand-down from the scalar
  (`ScalarLanes::ROUNDED`), in one place: `Interval`, and `Sym` and a dual
  over it. A point body at `Interval` stands down with the families,
  since no width tells them apart but by a length chosen for it.
- The census exception of `[topology.tiers]` (an edge with no rest that
  the census reads lying in the face) is not built here: the question is
  handed no records. A crossing the walk proves still outranks the ask.

**It cannot merge as measured**: valid curved bodies refuse at `f64`.
Measured with `embed/rest-head-edge-any-carrier` @ `7f389498c` merged in,
opt level 1, over the 295 slow `f64` rows of the 37 `sweep::all` suites
that ask the question. 63 rows hold a rest that does not clear, and 25
more met the 300 s cap with their asks unfinished. Every row that pins a
crossing stays green. Sweep's whole fast set is green, and the lens wall,
the fin crown and the vertex-alone pyramid are too.

The causes, all in the reading and none in the ask:
1. **The head on a boundary edge that is no line or circle**: mended by
   PR 9856. The lens wall was this.
2. **The head on a face whose chart has a singular point.**
   `cell_region::near_region_lifted` answers `Undecided` at once there
   (`chart_singular`: every torus, sphere, spindle and cone), so the
   surface never decides a piece and the head stops at the vertex's reach.
   By closed form on `the_coaxial_seam_is_embedded_at_f64`: the edge
   leaves the torus at chord 2.2e-8 and its head stops at 1.1e-8.
3. **The rest from below on a curved face, or for a curved edge**: the
   head stops at the true leave, the rest truly clears, and the reading
   spends its cuts, reaches the floor, or stalls at the band. The trim's
   distance is read in place of the cells' for a straight part over a plane
   alone (`part_distance::by_projection`).
4. The circle against the cone (`…two_tipped_cones…`) is cause 3, ending
   at the stall.
5. **The head beside a stop with no certified error.** A stop the trim
   gives no error for is cleared at the whole band
   (`cell_region::StopError::Band`), so a foot within a band of it is not
   placed inside, and a straight edge over a plane face stops short: at
   chord 1.1e-8 of a leave at 1.6e-8
   (`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`).
   Row: `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`.
6. **The head against a spline face**: its carrier has no signed form
   (`farthest_from_carrier` is `None`), so only the vertex, the edges and
   the middle decide. Seen on
   `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64`.

**The cost.** The rests that clear are what costs, on curved faces read by
their cells: over the first twelve bodies of the tour (`embed_walk`,
release, each reading `Embedded` with and without the ask) the question
takes 9.2 s without the ask and 561 s with it, 490 s of that in 2679 rests
and 55 s in their heads. Rests of circle and line edges against cylinder
faces are nearly all of it; the slowest is 6.6 s. The tour's rocker goes
from 0.6 s to 156 s.
