---
id: main-red-two-kernel-rows-cost-over-one-second-in-the-fast-set
kind: issue
title: Main red (cost gate): two kernel fast-set rows cost over 1 s alone, in loop_winding and geom-brep's contact
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-25
---


## What

The hosted `test (kernel)` of PR 10809 (job 159757506437, 2026-12-24, head
`02c9c145e8`, main merged at 22:48Z) fails its cost gate on two rows that
the PR's diff does not touch. The bar is 1.0 s for any fast-set row, and the
runner read 1.000x the median one:

| row | alone | in the parallel pass |
|---|---|---|
| `topo` `loop_winding::wall_rows::an_island_a_movement_turns_over_refuses_naming_its_two_edges` | 1.614 s | 2.401 s |
| `geom-brep` `contact::tests::two_walls_breakpoints_beside_each_other_are_read_either_way_round` | 1.009 s | 1.770 s |

The PR's run of an hour before, on an older main, did not have them. The
merge that brought either was not looked for. The second is at the bar, so
it can pass on a faster runner. Until they are cheaper or on the slow list,
they can turn any kernel PR's gate red.

The second is on the slow list since PR 10606, with the nine others of its two
files that cost over 0.25 s. The `topo` row is what is left.

## Done when

Each is under the bar, or on the slow list in `.config/nextest.toml`.

## Closed (2026-12-25)

Both are on the slow list, with two `editor-core` rows of 6.4 and 6.2 s that
the gate of PR 10795 found over the same bar. Making them cheaper is not
owed here.
