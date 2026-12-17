---
id: the-at-rest-tangent-table-levers-at-the-overlap-alone
kind: issue
title: The at-rest tangent table levers its arms at the overlap alone, below the meet a record's touch is consumed over
status: closed
closed: 2026-12-15
opened: 2026-12-14
priority: P1
---


Found by the delta review of PR 8724 (`heldrecords/glued-meet`, MINOR-B,
2026-12-14).

## What

`boolean/mod.rs` `tangent_table_at_rest` → `contact_verify::tangent_locus_relation`
passes no reach, so the C4 table caps its lever arms at the overlap's own
extent (`contact_verify::table_extent`). The glue door, since PR 8724,
caps them at the larger of that extent and the two faces' meet's
diameter (`common_reach`, `ExtentBall::diameter`): the extent the touch
is used over (`crates/topo/README.md`, tier 3′). A record that reaches
rest by a route other than the door that decided it (a fold step's
given verdict, a merge, an import) is therefore certified below its
consumed extent. The review's mutant M3, the overlap's extent alone at
the door, under-reads `sweep review_4831_probes::p10_the_sliver_family`
at h = 3e-5. Door-glued pairs still confirm at rest, because the door
levers at least as far as the census.

## What was tried (PR 8724, not landed)

- The fix is small: a crate-internal `tangent_locus_relation_within`
  taking the reach, and `tangent_table_at_rest` passing `common_reach`
  for a line locus (not a circle, which the door levers at the circle's
  own extent). It builds.
