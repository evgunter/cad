---
id: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band
kind: issue
title: The rest of an edge that meets what two faces share is asked past where it first leaves the band of the other face (DESIGN [topology.tiers]'s second distance, not built by near-run)
status: dispatched
opened: 2026-12-14
priority: P0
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

Two bodies are neither the head's nor these causes, each its own row:
`an-edge-on-a-revolved-faces-own-axis-stalls-at-the-band-where-its-distance-grows-at-once`
(the cone wedge) and
`a-circle-edge-on-the-lofted-leafs-spline-face-stalls-with-its-low-end-at-zero`
(the tour's `lily_leaf_a`).

**The rows red at `f64` with the ask on and green with it off** (43
`sweep::all` rows, by the refusal each body meets; the measuring build
above, before PR 9856's last pass). A lower bound: a row stops at its
first refusal.
- **A head stopped at the cutter's floor (`HeadFloor`), 20.** Sorted when
  the refusal was still told by a reading from below, which also named by
  it a rest that stalled after a head at its leave: the torus corners and
  bars, the one-face torus cut and the pinned corner's wall are that, and
  now refuse naming the rest. `a_reflex_corner_on_a_cells_side`:
  `the_coaxial_seam_is_embedded_at_f64`, `the_coaxial_seam_off_the_grid…`.
  `a_torus_wall_corner_against_its_cutting_plane`: the narrow notch, the
  wide bar, the pierced ring, the tie bar turned.
  `germ_plane_torus_frame::the_tie_bars_every_op…`,
  `germ_plane_torus_spiric::the_fat_torus_less…`,
  `a_split_through_a_wrap_edges_vertex::the_strut_unions…`,
  `a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall…`,
  `pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall…`,
  `split_section_rings::a_seam_corners_section_faces…`,
  `wedge_end_doors::a_box_over_the_cusp_line…`.
  `self_intersection_proves_injectivity`: the cone cut a thousandth past a
  graze, through its apex, and out through its base (two rows), the cone
  top against a box edge, the split cone, the one-face torus cut.
- **A rest that spends its cuts (`RunCuts`), 12.** The lens cell wide past
  its ball, the vertex on the box face, the bore rim's cap and wall, the
  cone below a steep cut, the lens cell whose plane side is undecided, a
  sphere face's poses, and the two-arc lunes' hollow (five rows); and
  `the_walk_cuts_where_its_cells_read::a_bore_just_over_a_band_wide_refuses_on_pairs`,
  a refusal that changed its cause and not a body lost.
- **A rest at the cutter's floor (`RunFloor`), 8.** The fat one-face ring's
  corner bars, the needle's fillet, the band across a rod's seam, the cut
  rod and its stub, the node's lens, the pencil's cut, the wall and cap
  sharing two arcs of one ellipse, and
  `sheets_part_on_slanted_rims::no_body_at_the_crossing_rims…`.
- **At the band (`BandGap`), 1.** The cone wedge past a half turn.
- **A budget, against `Interval`'s `Holds`, 2.** The ball clear of the
  lune's cavity, and the torus cut off its axis: the two scalars are held
  to one verdict class, and the rests stand down at `Interval`.

Not finished under a cap of 400 to 600 s with the ask on: the curved pair
beside a shared arc and the crossing rods' booleans (both green with it
off, and both hold rests that refuse), the notched rod (green with it
off), and three that did not finish with it off either.

**The cost.** The rests that clear are most of it, on curved faces read by
their cells.
- The tour (`embed_walk`, release): over the first 48 of its 84 bodies the
  question takes 32 s without the ask and 986 s with it, 837 s in 4018
  rests and 103 s in their heads; the slowest rest is 11.9 s. The rocker
  goes from 0.6 s to 156 s. Two of the 48 lose their verdict:
  `lily_leaf_a` (`BandGap`) and `twisted_loft` (`HeadFloor`). The run was
  killed for memory at the 49th, beside a build.
- The 50 slow sweep rows that stay green (598 questions, opt level 1): 547 s
  without, 1319 s with, 684 s in rests and 165 s in heads.
- Circle and line edges against cylinder faces are nearly all of the
  tour's; circle edges against cylinders and tori, of sweep's.
