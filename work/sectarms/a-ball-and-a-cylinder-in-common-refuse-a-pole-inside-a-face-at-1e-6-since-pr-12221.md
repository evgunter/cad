---
id: a-ball-and-a-cylinder-in-common-refuse-a-pole-inside-a-face-at-1e-6-since-pr-12221
kind: issue
title: At ε 1e-6, a ball and a cylinder in common refuse their result for a pole inside a ball face, since PR 12221
status: open
opened: 2026-12-31
priority: P2
cost: M
---

Found by the 12-31 nightly at ε 1e-6; bisected by GREEN (lane A, round 20).

## What

Two rows that intersect a ball and a cylinder now build a result that refuses at ε 1e-6
for a ball pole that lies inside a face and is no vertex:

- `crates/mesh/tests/quadric_pair_sections.rs`, `a_loops_edges_read_simple_knots_at_every_scale`,
  at `s = 0.01`: "the lens builds, got `ResultInvalid { NotFinished { ChartSingularityNotAVertex
  { face: 8v5, point: South, lies: Interior } } }`".
- `crates/sweep/tests/a_ringed_wall_divided_by_a_carried_chord.rs`,
  `a_wall_holding_one_balls_ring_is_divided_by_the_others_chord`: `A ∩ B` refuses the same
  way at one face's South pole, and `B ∩ A` at one face's North pole and another's South.

Both pass at the default ε and the least. A refusal is no wrong answer: each row wants
the result built and at rest.

## Since when

**SECTARMS's PR 12221** (`sectarms/a-wall-clipped-or-cut-twice-has-a-volume`, merge
`7d49cc8d338`), which lets a spline edge touch a plane and reads a face past a touch.
Bisected over main's first-parent merges between the 12-30 and 12-31 nightlies, debug
at opt-level 1: both rows pass at SECTARMS's PR 12390 (`ca71d20291f`), the merge before,
and fail at PR 12221's merge, with the same findings as main
`1d75033cb6d`. The finding's name is RESTFRONT's PR 12336, earlier in the same range,
where both rows still passed. Which step of PR 12221 brings the pole into a face was not
traced.

Both are pinned at 1e-6 (`test_utils::pinned_red::row`), citing this row.

## Done when

Both results are taken at rest at 1e-6, or the refusal is shown right with the reason,
and the pins come off.

