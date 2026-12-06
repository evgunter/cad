---
id: the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door
kind: issue
title: Foot::on_carrier, the point-in-solid rays and the Boolean's pair walk each try readings in turn outside the reader door, so their routes are on a leaf's record
status: parked
opened: 2026-12-05
priority: P1
cost: M
blocked_on: [an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log]
---


Decided on PR 7700 (Ev, 2026-12-05; `docs/ERROR-DESIGN.md` E6): a
reader that tries sufficient readings in turn owns its attempts,
records its answer once, and hands its caller nothing but that
answer; one door in `geom_core::k_stats` is where code may catch an
undecided reading and try another. The door and the side reader's
move through it are
`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`.
This row is the readers of the same kind that the designers named and
that unit leaves outside the door:

- `Foot::on_carrier`: a gap's escalation is left on the node where the
  clearance read after it answers the question.
- The point-in-solid rays (`solid_contain`), beside the side reader's.
- The Boolean's pair walk: pairs it examined and found apart are
  logged, so a box scalar's extra pruning candidates lengthen the
  record with no decision turned.

For each: what the question is, what the reader hands back (all of it
recorded, nothing else escaping), and a row that drives a document
over a box where the attempts differ from the witness's and the leaf
certifies. The census of catches outside the door stays at zero with
these inside it. A reader whose "answer" is more than a sign (a set
of pairs, a foot) records the whole of what it returns: that is the
condition E6's text is sound on.

One of the gates of `a-parted-leaf-panics-once-its-known-causes-are-closed`.
(BOXFINISH orchestrator)

## Measured (M20-pruning, 2026-12-05): the pair walk's route differs between `f64` members too, and there is a fourth reader

The probe lane, on `boxfinish/probe-switch-off` (test
`boxfinish_m19_probe::m20_pruning`), with the side reader's casts
already off the record (the "answer only" prototype) and the form
reading off; 64-leaf budget. Measured unless marked.

**The document** (through the public doors): the tilted cut (a unit
block less a slid prism over (−1, lift), (2, 0.9), (2, 3), (−1, 3)),
then a second subtract of a pocket, x in [0.4, 0.6], from below up to
a roof at y = `roof`. The slanted face's box reaches down to the roof
for `lift` below a threshold (−0.15 for roof 0.2, 0 for roof 0.3) and
not above it; the two faces are clear of each other by 0.13
throughout. Seven poses: 69 decided leaves part from the witness with
no decision turned; the control pose, whose box reaches no threshold,
certifies whole (60 leaves).

**What parts:**
- `plane_eq_parallel` verdicts present in one record and absent from
  the other at a Boolean node, the records then of different length:
  55 leaves (at the pocket's subtract, shorter by 151 or 209 or longer
  by 151 or 153; at the plain tilted cut's own subtract, shorter by 11
  or longer by 7). Inferred from the shape, not traced to the
  function: a face pair handed to the plane comparisons in one run and
  pruned in the other.
- `point_in_loop_side` where the leaf has `point_in_loop_arm`, the
  leaf longer by 2: 11 leaves. **A reader this row did not name.**
- `bool_point_in_solid_edge` where the leaf has
  `bool_point_in_solid_advance`: 3 leaves (the Boolean's own
  point-in-solid cast, named above).

**Fifty `f64` member rebuilds of each parted leaf, two kinds:**
- No member's record equals the witness's: 62 leaves (every
  `plane_eq_parallel` one). The `f64` members' own records part from
  the witness's, with no decision turned and (inferred: the faces are
  clear by 0.13) the same body. So the pair walk's route is not only a
  box-against-point difference: **which pairs are examined changes
  with the parameter at `f64`**, and the record holds it.
- Every member's record equals the witness's and only the box's
  differs: 7 leaves (6 `point_in_loop`, 1 point-in-solid). The leaf
  examines what no member examines.

**What this row takes from it.** The document is the row's driving
document for the pair walk and the loop reader ("a row that drives a
document over a box where the attempts differ from the witness's and
the leaf certifies"). `point_in_loop`'s arms join the readers above.
Not measured: which function prunes; whether the body is identical
across the first kind's threshold (it is inferred); the same poses on
main without the prototype. (BOXFINISH orchestrator)

## A fifth reader: the pose router's parallel screen (pose-rate, 2026-12-06)

`curve_pair/pose.rs` `route` reads the parallel margin
(`curve_pair_pose_parallel`), then the projections' gap, then the tilt.
It acts only on a Positive parallel reading; every other outcome goes
on to the gap and the tilt. A parallel reading in band therefore leaves
its escalation on the log even where the gap or the tilt then decides
the route. Any continuous margin crosses the band at some angle when the
offset is zero, so no pad removes this. It is a sequence of sufficient
readings tried in turn, which is this row's shape.

It does not go through the door as it stands on `boxfinish/reader-door`
(`k_stats::read_in_turn`):
- The door answers a `Sign`, while the router's answer is a four-way
  route (Parallel, Apart, Crossing, Level, the last two carrying a
  candidate). The door would need an answer that is the route itself,
  recorded whole.
- The tilt has to be an attempt too. Otherwise an unanswered
  parallel-then-gap pair records the question's one escalation at the
  very place the tilt answers.

**Measured** (instrument on `boxfinish/pose-rate`, PR 8458's head with
the division-free margin and a `2e` pad; `--profile ci`; the parallel
escalations at the head, with main's count beside them, and what
decided the route after):

| suite | head (main) | decided later: Crossing / Apart / Level | route refused anyway |
|---|---|---|---|
| `geom-brep` | 717 (725) | 526 / 15 / 13 | 163 |
| `topo` | 207 (338) | 93 / 36 / 2 | 76 |
| `editor-core` | 20 (640) | 0 | 20 (the two `asm_r2b_assembly` in-band rows, by design) |

- Angles: mostly about 0° (near-parallel pairs whose offset is in band;
  665 of `geom-brep`'s come from `curve_face::window_fuzz`).
- Also 26°, 10°, 13°, 17°, 6°, 9° and 3° in `topo`, inside the head's
  in-band zone (`rise` between `1/2K` and `½`).
- Also 20 at about 90° in `topo`: near-square pairs a metre or more
  apart, which the head newly leaves in band and the gap then reads
  Apart (PR 8458's body).
- In all, 724 of the 944 were decided by a later read of the same
  router.
