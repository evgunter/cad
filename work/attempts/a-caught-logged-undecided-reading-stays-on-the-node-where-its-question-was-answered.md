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
- 2026-12-25 — **Two readers of a pair of straight spans.** `profile`'s
  `seg::gaps_apart` left this list: its pair is one question
  (`Gate::SegmentsMeet`) and its screens are one-sided. `topo::validate`'s
  `gaps_apart` (check 9, `AtRestRead::RingMeetGap`, read by `lines_meet`)
  has the shape still: a gap not shown leaves its escalation, the four
  sides answer, and the gap's sign turns as two walls draw level. 32
  extruded sketches driven over ±1e-3, holes level with a wall among them,
  did not stop there, so what reaches it is not known. In `profile`, the
  arc arms still leave a reading beside an answer in `candidates` (settled
  by `end_in_stretch`), the chord read both ways, and `touches_from`.
  Dropping all of them is wrong: a box then answers a pair as a crossing
  that a member reads as a touch (the mutant is in the PR of
  `an-l-whose-inner-wall-moves-leaves-two-segments-gap-open`). (BOXFINISH)
