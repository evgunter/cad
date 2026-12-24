---
id: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band
kind: issue
title: The rest of an edge that meets what two faces share is asked past where it first leaves the band of the other face (DESIGN [topology.tiers]'s second distance, not built by near-run)
status: closed
opened: 2026-12-14
closed: 2026-12-24
priority: P0
pr: 10220
branch: embed/rest-ask-wired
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

## Wired (2026-12-22, `embed/rest-ask-wired`)

**Review tier: single, FULL, letter M** (EMBED orchestrator, 2026-12-22, before any draw): the ask can only add refusals, so a mistake costs a valid body and cannot admit a bad one; the reading it calls had two reviews.

`part_distance::ask` asks each pair's rests after its parts and before
the wholeness ask, which is asked only of a face with neither.
- An edge its heads hold whole refuses as a `Sliver` naming it
  (`StrangerPart::WholeEdge`).
- A rest read in the band refuses naming the rest, unless a head stopped
  short: at a point still within the band, read from above. Then it
  refuses as a budget naming the edge and how far the head reached
  (`CellBudget::HeadCuts`, `HeadFloor`).
- `part_distance::RestAsk::at` decides the stand-down from the scalar
  (`ScalarLanes::ROUNDED`), in one place: `Interval`, and `Sym` and a dual
  over it. A point body at `Interval` stands down with the families,
  since no width tells them apart but by a length chosen for it.
- The census exception of `[topology.tiers]` (an edge with no rest that
  the census reads lying in the face) is not built here: the question is
  handed no records. A crossing the walk proves still outranks the ask.

## Where it stands (2026-12-23, `ea09d8b2a5`, PR 10220)

**The review found more lost than this section says.** On that head small
turned parts refused (a 10 mm countersunk disc in 6 of 8 poses), a wedge with
an apple's sheet panicked, and part-way revolves of a lemon or an ogive
refused until PR 10102. All of those are mended; "After the review" below has
what is known now, and the figures of this section are the old head's. As
first wired (2026-12-22) 63 slow `sweep::all` rows
held a rest that did not clear, 25 more met the cap, and the tour's first 48
bodies took 986 s against 32 s. The readings under the ask are mended since:
the head on any carrier (PRs 9856, 9999), the placement at the trim's error
on a moved body, the feet read as they run, and no ask after a held refusal
(PR 9978).

- **The shape it refuses**: an edge whose farthest point stands between 1
  and 1.1 bands off the other face is all head. The L and the thin slab's
  slant pairs, both embedded on main:
  `an-edge-lying-along-a-face-it-meets-refuses-though-the-census-reads-it-in-the-face`
  (P2).
- **The tour**, 84 bodies, release, on and off side by side with nothing
  else running: 297.2 s with the ask, 230.6 s without, 1.29 times; heads
  6.0 s, rests 64.9 s. 80 of the 84 hold both ways and the other four are
  refused or cross both ways.
- **A typical body pays more than that ratio says.** The teapot's vessel and
  the two springs are 200.6 of the 230.6 s. The other 81 take 80.7 s against
  30.0 s, 2.69 times. On a tree that also held the lanes' heads of the time
  (PRs 10102, 10105, 10176 and 10124: `embed/rest-ask-scratch` at
  `8456a444b4`) the same 81 took 66.1 s against 38.3 s, 1.73 times. It lands
  after those four, and the tour is taken again on what lands.
- **What the dearest rests are on this head** (seconds, all rests of the
  tour): a circle edge beside a spline face 15.7, a line beside a spline
  11.6, a spline edge beside a plane 11.1, a line beside a sphere 7.3, an
  ellipse beside a cylinder 6.7, a spline edge beside a spline 6.5. Single
  rests over a second: the teapot's vessel 6.5 s (it stalls at the band, and
  the body is refused with the ask off too), `lily_leaf_a` 2.7 s, each spring
  1.05 s. All of those are under a second on the tree with the lanes' heads.
- **In sweep**, opt level 1, on and off side by side, both green: the
  needle's fillet 5.6 s against 1.2, the L plate's filleted run 20.3 against
  4.5, the near-right-angle drum pair's union 236 against 25. The drum pair's
  are 32 rests of a spline edge beside a cylinder, 175 s, the dearest 9.4 s;
  on the tree with the lanes' heads 44 s, the dearest 2.4 s. Each is within
  ten bands of the cylinder's face at the end it leaves from and at none of
  32 other places along it, so the cost is all beside that end.
- **Not finished**: `a_wall_against_itself_at_its_collapsed_side::a_loft_turning_past_a_full_turn_crosses_itself`,
  1 s with the ask off and over 15 minutes with it. The time is a station
  placed on the spline face for each cell the region does not decide:
  `a-heads-station-on-a-spline-of-many-cells-meters-every-placement-over-a-share-of-the-chart`.
- **Not run on this head**: `topo`'s slow set and `tests/all`, the sweep
  rows other than the pinned ones, `editor-core`'s and `pncad`'s rows.

## After the review (2026-12-24)

- **Small turned parts**: a cell was cut across the wider of its chart's
  spans, an angle against a length. There is one cut now, across the side
  longer in space
  (`a-part-readings-cells-are-halved-on-the-longer-parameter-radians-against-metres`).
- **The apple's sheet**: a foot past a spindle's apex was taken on the circle's
  other arc, a point of the other sheet. It is held to the apex.
- **A refusal says which part it names**: `StrangerPart::Rest` is an edge's
  rest, apart from an edge that does not meet what the two share.
- **What is refused that main embeds, as far as is known**:
  - an edge whose farthest point stands between 10 and about 10.97 eps, which
    is all head
    (`an-edge-lying-along-a-face-it-meets-refuses-though-the-census-reads-it-in-the-face`);
  - a lens prism 0.2 micron thick
    (`a-lens-prism-under-a-micron-thick-refuses-in-some-poses-with-its-rests-asked`);
  - at the least eps, an edge that starts beside a spline face's side and leaves
    it square: its rest stops at the cutter's floor
    (`a-rest-that-starts-beside-a-spline-faces-side-does-not-clear`).
  - an apple's wedge 100 m across, in 2 of 16 poses
    (`an-apple-wedge-a-hundred-metres-across-refuses-at-the-band-with-its-rests-asked`).
- **How widely that was looked for**: about 40 families of ordinary bodies
  (turned parts, fillets, rods, holes, pipes, wedges), 1 mm to 1 m, as built
  and turned, at eps 1e-9, and some of them at 1e-6 and 1e-12, each with the
  ask on and off. None of those that embeds without it was refused with it.
- **Bodies made by a boolean were refused away from the origin**: a donut cut
  by a rod across its tube, a small rod with a hole drilled across it, a rod
  through a cone, a ball on a donut. A run between two section edges read
  nothing
  (`a-run-between-two-section-edges-reads-nothing-off-the-origin-however-far-it-is-cut`,
  PR 10420). With it mended all that were found are embedded: `sweep`'s
  `a_rod_across_the_tubes_faces_are_parted_beside_their_corner` and
  `a_small_cross_drilled_rod_is_embedded_turned`.
- **A head that runs out of cuts in the band** is refused by its budget and
  not as an edge found in the band
  (`an_arc_whose_head_runs_out_of_cuts_in_the_band_refuses_by_the_head`): a half
  circle of radius 0.4 that rises 13 eps over a flat face, at eps 1e-9 or
  finer. No body is known that holds such an edge.
