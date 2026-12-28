---
id: main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c
kind: issue
title: main red (slow set): seven sweep rows that no row holds, at 9139cf098ce
status: closed
opened: 2026-12-26
closed: 2026-12-26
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

## Closed (GREEN, lane B, round 11)

Each run on main `586a3724ca6` at the default ε, and bisected locally:

- `corner_patch_chart_poles::every_corner_patch_encodes_its_side_and_holds_no_pole_off_a_vertex` and `ring_carry_through_by_piece::interval_lane::a_polygonal_ring_decides_at_interval`: settled on main by nearpoint's PR 11271 (`f9cadce33b7`, "A sphere's corner patch has an area at Interval again"), which mends what nearpoint's sphere PR 10193 broke: a corner's sphere patch read no area at `Interval`. **These two trace to nearpoint**, broken by PR 10193 and mended by PR 11271.
- `join_pierce_runs_sweep::a_four_and_a_two_crossing_pair_at_the_notchs_corner_build_every_op` and `…::a_six_crossing_pair_at_the_notchs_shared_corner_builds_in_both_orders`: settled on main by SCALAR's PR 11305 (`42a4d5245da`, two joined pieces that share a rim and no area are joined).
- `a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron`: turned by SCALAR's PR 11092 (`bf58c776d29`). Pinned at 1e-9 on SCALAR's `the-tubes-bend-over-a-micron-refuses-its-volume-at-sym-since-pr-11092`; then settled on the next day's main by READREACH's PR 9980 (`e88b622677d`, one view of a moving value's ends at `Sym`), so the pin came out and that row closed.
- `a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided`: turned by ATTEMPTS's PR 10503 (`a2fb4141477`). Pinned at every ε on ATTEMPTS's `the-pins-gate-decides-the-bodies-gap-over-the-box-since-pr-10503` (P2).
- `cross_solid_apart::a_block_over_a_plates_top_still_refuses`: turned by SCALAR's PR 11106 (`d137d907ba7`), which reads the base resting on the top as an unrecorded contact. Not re-blessed, since no wall is read against the top any more. Pinned at every ε on SCALAR's `a-block-across-a-plates-arm-refuses-only-as-its-rest-since-pr-11106` (P2).
