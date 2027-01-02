---
id: geom-brep-fuzz-rows-print-what-they-read-and-floor-none
kind: issue
title: Fourteen geom-brep curve sweeps judge only the answers a door gives and floor none, so a door that refuses every draw passes them
status: open
opened: 2026-12-25
priority: P3
cost: E
refs: [topo-batteries-count-what-they-read-and-floor-none, varying-seed-sweeps-assert-searched-coverage-floors]
---


## Finding

Each sweep below draws poses, judges the definite answers, and lets a
refusal pass. None asserts that any answer was given, so a door that
refused every draw would leave the row green. Most print the tally, and
the gate discards a passing row's print (`test_utils::vacuity`'s module
docs). Found by reading: no test was run and no tally was measured, so
none is claimed to be vacuous today. The rows are sound in what they
assert. What is missing is any sign that they still assert it.

Paths are under `crates/geom-brep/src/`.

- `curve_face/conic_quadric/cone_rows.rs:510`
  `certified_answers_hold_against_the_quadric_form`, and `:611`
  `grazes_and_apex_passes_never_certify_what_they_cannot`: print
  `certified` and `misses`.
- `curve_face/conic_quadric/ellipse_rows.rs:457`
  `hold_against_the_true_distance`, under a varying row (`:440`) and a
  pinned one; and `:585` `no_certified_miss_on_a_graze`: the same.
- `curve_face/conic_quadric/in_band_sweep.rs:396`
  `a_first_harmonic_extreme_at_the_bands_edges_is_answered_truly_or_not_at_all`:
  prints `answered`.
- `curve_face/conic_quadric/shallow_sweep.rs:215`
  `no_certified_root_of_a_shallow_ladder_crossing_is_placed_past_the_band`:
  prints `judged`, which is raised before the answer is read and so counts
  the refusals too. The print cannot show the loss either.
- `curve_face/ellipse_torus.rs:458`
  `certified_torus_answers_hold_against_the_true_distance`: prints
  `certified` and `misses` per family.
- `curve_face/window_fuzz.rs:48`
  `a_refused_members_near_points_lie_in_a_window`: skips a draw with no
  undecided window, or with any meeting or shared run, and counts nothing.
  A member that never refuses leaves nothing checked.
- `curve_pair/pose/far_rows.rs:68`
  `the_parallel_screen_clears_a_far_centred_conic_only_where_it_is_clear`,
  and `:94` `the_harmonics_near_extreme_reads_a_far_centred_conics_belly`:
  print `definite` at each distance.
- `curve_pair/far_graze_rows.rs:215`
  `a_line_grazing_a_far_centred_conic_is_read_wrong_nowhere_past_the_touchs_placement`:
  prints `definite`.
- `curve_pair/leaning_pair_rows.rs:243`
  `no_order_answers_with_fewer_meetings_than_a_leaning_pair_has`: prints
  `read` and `judged`.
- `curve_pair/found_meeting_rows.rs`
  `a_planted_end_hides_no_second_meeting`: prints `two`, the reads that
  found a second meeting, which is the case that the row is about.

A floor that counts the wrong thing, beside them:
`curve_face/line_clearance_fuzz.rs:102`
`a_segment_outside_at_both_ends_is_read_against_the_closed_form` floors
`bellies > 100`, but raises `bellies` before it skips a refusal
(`:190`). `clears` has the same shape. The floor holds with every belly
crossing refused.

## What holds part of this today

Other rows floor or pin answers of the same doors on fixed poses, so a
door that refused everything would very likely go red elsewhere:
`the_first_harmonic_arm_places_its_roots_along_the_arc` and
`the_near_gap_families_certify_by_their_stored_form` for the conic
door, for example. A loss of reach confined to the drawn families would
not. Not checked door by door.

## What a unit here owes

`curve_pair/meet_oracle.rs`'s `the_closed_forms_decide_most_draws` is
the shape to copy: the search keeps its varying seed, and a second row
on a pinned draw floors the share decided.
`varying-seed-sweeps-assert-searched-coverage-floors` says why the floor
should not sit on the varying draw. Set each floor from a measured run at
each ε row. In `line_clearance_fuzz`, count a belly and a clear once it
is answered, and measure before keeping `100`.

## 2026-12-26: two of the sweeps have a floor (ONEROUND, `oneround/conic-root-slacks`)

In `conic_quadric/cone_rows.rs`,
`certified_answers_hold_against_the_quadric_form` asks for nine tenths of its
draws answered (97.8% or more measured at each ε) and
`grazes_and_apex_passes_never_certify_what_they_cannot` for half (69% or
more). Both floors sit on the varying draw, seven or more standard deviations
below what it gives. The other sweeps above are open.
