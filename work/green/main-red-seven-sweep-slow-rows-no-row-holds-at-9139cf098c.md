---
id: main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c
kind: issue
title: main red (slow set): seven sweep rows that no row holds, at 9139cf098ce
status: open
opened: 2026-12-26
---


Seven slow rows of `sweep` are red on main at `9139cf098ce`, at the default
ε, and no tracker row named them. They were found by a whole slow run of
`sweep` for PR 10888 (`probe` run 51847530371, 35 red of 5,389), and each was
then run on plain main at that commit, where it stops on the same message.
The other 28 have rows.

| row | how it stops |
|---|---|
| `a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron` | the finish refuses `VolumeUncomputable`, escalated, at `Sym<Interval>` |
| `corner_patch_chart_poles::every_corner_patch_encodes_its_side_and_holds_no_pole_off_a_vertex` | the cube's fillet refuses `VolumeUncomputable`, its margin `Invalid`, at `Interval` |
| `ring_carry_through_by_piece::interval_lane::a_polygonal_ring_decides_at_interval` | the same, at `Interval` |
| `a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided` | the assertion at `:138`: `topo::SeparatingRead::Gap` "was decided" |
| `cross_solid_apart::a_block_over_a_plates_top_still_refuses` | the assertion at `:940`: an unrecorded `ConformalPatch` of class `Rest`, and `CensusUndecidable` |
| `join_pierce_runs_sweep::a_four_and_a_two_crossing_pair_at_the_notchs_corner_build_every_op` | one run of the sweep is not sound: `t3p=false`, its volume right |
| `join_pierce_runs_sweep::a_six_crossing_pair_at_the_notchs_shared_corner_builds_in_both_orders` | the same |

The first three look like one cause, a volume read at an enclosure scalar, and
the last two like another. That is an inference from the messages. Nothing was
bisected.

**Done when** each is green, or held by a row that names its cause.
