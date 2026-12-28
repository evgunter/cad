---
id: three-turn-rows-cost-over-a-quarter-second-in-the-fast-set
kind: issue
title: three rows of loop_winding::turn_rows cost 0.29 to 0.68 s in the fast set, and it has no quick row on a curved edge short of its vertices
status: open
opened: 2026-12-24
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
