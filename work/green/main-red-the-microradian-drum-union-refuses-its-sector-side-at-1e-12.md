---
id: main-red-the-microradian-drum-union-refuses-its-sector-side-at-1e-12
kind: issue
title: main red: the microradian drum union refuses CurvedSectorSideUnsupported at ε 1e-12 (its charge 1.05e-13 is Zero in the 1e-12 band), so both of a_near_right_angle_drum_pair's microradian rows are red there
status: open
opened: 2026-12-07
priority: P1
---


## Finding

At ε 1e-12, `topo::union` of `crates/sweep/tests/a_near_right_angle_drum_pair.rs`'s
drums at the turn `π/2 − 1e-6` refuses
`CurvedSectorSideUnsupported { verdict: Zero(Classified { margin: 1.05e-13, band: { zero: 1e-12, escalate: 1e-11 } }) }`.
The charge `s²·R/4` that the file's header says the jet decides lands
in the zero band at that ε. The default ε and 1e-6 build.

- `a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume`
  is red there on main: nightly run 47756289266, the 1e-12 shard 1 of 5
  (job 146462502688): "turn 1.5707953267948966, A ∪ B: ERR
  CurvedSectorSideUnsupported … 1.0499999997761203e-13".
- `the_unions_ask_refuses_where_the_stuck_wall_meets_the_row` (PR 8703)
  builds the same union, and the same refusal reaches it at 1e-12
  (probe 47826764446). That PR pins it red at 1e-12 on this row.

When it went red is not bisected. The file's header records a 1e-12
SOUND build of this turn. Met by EMBEDWALK on PR 8703's review.

## What is needed

Read the charge at 1e-12 as the default band reads it (tied and decided
by its jet), or re-pin the rows with the cause, if the refusal is the
right answer at that band.
