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

## A fourth row, and one of the two suspects is out (2026-12-25 13:07Z, SCALAR)

- `sweep`
  `a_face_entered_for_its_side_measures_as_the_body_alone::a_hollowed_ends_sphere_face_measures_as_the_body_alone`
  panics at the same pin on main at `661f2375e24`, at ε 1e-9. It takes 17 s,
  so it is the cheapest of the four to bisect with. On PR 11092's branch, where
  it was read, the backtrace ends in `SectionTable::carried`, from
  `join::germ_section`, inside `subtract`.
- That branch was green on it with main at `da1eed6f350`, which holds PR 10891,
  and red with main at `30b71e616c8`. So for this row the merge is one of the
  eight between them: PRs 11012, 11082, **10503**, 11079, 11083, 11089, 11006
  and 11090. PR 10503 is the one that rewrote `section_table.rs` and
  `k_stats.rs`. Not bisected further.
- Not seen before: slow rows that cut a donut with a Boolean fail at the same
  line (three on that branch).
- A fifth, on PR 11058's branch with main at `f4cb5aeb96d`, which holds PR
  10503: `sweep`
  `band_open_mixed_chain_shapes::a_curved_mate_with_a_ring_below_the_strip_blends`.
  That PR touches no held value. Not run on main itself.

## Seven viewer rows, and not one, and main has them (2026-12-25, SMOOTH)

Run locally at main's `7a17dacb64a` with `--features app`, in the worker thread
`viewer-door`, at the same line:

- `drive::pattern_member_pick::a_row_of_holes_is_no_part_in_pieces`
- `keyboard_menu::driven::an_offer_taken_by_a_key_leads_to_the_commit`
- `open_on_selection::driven::a_boss_is_joined_to_the_plate_it_stands_on_without_picking_either`
- `open_on_selection::driven::the_strip_waits_for_the_pointer_to_leave_before_it_pans`
- `open_on_selection_review::driven::review_a_pan_by_hand_outlives_the_pan_that_waited`
- `open_on_selection_review::driven::review_an_open_tool_joins_a_boss_by_the_keyboard`
- `open_on_selection_review::driven::review_the_strip_around_the_selection_waits_for_the_pointer_too`

The whole viewer suite, run on `smooth/recourses`, found no other.

## More sightings (2026-12-25)

Two `editor-core` slow rows take the same panic in PR 11067's gate:
`intent_s5_c_quietable::a_headed_press_fit_is_not_quietable` and
`intent_s5_c_quietable::an_overlap_past_a_spheres_carrier_is_loud`. Both
pass with the check switched off.

## PR 11105 mends the four `sweep` rows named above (2026-12-25, SECT)

Run with the check on, at the default ε, at `4901f0a1b`: main `91dc5c2ad`,
which holds PR 11105 (`aa82d3fc643`), with PR 11095 merged. All four pass:

- `a_hollowed_ends_sphere_face_measures_as_the_body_alone`, 3.9 s
- `a_curved_mate_with_a_ring_below_the_strip_blends`, 35 s
- `the_reorder_leg_builds_where_the_boolean_serves_the_band`, 38 s
- `every_reachable_crossing_pose_refuses_typed_or_answers_correctly`, about
  14 minutes, which is the cost that
  `the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower`
  holds

**Why.** `Kept::get` compares a held section with the one derived again by
their `Debug` text. That text held a test build's own mark on a locus
certificate, `proved_again`, which is set on the held one once the pin has
proved it and unset on the fresh one. So the texts differed where no value
did. PR 11105 makes the mark's text the same either way
(`main-red-a-held-section-is-compared-with-its-proved-again-mark`). A release
build has neither the mark nor the comparison, so for this cause no reader got
another answer.

That the mark is these four rows' cause is by reading and by their turning
green: none was run with PR 11105 alone taken out, and the two texts were
compared on another body.

**Left to run** with PR 11105 in: the viewer rows, the two `editor-core` rows,
and the rows that cut a donut with a Boolean.

## 65 rows in one slow run, before PR 11105 (2026-12-25, BOXFINISH)

PR 11110's hosted slow run at 1e-9 (run 51784263476, at `a3fcdb16557`, which
does not hold PR 11105) was stopped by its runner after 2,149 of 24,158 rows. 65 of those
failed with this panic: 43 in `editor-core` and 22 in `sweep`. Not run yet with PR 11105 in.
