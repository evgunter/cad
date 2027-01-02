---
id: the-screw-walls-turned-and-bored-run-ten-to-forty-times-as-long-since-pr-12270
kind: issue
title: Since PR 12270 the turned and bored screw walls run ten to forty times as long, and nine rows pass the nightly's half hour
status: closed
opened: 2026-12-31
closed: 2027-01-01
priority: P2
cost: M
---



## What

Nine screw rows of `sweep::all` ran out of the nightly's 1,800 s on 12-30, where on 12-29 each passed in under 13 minutes and most in about a minute. Their times on the two nightlies (hosted, opt-level 2, the same runner class):

| row | ε | 12-29 | 12-30 |
|---|---|---|---|
| `screw_walls_cut_square::a_wall_is_cut_at_a_round_part_of_a_turn` | default / least | 188 s / 127 s | 1,117 s / out |
| `screw_walls_turned_and_bored::a_coil_of_round_wire_is_turned_and_not_grazed` | default / least | 21 s / 74 s | 490 s / out |
| `screw_walls_turned_and_bored::a_cylinder_may_stop_at_a_round_part_of_a_turn` | default / least | 13 s / 37 s | 199 s / out |
| `screw_walls_turned_and_bored::a_shank_nearly_as_wide_as_the_crest_or_the_root_is_joined` | default / least | 4 s / 24 s | 867 s / out |
| `screw_walls_turned_and_bored::a_tool_flush_with_the_threads_ends_is_cut_either_way_round` | default / least | 43 s / 70 s | 268 s / out |
| `screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_first_quarter` | default / least | 101 s / 52 s | out / out |
| `…_of_the_second_quarter` | default / least | 93 s / 40 s | 1,793 s / out |
| `…_of_the_third_quarter` | default / least | 101 s / 41 s | out / out |
| `…_of_the_last_quarter` | default / least | 93 s / 47 s | 1,443 s / out |

At 1e-6 every row stayed inside the half hour (the coil went from 4 s to 56 s, the twenty turns from about 60 s to about 170 s), and `a_cylinder_may_stop_anywhere_along_the_thread`, which passed, went from 51 s to 1,729 s at the least ε.

Bisected locally on `a_cylinder_may_stop_at_a_round_part_of_a_turn` at the least ε (GREEN lane B, round 16, over the 264 merges between the 12-29 and 12-30 nightlies, a timeout counted as red): it turns at SECTARMS's PR 12270 (`8d487c02a52`, "Spline walls that stand apart are cleared before their section is read"). In a local dev build it takes 34 s at the merge's first parent `37fec08ff30`, and at the merge it had not answered after 25 minutes, when it was stopped.

The merge asks first, for each pair of spline faces, whether they stand apart, by its wall's net restricted to a window round the face's loops. A screw's turns are many faces on one wall, so the question is asked of many pairs on one surface, which the lofts that the merge measured do not have. That is the likely place to look, not a measured one.

These nine are held here as timeouts, not pinned: each still answers, only slowly.

## Done when

Each of the nine passes the nightly's half hour at every ε again, at about its 12-29 time, with the merge's faster lofts kept.

```sh
CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(=screw_walls_turned_and_bored::a_cylinder_may_stop_at_a_round_part_of_a_turn)'
```

## Closed (2027-01-01, PERF)

The cure is PR 12396 (two walls are asked whether they stand apart without
cutting either whole), merged 12-30. The nightly of 2027-01-01 (run 53094285099,
at `47484b3620`) has every row inside the half hour at all three ε, and all but
the shank within about half again of its 12-29 time. Seconds, on machines that ran the suite some 1.1 times as slowly as
12-29's:

| row | default, 12-29 | 01-01 | least, 12-29 | 01-01 |
|---|---|---|---|---|
| a wall cut at a round part of a turn | 188 | 47 | 127 | 99 |
| a coil of round wire | 21 | 23 | 74 | 49 |
| a cylinder at a round part of a turn | 13 | 16 | 37 | 47 |
| a shank nearly as wide | 4 | 10 | 24 | 42 |
| a tool flush with the ends | 43 | 25 | 70 | 80 |
| twenty turns, four quarters | 93 to 101 | 109 to 150 | 40 to 52 | 34 to 59 |

`a_cylinder_may_stop_anywhere_along_the_thread` takes 24 and 64 s, from 21 and 51.
The shank takes 2.5 and 1.75 times its 12-29 seconds, 10 s and 42, and is left so.
