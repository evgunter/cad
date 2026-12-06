---
id: the-departure-is-levered-at-the-reach-alone-where-check-4-folds-the-faces-curvature-arms
kind: issue
title: The embedding question levers how two faces leave their shared edge at the faces' reach alone, where tier 3's wedge check folds their curvature arms in, so it signs as a definite crease an edge check 4 classes smooth
status: closed
opened: 2026-11-22
priority: P1
cost: M
closed: 2026-12-05
---



## Finding

From EMBED's lane `embed/remeter` (2026-11-22), which re-metered the
departure reading under Ev's ruling on PR 7095; rewritten after PR
7329's review, which measured it.

`sign_on` (`crates/topo/src/injective.rs`) decides how a face leaves a
separator as a sine levered at `arm_of`'s arm: the reach of the two
faces from the middle of the edge they share
(`crates/topo/src/wedge_reach.rs`, `reach_over`, the recipe
`edge_wedge_reach` is built by). That is the lever `edge_wedge`
(`crates/topo/src/edge_wedge.rs`) hands tier 3's check 4.

Check 4 does not lever at that reach alone. At each station
`geom_brep::folded_lever_arm` (`crates/geom-brep/src/dihedral.rs`)
takes the least of the reach and the two faces' curvature arms
(`curvature_lever_arm`: a cylinder's or a sphere's radius, a torus's
tube radius, a cone's radial distance at the point).

**So at one point of one edge the two read different classes, not only
different margins.** A cylinder of radius `r = 1e-3` against a plane
through its ruling, the same 1 m reach, ε = 1e-9 (the review's
`probe_check4_and_the_engine_on_one_edge`):

| sine | check 4 (the fold: `sine · r`) | the engine's carrier arm (`sine · reach`) |
|---|---|---|
| 1e-4 | a corner | definite |
| 5e-6 | in band | definite |
| 5e-7 | the smooth class (`Zero`) | definite |

The engine certifies as a definite crease an edge check 4 classes
smooth at that point. No pinch between stations is needed, and no
station gap. "Reach alone" is the permissive side wherever a face's
radius is far below its reach. It passes no wrong body today only
because check 4 gates first.

Pinned as it is:
`injective::margin_reach_rows::the_reach_alone_signs_an_edge_check_4_classes_smooth`.

**The fold is the more faithful tolerance.** A cylinder whose axis is
ε off turns its normal by ε over its radius, not over its length; a
cone whose apex is ε off turns its normal at radial distance ρ by ε/ρ.

**The fold cannot be read over a cell that holds an apex.** Measured
(prototype on `embed/remeter-measure` at `d1ed935d9`, default ε, the
arm folded with each face's curvature arm over the cell's image):
`self_intersection_proves_injectivity::a_revolved_cone_holds` refuses,
3,573 leaves refused, where it holds at the reach alone. A cell holding
the apex has an arm enclosure `[8.8e-17, 0.35]`: the cone's curvature
arm is its radial distance, which is 0 at the apex, so the margin
reaches 0 at every depth. The suite's other 55 holding rows hold under
either arm.

**Tier 3 passes the same edge only because its stations are interior**:
the certification schedule's interior (`geom_brep::interior_stations`)
never samples the apex end of an edge, so its folded arm is positive at
every station.

## What is needed

A design answer, not a fix a lane picks: whether the embedding
question's arm folds the curvature arms in. It goes with the question
of what the embedding question's local reading is at all, given tier 3
has decided the edge's wedge (`docs/DESIGN.md` `[topology.tiers]`: the
question "reads tier 3's facts from its verdict, never re-deciding one
over a cell";
`work/restfront/check-4-reads-an-edges-wedge-at-stations-where-the-embedding-question-reads-the-same-margin-over-the-whole-edge.md`).
- If it folds, every cone that owns its apex refuses unless something
  is conceded within the band of the apex. That is a new ε concession,
  and Ev's to rule.
- If it does not, this row's difference stands: the two readings agree
  on the sine and the lever's source, and differ in class wherever a
  face curves far tighter than it reaches.

Until then the arm is the reach alone, which is the ruling's word
("metered at the reach of the faces it governs").


## What the question levers at now (lane `embed/verdict-read`, 2026-11-23)

The finding's first paragraph is no longer what the code reads. `arm_of`
is gone: the pair's parting is levered at `extent_of`, the lesser of
the two faces' runs from the shared edge's whole line or circle,
measured across it, kept by tier 3 with its verdict
(`work/embed/the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict.md`),
and what is banded is the two faces' sines summed.

What stays of this row: the question still folds no curvature arm in,
by Ev's ruling on PR 7456 (the fold "shrinks to zero toward the apex,
so one number per edge would refuse valid cones"). So beside a face
whose radius is far below its run, a sine is still signed that check 4
classes smooth, wherever the NARROWER face's run clears it:
`margin_reach_rows::the_reach_alone_signs_an_edge_check_4_classes_smooth`
stands as it was. The curling sliver the ruling was weighed on is no
longer signed (its own run is `1e-7`):
`a_curling_sliver_inside_the_band_of_its_plate_refuses`.
- 2026-11-24 — **From lane `embed/verdict-read` (PR 7666): the row `margin_reach_rows::the_reach_alone_signs_an_edge_check_4_classes_smooth` is retired.** It pinned the question signing, at a stated reach, an edge check 4 classes smooth. The question no longer classes an edge or reads the reach: it holds tier 3's class (a `Seam` there, across which the other face's carrier is barred) and each face's run. What pins the production reading is `the_class_decides_which_separators_run` and `the_carrier_arm_is_barred_across_a_seam`.

## Closed (2026-12-05)

Answered by what landed, read on main `d22aa370d0` (code read, not
run).

- **The class half is gone.** Since PR 7666 the question reads an
  edge's class from tier 3's verdict (`Tier3Facts`, kept in
  `validate.rs` from `EdgeClass::of`) and decides none. Where check 4
  reads the edge in band or mixed, tier 3 refuses the body and the
  question, given no facts, refuses typed. Where check 4 classes it a
  seam, the carrier arm is barred and no turn is signed. Where it
  classes it a crease, a turn the question reads that disagrees is
  `TurnContradicted`. So the title's "signs as a definite crease an
  edge check 4 classes smooth" cannot happen; the gate is structural
  and no longer "only because check 4 gates first". The row's pinned
  test was retired on 24 Nov for
  `the_carrier_arm_is_barred_across_a_seam` and
  `the_class_decides_which_separators_run`.
- **The fold question is settled.** Ev's ruling on PR 7456 fixes the
  question's lever as how far the narrower face runs from what the two
  share (`docs/DESIGN.md` `[topology.tiers]`), with no curvature arm;
  `arm_of` is gone and `extent_of` reads tier 3's kept run.
- **What is left is not this row's.** Within a class both hold, check 4
  levers at the lesser of the reach and the curvature arms and the
  question at the narrower face's run, so their margins differ. That is
  RESTFRONT's open rows
  `check-4-reads-an-edges-wedge-at-stations-where-the-embedding-question-reads-the-same-margin-over-the-whole-edge`
  and
  `check-4-levers-a-wedge-at-the-farther-faces-run-so-a-narrow-face-inside-the-band-reads-a-crease`;
  an edge check 4 exempts (beside a spline face) has no class and the
  question still signs it alone, which is
  `check-4-gives-no-arm-verdict-to-a-mixed-or-nurbs-adjacent-edge`.

The Finding above is kept as filed; its first paragraph's `arm_of` and
its "Pinned as it is" line describe the tree of 22 Nov.
