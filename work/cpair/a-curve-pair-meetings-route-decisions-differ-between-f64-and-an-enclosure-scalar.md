---
id: a-curve-pair-meetings-route-decisions-differ-between-f64-and-an-enclosure-scalar
kind: issue
title: "A curve-pair meeting's route decisions differ between f64 and an enclosure scalar, so a logged caller of meet can part the two lanes' vectors"
status: closed
opened: 2026-12-08
closed: 2026-12-29
priority: P2
cost: M
---

Filed by `heldrecords/census-log` (2026-12-08).

## What

`geom_brep::curve_pair::meet` logs the decisions of the route it
takes to a meeting, and that route is the scalar's. A closed-form
arm's pose polishes its roots and asks which piece a root is held on
(`pose::Polish::closest` → `Side::held`, `curve_pair_pose_held_one_piece`),
and a walk asks where a step ends and in what order its spans run
(`walk.rs`, `curve_pair_walk_held_end`, `curve_pair_walk_span_order`;
`span.rs`, `curve_pair_span_held_end`). At `Interval` the polish and
the steps land elsewhere than at `f64`, so the two lanes ask other
questions about one meeting.

Measured with the census run at every finish (the gate flip's variant
(ii), `heldrecords/census-log-base-flip-d`), on `cut_cylinder`'s `f64`
extrude leaf against its `Interval` replay: `curve_pair_pose_held_one_piece`
24 against 0, `curve_pair_span_held_end` 72 against 40,
`curve_pair_walk_held_end` 72 against 64, `curve_pair_walk_span_order`
46 against 16, every other predicate equal. The backtrace runs
`topo::census::curved::interior_meeting` → `curve_pair::meet` →
`closed` → `pose::closed` → `Polish::closest` → `Side::held`.

The census now reads its meetings off the log (ledger row F54,
`topo/src/census/curved.rs` `meet_unlogged`), whose argument is the
census's own: what it decides of a meeting reaches the node as the
finish's findings. That argument does not carry to a caller whose
meeting steers what is built.

## Owed

Whether any other logged caller of `meet` parts the two lanes' vectors
on this route, and if so whether the route's decisions belong on the
log at all. The production callers outside the census (2026-12-08):
`topo` `boolean/reduce.rs` (two sites), `boolean/slit.rs`,
`ring_path.rs` and `splitting/section_loops.rs`; `sweep`
`loft/stacking.rs`; `geom-brep` `curve_face.rs` (its edge members);
and
`step-import` `knot_split.rs` and `normalize/singularity.rs`. The
census's own sites go through `topo/src/census/curved.rs`
`meet_unlogged`, whose escalations stay on the log (F54). Not
measured: every logged `meet` caller over the corpus, `f64` against
`Interval`, with the vectors compared per predicate. The parked
`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`
is the same class from the build-record side.

## 2026-12-08 — the escalation side (PR 8751's delta review)

- **`Ok` ⇒ superseded is a blanket rule at the census.** `topo`'s
  `meet_unlogged` drops a meeting's escalations wherever `meet` returns
  `Ok` (`k_stats::unlogged_but_escalations`, F54), on the reading that
  every meeting an `Ok` reports is decided. That is measured for two
  predicates only (`curve_carrier_piece_clear_by`,
  `curve_pair_walk_held_end`); `k_stats::splice_superseded`'s doc puts
  the argument per site, and no row pins it across `meet`. A future
  curve-pair site that defaults on an escalation and still returns `Ok`
  would have it dropped silently at the census. What curve-pair owes
  is the contract: an `Ok` rests on no escalation it raised.
- **On main, `meet` splices live escalations on a clear.**
  `geom-brep/src/curve_pair/span.rs` `Span::clear_by` splices its piece
  walk's whole record (`k_stats::splice`) where the ball clears, the
  walk's in-band escalations among them, and supersedes it only where
  it does not. A clear is a decided answer, so every logged caller of
  `meet` outside the census hands the subdivision driver escalations it
  cannot act on: refining the box does not change an answer that
  already decided.

## 2026-12-23 — two Unions part on this route

Measured on main `070c2daef1` over the corpus, each document evaluated at
`f64` and at plain `Interval` with no box, each node's record compared per
predicate: the Boolean's own `meet` parts the lanes at the `Union` of two
documents, the caller outside the census this row asks about.

| document | `f64` against `Interval` |
|---|---|
| `revolves_on_one_axis` | `curve_pair_pose_held_one_piece` 12:0, `curve_pair_walk_held_end` 42:30, `curve_pair_walk_span_order` 24:12, no other predicate |
| `axis_projection` | the same three, 30:0, 177:144 and 83:53, and `bool_pair_gap` 326:485, which is the first to differ and has its own row (`work/boxes/the-narrow-phases-axis-key-drops-duplicate-normals-by-exact-bracket-so-the-lanes-read-different-axis-sets.md`) |

The first difference in `revolves_on_one_axis` is `walk::held`'s
`curve_pair_walk_held_end`, Zero at `f64`. At `Interval` the comparison
does not decide, so `Side::held` answers "not held" and asks no further
question. At `Sym<Interval>` on a zero-width box, where a drive's leaves
are read, the same document records alike
(`the_lanes_record_alike_at_the_nominal_interval::revolves_on_one_axis`).

## 2026-12-27: counted over boxes, against members (PR 11867)

A line that ends on an ellipse, or beside it, one quantity boxed, read by `meet` over the box and at members
(`curve_pair/walk/member_rows.rs`, the third row's draw). Of the boxes that answer with no escalation left, each
member answers as the box does there, and some members leave other verdicts:

| tree | boxes closed | a member's verdicts differ | a member leaves an escalation beside its answer |
|---|---|---|---|
| main, `aaf184d809f` | 1,255 | 182 | 65 |
| PR 11867 | 1,130 | 127 | 27 |

The review of that PR counted 20 to 34 of about 220 in its own runs. On main 35 of the 1,255 also hold a member
that refuses, which that PR cures. So its row claims the answers alone (`Tally::answers_alike`), and can claim the
record once this is settled. Which readings differ was not traced.

## Closed (2026-12-29)

- **The route is off the log for every caller**: `meet` records its answer and
  none of its readings (`curve_pair::said`), so no caller's vector holds a
  decision of the route.
- **"An `Ok` rests on no escalation it raised" is not so, and is not the
  contract**: some answers rest on one, and `meet` leaves every one of them on
  the log beside the answer. topo's door, which drops them, is
  `work/attempts/topos-door-to-a-meeting-drops-an-escalation-that-the-answer-rests-on.md`.
- **An escalation left beside a clear** (`Span::clear_by`) stands still. It
  costs a split and no answer, and is held by
  `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`.
