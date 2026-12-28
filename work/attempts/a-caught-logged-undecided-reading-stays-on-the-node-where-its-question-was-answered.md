---
id: a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered
kind: issue
title: A logged door's undecided outcome caught and carried on stays on the node's log where its question was answered, so the leaf bisects where it could certify
status: open
opened: 2026-12-05
priority: P2
cost: M
---



Found by the reader door's unit
(`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`,
2026-12-05), from its census of catches of an undecided outcome
(`scripts/gates/reader-door-catches.sh`, shape `logged`; counted per
file on the merge base's tree and the change's, red where a file's
count rises).

## What such a catch costs

A logged door (`decide` and its family, the gate doors, the crate
wrappers of them) records its escalation on the open frame where it is
minted, before its caller sees the `Err`. A caller that catches it and
carries on (a non-propagating `Err` arm, `matches!(…, Ok(…))`,
`if let Ok`, `== Ok(…)`, `.ok()`, `.is_ok()`, `.unwrap_or(…)`) leaves that
escalation on the node though the question may then be answered by
another reading. The driver reads the node's first escalation as the
leaf's reason (ERROR-DESIGN E6), so the leaf bisects where it could
certify: never a false certificate, never a parting, but mass spent.
`Foot::on_carrier`'s gap is this shape
(`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`).
Pinned by the reader door's row
`a_caught_logged_undecided_reading_stays_on_the_frame` (geom-core,
`the_reader_door.rs`).

Not every such catch is a reader that answers by another reading: a
catch whose `Err` arm refuses in another type, or reads the outcome as
"not definitely so" for a check, ends where the question did. Which
is which is read site by site, not here.

## How many (at the reader door's merge base)

349 catches (at the merge with main of 2026-12-12; 332 at that of 2026-12-06): topo 159, geom-brep 148, profile 17, editor-core 8,
step-import 5, geom 5, sweep 4, geom-core 3. Seven sites among them run
inside the side reader's attempts and are pinned by site against
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`
(the register's `nested` lines).

## What a unit owes

Each catch that answers its question by another reading goes through
the door; each that ends in a refusal says so at the site; the
register's per-file counts lower as they go. (BOXFINISH reader-door
lane)

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-23 — one more caller of a counted catch, which the per-file count
  does not show: `topo/src/spline_arc.rs`'s `all_as` is also what
  `SplineArc::short_of_as` reads a net by (PR 9891). An undecided net there
  is halved, or answers "not short" and the paths decide, so its
  escalation stays beside an answer, as `clear`'s and `cross`'s do.

- 2026-12-24 — **A form for one kind of these exists** (`k_stats::one_sided`,
  PR 10499): a one-sided test inside a search, where what follows "not
  shown" holds either way. 313 catches are left on that branch. Read as
  walks of that shape and left alone, since each has its own argument to
  make: `carrier_touch.rs`'s bisection (`CarrierTouchRead::PieceClear`,
  `PieceOffAxis`), `pieced_arc.rs`'s ball cover, `curve_face/composite/walk.rs`'s
  piece reading, and `solid_contain/edge_gap.rs`'s `start`. **Read where "not
  shown" ends**: at five of the sites that PR converted it ended in a refusal
  that claims to have read nothing, and the reading had to be put back there
  (`OneSided::rests`).
- 2026-12-25 — **`profile`'s `seg::gaps_apart` left this list** (PR 11024):
  its pair is one question (`Gate::SegmentsMeet`) and its screens are
  one-sided. Its sibling in `topo`, check 9's, has its own row:
  `work/boxfinish/check-9-leaves-its-gap-on-the-record-where-the-sides-answer.md`.
  In `profile`, the arc arms still leave a reading beside an answer in
  `candidates` (settled by `end_in_stretch`), the chord read both ways, and
  `touches_from`. Dropping them all is wrong: a box then answers clear where a
  member reads a touch (`pair_question_rows`). (BOXFINISH)

- 2026-12-25 — **Five more places where the escalation stands beside an
  answer**, named by PR 10891's review and its rows
  (`Tally::holds_beside`; `ringed_by`'s and `partner_side`'s rows turn red
  once no member leaves one).
  The plane arm of `solid_contain.rs`'s `face_holds` catches the elevation
  in band and reads the point off the face by its foot (the unit brick,
  `q = (5e-9, 2, 0.5)`); that one the boundary pass drops where every face is
  off the point (ledger row F78). `curve_pair.rs`'s `ringed_by` does for a distance
  read near inside the gap, as well as for an open ring.
  `vtxfac.rs`'s `partner_side` does for a bound read on at its descent
  (`topo::BoundSideRead::ChordSide`). `face_reading.rs`'s `gap_clears` does
  for a boundary member's gap in band, read as not clear. And an edge's image in
  a chart does, under `shell.rs`'s `sides_turn`, for a carrier whose class is
  read past one in band (`geom_brep::ChartClass::RadialMoving`).

**`PieceClear` ends on a margin of ε itself** (PR 10503). A ball as wide as
the block it stands on touches the planes of the block's walls, over the
walls. The walk halves the pieces about such a touch until what each can bulge
is ε, so the last one's margin is −ε and rounding says whether it is in band:
−2.00000000007e-12 at ε 2e-12. At the ten ε tried from 1e-6 to 1.4e-12 it was
in band, and at 1.37e-12 it was not. The pair is clear at each of them. So of
two runs that answer alike, one can hold this escalation and the other not.

- 2026-12-27 — **`off_face`'s walk is settled.** Where a window is shown off the
  face, the walk leaves nothing (`boolean/carrier_touch.rs`): its pieces go into
  clusters, which hold every meeting, and each cluster is decided off the face.
  Dropping the undecided pieces alone is not enough: of 600 drawn boxes, 50 then
  held other verdicts than a member of theirs. Elsewhere `PieceClear`
  stands as above. (BOXFINISH)
