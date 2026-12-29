---
id: main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows
kind: issue
title: main red: a held value differs from the one derived again, in two sweep slow rows and one viewer row
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
pr: 11163
---


Three slow rows panic at `replay_or_derive`'s agreement pin
(`crates/geom-core/src/k_stats.rs:4301`): "a held value differs from the one
derived again".

- `sweep` `blend_recourse_followability::the_reorder_leg_builds_where_the_boolean_serves_the_band`
- `sweep` `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`
- `viewer` (`--features app`) `drive::pattern_member_pick::a_row_of_holes_is_no_part_in_pieces`,
  whose worker thread panics there

Three more, found 2026-12-25 by the round-rim-corner lane. The two `sweep`
rows fail alike on main at `b958cb7f661`, at ε 1e-9; the `editor-core` one was
seen on `band/round-rim-corner` and not run on main.

- `sweep` `blend_partial_revolve_rims::a_half_round_boss_with_a_drilled_wall_blends`
- `sweep` `band_open_mixed_chain_shapes::a_curved_mate_with_a_ring_below_the_strip_blends`
- `editor-core` `coincidence_door::every_band_a_revolve_mints_is_about_its_axis_output_at_sym`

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

## Evidence (2026-12-25, from PR 11087): 28 rows, in editor-core

Twenty-eight slow rows fail so in editor-core on main, by the count of PR 11087's
reviewer: the 17 named below, eight more in
`a_finding_names_an_edit_it_checked`, three in `review_10773_a`. At least two
more modules have some.

Seventeen slow rows of `editor-core::all` panic at the same line on main at
`79691bf32`, run locally at the default ε. On `a632d4f70`, which has main only
up to `da1eed6f3` (2026-12-25, 10:04Z), none does: 16 pass, and
`two_copies_on_one_axis_glue_their_walls_on_one_axis` fails as
`main-red-two-coaxial-coincidence-door-rows-read-four-vertex-fusions-as-asserted`
says. So the merge that turned them is between those two commits of main.
Until this is mended, the panic hides what these rows assert.

- `coincidence_door::`
  - `a_bore_glued_to_its_slid_copy_parts_when_one_end_moves`
  - `a_bushing_stacked_on_its_own_axis_glues_its_walls`
  - `a_collar_placed_by_values_is_two_axes_and_the_finding_names_the_mate`
  - `a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn`
  - `a_mate_on_an_annulus_states_its_plane_and_refuses_a_cone`
  - `a_refused_bundle_states_nothing`
  - `a_stated_axis_proves_a_wall_pair_the_fold_does_not`
  - `a_wall_swept_by_two_arcs_is_one_cylinder_only_where_their_radii_are_one`
  - `a_wall_whose_two_ends_are_two_variables_is_not_one_radius`
  - `every_band_a_revolve_mints_is_about_its_axis_output_at_sym`
  - `the_axis_edit_mates_the_copy_no_mate_reaches_in_either_cell_order`
  - `the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows`
  - `two_annuli_are_one_plane_only_where_every_end_is_one_height`
  - `two_copies_on_one_axis_glue_their_walls_on_one_axis`
  - `two_revolves_reading_one_axis_glue_unproven`
- `kept_proofs::`
  - `a_line_of_another_profile_is_cut_with_the_profile_that_draws_it`
  - `a_mate_elsewhere_onto_identity_copies_is_what_a_row_is_offered_an_edit_by`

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
- A sixth, on PR 11102's branch with main at `7f737785e56`: `sweep`
  `shell_pipe_tee::a_rod_on_a_ball_shells`, 142 s. The backtrace ends in
  `SectionTable::carried`, from `join::germ_section`, inside `union`. Not run
  on main itself.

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

## The seven viewer rows are still red with PR 11105, and why (2026-12-25, SMOOTH)

Run at main's `a11ada5e387`, which holds PR 11105, with `--features app`: all
seven panic alike, now at `k_stats.rs:4374`. In the two that were traced
(`a_boss_is_joined_to_the_plate_it_stands_on_without_picking_either`,
`a_row_of_holes_is_no_part_in_pieces`) the held value is a section at
`Sym<f64>`, read by `boolean::glue::section_door` through `SectionTable`.

**The texts part at an index, and not at a value.** Both texts of the first
row were printed. They are of one length, and part first at a margin's word on
its zero (`geom_core::predicate::ZeroWord`): `ZeroWord(1972)` held,
`ZeroWord(1977)` derived again. A word of 3 or more is a zero left on a
deferring session's list, and names its entry (`Zero::Deferred(i)` is `3 + i`).
Deriving again puts a new entry on the list, so its index is another. Every
value and node that stands before it agrees, and so do the 500 characters after
it, apart from the same word again. The rest of the text was not compared, and
neither were the other six rows' texts.

It is the same fault as PR 11105's, a comparison by `Debug` text that reads
what is no part of the value. By reading, the held index names the entry its
own derivation made, so a release build reads the right one there.

**Left to do**: compare a deferred zero as deferred, whatever its index, and
run the seven rows. The two `editor-core` rows and the donut rows were not run.

## Closed: the seven viewer rows and the two `editor-core` rows are green (2026-12-25, UX)

PR 11163 gives a deferred zero the same text whatever its entry's number is
(`ZeroWord`, `crates/geom-core/src/predicate.rs`). With it, on main at
`a11ada5e387`, the seven viewer rows and the two `editor-core` rows pass.

- **The merge that turned the viewer rows is PR 10503's**: all seven pass on
  its first parent, `3db1595eee8`, and fail on `a2fb4141477`.
- **The number was the only difference.** The two texts of the boss joined to
  its plate were written out and compared whole, and with the number alone left
  out of the comparison all seven rows pass on `a2fb4141477`. So a release build
  got no other answer here.
- **Not run**: the rows that cut a donut with a Boolean. The nightly has them,
  and one that is still red is a row of its own.
