---
id: a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record
kind: issue
title: A line and conic's pose that asks whether the found meetings are all of them leaves the road that answered on the record, so a box that takes another parts
status: closed
opened: 2026-12-24
closed: 2026-12-29
priority: P1
cost: M
branch: attempts/a-meeting-says-its-answer
---

Cut from `the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`
(2026-12-24, pose-router lane), whose section "A way to cure `first_road`"
has BOXFINISH's proposal and three things to check first. Two are read
below, from the code on main with PR 10287 in it. The third needs a
measurement and has none.

## The defect

(`first_road` is `shown_first` now, and `TouchZero`'s undecided reading is no
route: it stays on the record, since a member it shows may answer otherwise.)

`geom-brep` `curve_pair/pose.rs` `first_road` reads a road, splices its
record where it answers and drops it whole where it does not, an undecided
reading included. The roads are `EdgePairPose::FoundOne`, `FoundRun`,
`TouchZero`, `RootSide`, `Bend`, `Turn`, `PastEnd` and `Place::Past`. A
member that a road answers and a box that straddles it leave two records of
one pair, and the leaf is refused as `Parted`, never bisected. Pinned by
`found_meeting_rows::a_box_across_the_crossings_threshold_is_left_open`.
Two roads that both hold part the same way where the run and the box take
different ones.

## The three checks

1. **A road against the pair's own band can be undecided at `f64`: yes,
   two.** `FoundRun` (`Slant::found_run`, `decide`, answers on Zero) and
   `Place::Past` (`Span::place_param`). A reading in the gap at every
   member answers no for both, since each is asked about one edge of the
   band: `Indeterminate::in_band` and `edge_reach` tell it from a straddle.
   `curve_pair::BandEdge` is that reading (PR 10567).
2. **A margin that is zero by structure**: `RootSide` is the one found. Its
   product of sines is zero where a meeting stands exactly at an extreme.
   `owed` asks it last, after the two extremes' `TouchZero`, which such a
   meeting proves unless the slant is past the zero. That exception was not
   built. The other roads' margins compare two different quantities and no
   structure that zeroes one was seen.
3. **What it costs in leaves: not measured.** `PastEnd` is the one to
   watch: a box far wider than the band straddles
   `escalation - |end - foot|` for an end near the other curve, where the
   longer reading may answer today. The census drops `meet`'s verdicts
   where it answers, so its leaves pay nothing;
   `curve_face`'s boundary pass logs them and would.

## A shape that covers more than the proposal

The proposal hands on an undecided road's escalation. It leaves which road
answered on the record, so two roads that both hold still part. Asked as
**one question of the reader door**, whether the found meetings are all of
them, the roads are its readings: yes by any one, no where each is decided
no, and the question's own escalation where some member may stand on each
side, the pair then solved for the rest as today. `pose.rs`'s `put` and
`yes_or_no` have this form. `owed` and `an_end_answers` are where the answer is put together, and
`owed`'s third answer (`Owed::Other`) says which root is offered, so it is a
part of what is recorded.

The `Ring` reading in `reflected` and `Pose`'s `TouchZero` asked by itself
are outside this row.

## Acceptance

- `a_box_across_the_crossings_threshold_is_left_open` holds, its pin
  gone, with the box undecided there or recording what the member does.
- The review's draw of 20,000 boxes (22 parted) reads none parted.
- The leaf counts of a document that logs a line against a conic over a box
  are stated before and after.
  `a_rod_cut_on_a_slant_and_reunited_leaves_nothing_undecided` reaches
  `FoundOne` 24 times at `f64`; its box build did not finish in 15 minutes,
  so a smaller document is wanted.

## Two more readings beside `first_road` (OVOID, PR 10340, 2026-12-24)

The pose of a conic with a line or a conic now reads two things off the
log through one door, `curve_pair/pose.rs` `apart_from_the_log`:

- **Whether the spans are proved apart** (`spans_apart`, through
  `first_road`): several lower bounds on their distance, each decided
  under `EdgePairPose::SpanClear`. The first past the band answers and
  leaves its one record. The others leave nothing, an undecided one
  included, so a box whose member is proved apart and which is not itself
  leaves the longer road's record and parts from its member's.
- **Whether the two are one curve** (`conic_conic`), read before that
  stage, since the stage leaves a pair it decides. Its record goes back
  where the arms in one plane take it as their answer, and is dropped
  where the stage answers or the planes are read apart.

Both are the class of
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`.
A bound short of the band says nothing about the pair, so its escalation is
the "undecided" of the three outcomes there.

**Seen, and not only read** (review of PR 10942, `rv_pairs` on `review/ball-cull`,
2026-12-25): among drawn pairs of conics over a box, `SpanClear` is undecided over boxes
where a member answers `Apart` by it. Their records part with nothing open. The other way round
too (review of PR 10984, `boxes2 1e-9 1 50 ival ell` on `review/arcs-run`): a clean box of
two ellipses' arcs records `SpanClear` where its member reads `OneCurve`.

## Closed (2026-12-29)

**No road is on the record any more, answering or not**: `curve_pair::meet` and
`InOnePlane::meet` record their answer and keep every reading's verdict off the
log (`crates/geom-brep/src/curve_pair.rs`, "What the record holds"). What a
reading leaves undecided stands beside the answer. So the question proposed
above, whether the found meetings are all of them, was not needed.

- The pinned pose's box is left open now, since a member past the threshold takes in
  no place where the box can
  (`found_meeting_rows::a_box_across_the_crossings_threshold_is_left_open`).
- The draw of boxes against their members, before and after, is on the pull
  request.
- What a reader beside `meet` still leaves is
  `two-readers-of-a-pair-still-leave-their-route-on-the-log`.
