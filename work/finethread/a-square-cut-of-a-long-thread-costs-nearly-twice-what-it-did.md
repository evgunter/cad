---
id: a-square-cut-of-a-long-thread-costs-nearly-twice-what-it-did
kind: issue
title: A square cut of a long thread costs nearly twice what it did on 2026-12-27
status: dispatched
opened: 2027-01-02
priority: P2
cost: M
branch: finethread/long-thread-cuts
---


Each test alone, one run, opt 1, on a 4-core box. "Now" is main at
`4abfca0055b` with the fix of
`a-thread-is-cut-ten-times-slower-at-1e-6-since-12-27`; "then" is
`9a2ec50549e`. The tests' cuts are the same in both.

| `sweep::all screw_walls_cut_square::` | ε | then, s | now, s |
|---|---|---|---|
| `twenty_turns_are_cut_at_any_angle_of_the_first_quarter` | 1e-9 | 30 | 57 |
| | 1e-6 | 101 | 120 |
| `a_wall_is_cut_at_a_round_part_of_a_turn` | 1e-9 | 25 | 42 |
| | 1e-6 | 13 | 21 |

**Not bisected.** Of 70 samples of the stack of the second test at 1e-9, 10
stand under `topo::census::spline_apart::spline_faces_apart`, which the
Boolean asks of its pairs of spline faces (`section_pairs`, `walk_pairs` in
`crates/topo/src/boolean/ops.rs`); none of 70 samples of 2026-12-27 do. The rest is spread over the stages as it was. So
that reader is a lead, and by its share not the whole.
