---
id: nine-profile-tests-fail-a-little-above-the-least-tolerance
kind: issue
title: Nine profile tests fail at a tolerance of 1.4e-12, a little above the least one that they run at
status: open
opened: 2026-12-24
priority: P3
---

`profile`'s fast tests pass at 1.37e-12, the least ε that the tests run at
(`.config/least-eps`), and at 1e-9. Between them some do not. Found by
the last review of `ellipse_to` (PR 10480) and measured again at that
PR's head. The review saw 14 fail at 1.4e-12 there and on main at
`95e6746ec`, and does not name them. After a later merge of main, 9 do.
None of them draws an ellipse.

| test | 1.4e-12 | 1.5e-12 | 2e-12 |
|---|---|---|---|
| `a_thin_loop_is_read_by_its_gaps::arcs_leaving_a_crossing_refuse_whether_or_not_they_reach_the_next` | passes | fails | fails |
| `a_thin_loop_is_read_by_its_gaps::two_arcs_over_one_chord_are_a_loop_by_their_gap` | fails | fails | passes |
| `fillet_centre::a_fillet_that_turns_nearly_a_half_turn_refuses_on_both_doors` | fails | fails | fails |
| `fillet_centre::the_coincident_carrier_recourse_is_followed_to_a_build` | fails | fails | passes |
| `fillet_run_fit::a_run_just_past_the_band_builds_and_then_escalates_a_span` | fails | fails | fails |
| `path_differential::line_by_arc_carrier_fillet_matches_loopbuilder_fillet_corner` | fails | fails | passes |
| `path_differential::the_advance_gate_discards_the_root_at_the_incoming_anchor` | fails | fails | passes |
| `path_property::the_new_arc_carrier_gates_decide_outside_the_band` | fails | fails | passes |
| `review_fillet_recourse_arm_r1_probes::a_guided_replay_ends_the_fillet_gate_as_the_gate_ends` | fails | fails | fails |
| `review_fillet_stored_tangency_r2_probes::the_window_turn_builds_at_every_decade_and_so_do_its_levers` | fails | passes | passes |

So a pass at the least ε is a pass at that one number. The failures seen
at 1.4e-12 are of three sorts:

- a build that the test expects is refused or escalates, such as a fillet
  refused `NearHalfTurn` where its chord is 0.3;
- a loop a few ε thin reads as a crossing;
- a text says that tightening the tolerance is no way out, near the
  floor, where the test expects it to be one.

Not looked into: which are the fixture's own numbers, near the floor on
coordinates of tens of metres, and which are the code's.
