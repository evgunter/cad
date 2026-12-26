---
id: three-turn-rows-cost-over-a-quarter-second-in-the-fast-set
kind: issue
title: three rows of loop_winding::turn_rows cost 0.29 to 0.68 s in the fast set, and it has no quick row on a curved edge short of its vertices
status: open
opened: 2026-12-24
priority: P4
cost: E
---


Measured on PR 10684's first run (job 159534409074), at the median runner:

| row of `crates/topo/src/loop_winding/turn_rows.rs` | alone |
|---|---|
| `the_shapes_no_movement_reverses_are_read` | 0.677 s |
| `no_movement_within_eps_turns_over_a_loop_that_is_read` | 0.373 s |
| `a_loop_a_movement_turns_over_refuses_naming_its_two_edges` | 0.287 s |

So the next PR that edits a helper of that file is red on all three: the bar
is 0.25 s for a test that a diff adds or edits. PR 10684 put
`a_curved_edge_is_joined_to_its_vertices` (1.09 s) on the slow list. One
reading of it at each ε, `twelve arcs` one way round at `f64`, cost 0.07 s in
the same run and would keep that case in the fast set.

**The three are on the slow list since PR 10881**, whose edit to
`loop_winding.rs` turned the gate red on them, with four more of the module:
`turn_rows::arcs_as_thin_as_a_movement_are_not_read_off_their_chords`
(0.26 s), and `wall_rows`' `the_islands_no_movement_reverses_are_read`
(0.97 s), `an_edge_left_out_on_a_wall_is_charged_a_disc` (0.60 s) and
`no_movement_within_eps_turns_over_an_island_that_is_read` (0.45 s). What is
left of this row is the quick readings that would keep each case in the fast
set.