- No pin was found cheaply. Two internally tangent walls sharing a
  3e-5 strip (`p10`'s geometry) leave no face–face record in an n-ary
  union. Two rods touching externally along a ruling, one 3e-5 tall,
  refuse in every member order (`a,b`, `a,c,b`, `b,c,a`) with
  `Escalated(Coincidence(Contact))`, `contact_tangent_second_order`
  1.8e-9 = κ_rel·h²/2 at κ_rel = 4: levered at the strip, not the meet.
  Two faces that only touch share a degenerate meet box, so
  `of_cover_boxed` may not widen the lever there. Which reading refuses
  (the door's table or the gate at rest) was not traced.
- Not measured.

## Owed

Give the at-rest reading the door's reach where the meet is derivable,
with a record that reaches rest by a non-door route as its pin; trace
the two-rod strip's refusal first; then measure over topo, sweep and
editor-core.

## 2026-12-15 — built (PR 9314, `heldrecords/at-rest-table-reach`)

The census reads a face pair's tangency at rest with its lever arms over
the two faces' meet, as the glue door does. The C4 table's orientation
and first-order arms keep the meet's diameter. Its second order is
levered at the faces' **shared run** off the locus, at the door and at
rest alike (`geom_brep::shared_run`; tier 3′ as `[ev]` PR 9384 states it,
three-arm). On each side of the locus, the run is the lesser of the two
faces' runs across it in their common tangent plane, and the arm is the
greater side:

- along a line, each face cover's support along ±(dir × n);
- round a coaxial circle, each torus or sphere face's meridian window,
  else its cover's axial or radial row.

The run is decided as a margin, Zero about the covers' stated allowance.
A Zero run means the faces meet only on the locus, and no second order
is read. A run in the sliver band refuses. A definite run levers the
sagitta. A run that cannot be read refuses `RunUnread`.

How this came to be:

- The first pass levered at the meet's range from the locus. The delta
  review (MAJOR-1) found that loose for offset windows.
- The second pass capped it by the meet's box. That refused every kissing
  pair whose seams lie on the ruling at margin 0 (sweep `a_*` 17 → 33
  red), and on curved sheets the box held the narrower sheet's whole
  depth.
- Two designers weighed the fork. The shared run is what both agreed;
  the sliver arm is the one point Ev decides.

Pins:

- the door's bore at δ = 1e4 bands sharing ±1e-3 escalates, the offset
  windows escalate, and the nested bore glues;
- the same bore turned 45° reads the same arm;
- the sliver pose Ev's answer decides refuses in band;
- an exact torus kiss reads Zero about its windows' allowance;
- kissing rods build at seam phases (0, 0), (0, π/2) and (π/2, π/2) at
  h = 1;
- the census bore row, the disc on the plate confirmed at rest, and the
  fold-step route are kept.

At h = 3e-5 the rods' (0, 0) and (0, π/2) still refuse at the sector side
reading, on the P1 row
`two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase`,
whose fix is
`the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`.

Measured with hosted probes, slow set, at the default ε and 1e-12: head
`5598389db7` against its merge base `609bb72ba9`, topo + editor-core and
sweep in three slices. No verdict moved, and nothing went from built to
refused; the box cap's reds are gone. The only difference is a base-only
1e-12 red from the cone-search fuzzer, a random seed.

One refusal moved, refused → refused: the r2 4781 row at 1e-12 (slow, so
measured locally) now stops at the pierce on the same edge. Its pin and
SHELL's row say so.

After the measurement, main was merged, and the meridian window reads the
circle's chart point through `geom::Azimuth::near`, as the atan2-sites
gate requires. The PR's pins, the coaxial kisses and
`torus_touch_off_faces` pass on the final head, as do
`scripts/run-gates.sh` and `scripts/doc-gate.sh --workspace-pass`.

## 2026-12-16: the delta review's fix pass

The delta review of the shared run (NOT MERGEABLE at `f8d70f1a41`) found
that a face's run was read as its cover's support across the locus. A
wall wrapping past half a turn reads its far side there.

A face's run is now its own sheet's (`boolean::face_run`,
`geom_brep::FaceRun`):
- a plane's support or radial row;
- a cylinder's chart window across its ruling, or its axial support round
  a coaxial circle;
- a torus's or sphere's chart window along its meridian, where its axis
  is the circle's;
- anything else is `RunUnread`.

Each window is the face's own boundary hull (`cover::chart_hull`):
- unwrapped across the seam;
- carried to a pole a sphere face holds;
- padded by its own chord slack, the one source being
  `geom_brep::chord_slack()`.

So cut pieces, elliptical rims and sense-less sheets read.

A contact whose faces meet only on the locus holds on the first order.
The review's probes are pins, and so are the whole-turn and pad
mutations.

Measured (probe, slow set, default ε and 1e-12, head `52b13b36cb` against
`7f2e65dce2`): no verdict moved. One refusal changed, refused → refused:
the ball with its poles on the circle now stops at `TangencyUnsupported`.

Filed `the-glue-doors-table-levers-a-line-touch-with-no-length-of-overlap-at-the-span`,
and added a dated note on `honeone/contact-verify-levers-a-tangency-at-the-locus-not-the-faces`.

The PR's pins pass at the default ε, 1e-6 and 1e-12 on the final head.
The h = 3e-5 rods are read at the default ε, where they refuse at the
lump, and at 1e-12, where they build. At 1e-6 the strip is about 30ε long,
a pose of its own, and is not read.

A window's run on each side is its arc up to the quarter turn, and a
whole-turn hull runs a quarter turn either way. That is one rule for every
windowed face. Off the locus the tangent-plane distance, `r·sin Δ`, peaks
at the quarter turn, where the sheet turns back.

No pose's verdict differs between the quarter and the half. Two near-equal
sheets read a tangent locus only where their offset δ is definite, and
their sagitta at the quarter turn, about 1.23δ, is then definite too. At δ
half a band, the tangent-locus reading refuses first (`tangent_locus_side`).


## 2026-12-16: the second delta review's fix pass

The second delta review (NOT MERGEABLE at `e7aba47244`) found that the
unguarded chart hull over-reads. A sphere zone read to both poles, a
wrap-back wall read beside the bore, and a complement read the patch's
hull. Fix pass 2 (`briefs/at-rest-shared-run-fix2.md`, with the rulings on
round 10 appended) reads each face's run as an enclosure `[lo, hi]` of its
first exit (`geom_brep::FaceRun::of_chart`, off `cover::chart_boundary`):
- capped at the quarter turn;
- the side a face holds read off its step on the locus;
- a seam's two sides read as one place of the turn;
- a face off the locus running nowhere;
- the locus's ends read off each face's own crossings of the line
  (`boolean::line_runs_through_both_faces`, the one core behind the door's
  gate).

The run is decided at both ends of the enclosure, and the table answers
only where they agree (`Uncertified::RunStraddles` otherwise). The earlier
paragraph on the 1.23δ sagitta no longer stands as a claim of the code:
where the drift keeps the sagitta in band at the cap, the table refuses in
band.

Round 10's measurement found built→refused twice, and the orchestrator
ruled each time:
- a face off the locus refused; it now runs nowhere;
- the slanted and elliptical rims straddled at the box overlap's ends;
  the ends are now the faces' own crossings.

Measured with hosted probes, slow set, at the default ε and 1e-12: head
`ca0c78464b` against its merge base `fa80041d69` (`arr-r11-measure-*`
against `arr-r10-base-*`). Sweep `[b-g]` and `[r-z]` at 1e-12 ran past the
job's three hours and were read on the fast set instead (`arr-r11f-*`).
- No test went built → refused or refused → built.
- Head's one new red was a new pin at 1e-12, its expectation fixed after
  (`90c93e3db4`).
- One fuzz seed red at head only, `link::cone_fuzz` at
  `0xbabd2f0ed9117af1`, fails alike at the base locally. It is noted on
  `splitdoor/the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed`.

Filed `a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6`
(P2) and `the-tangent-table-is-read-over-the-box-overlap-where-the-faces-share-no-run-of-the-line`
(P3). Noted the Q5 end-to-end reading on
`reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results`.

## 2026-12-17: the third delta review's fix pass

Delta review 3 (NOT MERGEABLE at `2855f1ca21`) found two ways the
enclosure failed to bound the true run. Fix pass 3
(`briefs/at-rest-shared-run-fix3.md`) addresses both:
- A side a face leaves at the locus reads Zero at both ends only where its
  steps on the locus cover the locus's runs. Over part, it reads from Zero
  to its far reach, and the two-ended decide refuses (MAJOR-A).
- Each step is read at its own copy of the turn nearest the locus, one
  lift for every reading (MAJOR-B).
- `hi` is the greatest over the locus of the nearest far reach at each
  point, so a step behind a nearer one no longer stretches it.

End to end, the rod notched along part of the ruling against a half rod now
refuses every op `TangencyUnsupported` where the previous head built it.
Round 12 (`e3b0adcac7` against `8267db46c2`, slow set, default ε and
1e-12) moved no test either way.

## 2026-12-17: the fourth delta review's fix pass

Delta review 4 (NOT MERGEABLE at `bf75719ba9`) found that fix 3's `hi`
under-read: a step reaching the locus capped the far side at Zero, a
silent LocusOnly. Fix pass 4 (`briefs/at-rest-shared-run-fix4.md`) settles
on bounds true by construction, since an enclosure too wide only refuses
and one too narrow glues:
- `hi` is the greatest far reach on the side, capped, and the quarter turn
  where the side's steps leave the locus uncovered.
- Each piece of a step is read at its own copy.
- Every copy of a step within the quarter turn bounds its side, so a step
  reaching round the back of the turn bounds both.

Round 13 (`9403b2bb3f` against `8267db46c2`, slow set, default ε and
1e-12): no built→refused.

## 2026-12-17: the fifth delta review's fix pass

Delta review 5 (NOT MERGEABLE at `930d888762`) found the same root for the
third time: a step not standing wholly on one side was still entered as
standing on both. Fix pass 5 (`briefs/at-rest-shared-run-fix5.md`) fixes it
once, at the root:
- A stretch of the locus is covered on a side only where a box lying
  wholly on that side stands over it. A step reaching the locus, or one on
  it whose travel is undecided, covers neither side; its pieces lying
  wholly on a side cover their own stretches.
- Every box, step or piece alike, is placed through one reader at every
  copy within the quarter turn. `copies_within` derives its turns from
  the box and fails loud past 64.
- `hi.max(lo)` is gone: the quarter turn is the one way an uncovered
  stretch reads.

Round 14 (`280418bf52` against `8267db46c2`, slow set, default ε and
1e-12): no built→refused. The two pass→fail at 1e-12 are seed draws, each
red at the merge base on its seed.

## 2026-12-17: the sixth delta review's fix pass

Delta review 6 (NOT MERGEABLE at `280418bf52`) found the same root on the
other axis: a box's extent along the locus, an outer bound, granted
cover where the curve turns back. Fix pass 6
(`briefs/at-rest-shared-run-fix6.md`) states the rule once: cover is
granted only by inner bounds, and `lo` reads only outer ones.
- A stretch is covered only between a curve's two ends along the locus
  (`ChartStep::ends`, `ChartPiece`), read from the image's end points.
- A pair that may be a seam's sides but is not matched covers nothing.
- A step wholly off the runs along the locus is not read, so a far-off
  helix no longer refuses past `MOST_COPIES`.

Round 15 (`506a37eebc` against `8267db46c2`, slow set, both ε): no
built→refused, and none at shared vertices.

## 2026-12-17: the seventh delta review's fix pass

Delta review 7 (NOT MERGEABLE at `506a37eebc`) found a seam matched on the
boxes' extent along the locus, dropping a real boundary from `lo`. Fix
pass 7 (`briefs/at-rest-shared-run-fix7.md`) closes the class: every test
that grants cover, or skips or removes a boundary, reads the bound that
proves its claim about the curve, the box for "only within" and the ends
for "over". The PR body audits every site.
- A seam is matched whole: by its edge (`ChartStep::edge`, named in
  `cover::chart_boundary`), or by two steps each the whole of the other's
  stretch. A pair sharing part is not matched.
- Ends are assembled by one function, `loop_ends`.
- The one exception is `crossing`'s tip rule, the ratified reading of `lo`
  from above beside a tip.

Delta review 8 found the code mergeable.
