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

**A fourth row panics at the same line** (2026-12-25): `viewer`
(`--features app`) `keyboard_menu::driven::an_offer_taken_by_a_key_leads_to_the_commit`,
in the worker thread `viewer-door`, as `a_row_of_holes_is_no_part_in_pieces`
does. Both were red in one local run of the whole viewer suite on
`smooth/recourses` (branched from main at `7a17dacb64a`), which changes the
text of path refusals and no reading. The fourth was not run on main.
