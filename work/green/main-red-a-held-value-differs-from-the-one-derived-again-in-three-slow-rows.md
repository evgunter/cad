---
id: main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows
kind: issue
title: main red: a held value differs from the one derived again, in two sweep slow rows and one viewer row
status: open
opened: 2026-12-25
priority: P1
---


Three slow rows panic at `replay_or_derive`'s agreement pin
(`crates/geom-core/src/k_stats.rs:4301`): "a held value differs from the one
derived again".

- `sweep` `blend_recourse_followability::the_reorder_leg_builds_where_the_boolean_serves_the_band`
- `sweep` `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`
- `viewer` (`--features app`) `drive::pattern_member_pick::a_row_of_holes_is_no_part_in_pieces`,
  whose worker thread panics there

**Main has it.** The two `sweep` rows fail alike on main at `7f737785e56`,
run locally at the default ε. The viewer row was seen on PR 11049's hosted
run 51782324560 only, at the same line, and was not run on main.

The pin runs in test builds alone. In a release build the held value is used
as it stands, so **a reader there may get an answer that deriving it would
not give**, which is why this is P1.

**Not bisected.** By reading, PR 10503 (`attempts/pair-walk`, merged
2026-12-25 11:26Z) and PR 10891 (`attempts/ladder-sites`, 08:59Z) are the
merges of that day that touch held readings; ATTEMPTS owns both.

**Done when** the merge that turned them is named, the held value and the
derived one agree, and the three rows are green.

**Seven viewer rows, and not one, and main has them** (2026-12-25). Run
locally at main's `7a17dacb64a` with `--features app`, in the worker thread
`viewer-door`, at the same line:

- `drive::pattern_member_pick::a_row_of_holes_is_no_part_in_pieces`
- `keyboard_menu::driven::an_offer_taken_by_a_key_leads_to_the_commit`
- `open_on_selection::driven::a_boss_is_joined_to_the_plate_it_stands_on_without_picking_either`
- `open_on_selection::driven::the_strip_waits_for_the_pointer_to_leave_before_it_pans`
- `open_on_selection_review::driven::review_a_pan_by_hand_outlives_the_pan_that_waited`
- `open_on_selection_review::driven::review_an_open_tool_joins_a_boss_by_the_keyboard`
- `open_on_selection_review::driven::review_the_strip_around_the_selection_waits_for_the_pointer_too`

The whole viewer suite, run on `smooth/recourses`, found no other.
