---
id: a-crossings-record-turns-on-how-far-its-edge-runs
kind: issue
title: What a crossing near the trim leaves on the record turns on how far its edge runs past it, so a leaf escalates or parts under a right answer
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the review of PR 10148 (2026-12-23), and measured again in its fix
pass. No side is wrong in any of it.

`Stored::part_about` (`crates/geom-brep/src/curve_face/store.rs`) chooses how
much of an edge is read about a crossing. It asks points that halve from the
edge's end toward the crossing, so where the part ends turns on where the edge
ends, which has nothing to do with the crossing. Two readings on the log feel
the part's length:

- `curve_pair_pose_parallel` (`curve_pair/pose.rs`, `route`): its margin holds
  half the overlap of the part with a trim edge.
- `bool_touch_edge_clear` (`topo` `boolean/face_reading.rs`, `boundary_near`):
  a longer part asks it of a member that a shorter one prunes.

## The poses

A line leaves the floor `y = 0` of a brick through the origin, at a sine `s`
to it, and the trim edge stands where the line is `h` zero bands off the
floor. The line runs `r` metres each way.

- **Undecided under an answer.** `s` 1e-3, `h` 15.68: at `r` 0.3 the
  crossing reads `In` with one question undecided, and at 0.37, 0.5 and 0.71
  with none. It is so at `f64` too, so the witness's own record carries it.
- **Parted, with nothing undecided.** `s` 0.6 with 5 % on the line's sine,
  `h` 34.40, `r` 0.71: the box asks one `bool_touch_edge_clear` that the
  point does not.

Over 768 such lines (`s` from 0.95 to 1e-3, `h` from 11 to 35, four `r`), 668
answer. At `f64`, 199 of those answer over an undecided question, and the
record turns on `r` in 88 of 167 pairs of `s` and `h`. At 5 % on the sine 2
part with nothing undecided, and at 20 % 14 do. The review's own 1,080 poses
gave 47 and 3. Main before PR 10148 left an escalation on 1,023 of those.

That a leaf then escalates or refuses as `Parted` is read off the driver's
rule.

**A document that escalates** (PR 9980's fix pass, 2026-12-24): the tilted
cut with a pocket, driven with the read door shut
(`crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip.rs`).
Over the leaf `[-0.1875, -0.18125]` of the lift, the pocket's subtract left
nothing undecided at `46999ec169`, before PR 9799, and on main `01079f8540`
it leaves five questions: `bool_touch_edge_clear` twice,
`curve_pair_pose_parallel`, `curve_pair_pose_gap` and `curve_pair_span_on`.
Its parents are split where they parted, the 64 leaves are spent
elsewhere, and the drive reads 18 certified, 31 parted and 15 for the budget
where it read 18, 33 and 13. The certified leaves are the same count. That
the part's length is the cause is read off the names of the questions and
the two commits, and was not isolated between them.

## What was tried

Stepping from the band and doubling, as `curve_face/stretch.rs`'s
`reach_toward` does, takes the edge's far end out of it: the record turns on
`r` in none of the 167. It was measured in two forms and not kept.

| | halving, today | stepped, closed to a step | stepped, no closing |
|---|---|---|---|
| answers over an undecided question, `f64` | 199 | 100 | 168 |
| parted at 5 % / at 20 % | 2 / 14 | 20 / 28 | 0 / 20 |
| questions undecided at 5 % | 12,376 | 6,976 | 16,716 |
| two-crossing poses that answer today and refuse | | 36 | 36 |

The 36 are a straight-sided cubic whose two crossings stand 0.6 mm apart, over
boxes of 1e-5 and 1e-4 on its place, and 2 mm apart over 1e-4. Why they refuse
is not traced. One guess: the stepped point is written `from + (to - from)*f`,
which widens over a box as `f` grows, where a midpoint does not.

**A form that was not run.** `reach / run` is a `T`, so over a box the
fraction itself is wide. Hold the step as an `f64` instead: the largest power
of two in the parameter that is within the band over the span's greatest
speed, doubled as an `f64`. The points `from ± 2^k·step` are then as wide as
`from` and no wider, the edge's far end does not enter, and the witness and
the box take the same steps unless their speeds stand on two sides of a power
of two. The 36 poses and the parted counts above are its test.
