---
id: worst-case-folds-drop-a-nan-before-an-upper-bound-in-six-geom-core-tests
kind: issue
title: Six geom-core tests fold their worst error through f64::max before an upper bound, so an operation that answers NaN passes
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

Six tests keep the worst error they have seen in a variable that starts at
`0.0`, update it with `worst = worst.max(error)`, and assert only
`worst <= bound`. The inherent `f64::max` drops a NaN operand, so an
operation that answered NaN on some draws, or on every draw, leaves the
worst where it was and passes. Nothing else in these tests asks whether the
answer is a number.

All in `crates/geom-core`:

- `tests/review_m0_pr5.rs:75`
  `stackup_dual64_deriv_matches_analytic_and_central_diff`: both
  `max_rel_analytic` and `max_rel_cd`. A `Dual64` derivative of NaN at all
  2000 angles passes a test that is about the derivative.
- `tests/cert3r1_probes.rs:208` `r1_fixed_point_residual_f64`: `worst_new`
  and `worst_old`.
- `tests/props1_evidence.rs:218`
  `rejection_is_accurate_at_f64_over_the_corpus`: `worst_ortho`.
- `src/linalg/rigid_motion.rs:5573`
  `the_least_turn_carries_from_onto_to_within_a_few_ulps_near_opposed`:
  `worst`. The floor on `direct` is on the other spelling's miss.
- `src/linalg/rigid_motion.rs:6346`
  `a_turn_repeated_a_hundred_times_keeps_a_far_points_distance`: `worst`.
- `src/linalg/rigid_motion.rs:7124`
  `a_point_read_through_a_stored_frame_and_placed_back_is_within_the_floor`:
  `worst`, folded twice. This one also `continue`s where the door refuses the
  drawn frame and counts nothing, so a door that refused every draw leaves
  `worst` at 0 and passes. Its neighbour at `:6579`
  (`a_frame_the_door_admits_at_its_edge_is_stored_within_the_bound`) asserts
  `admitted > 1000` over the same draw, and measures through
  `test_support::polar_distances`, which asserts its own reach and so stops a
  NaN.

`inverse-round-trip-row-drops-a-nan-entry-through-f64-max` is a seventh
instance, in `review_m0_pr6.rs`, with the fold spelled
`.fold(0.0f64, f64::max)`.

## What closing it takes

Fold with a maximum that keeps NaN (`Real::max` does; `worst <= bound` is
then false), or assert `error <= bound` at each draw. Give `:7124` the
admitted floor its neighbour has.

## Not verified

Read, not run, and no planted NaN was tried. The list is from a script that
matched `x = x.max(` against `assert!(x <= …)` inside one `#[test]` in
`crates/geom-core` and `interval-transcendentals/tests`, then read by hand.
Folds spelled another way, and other crates, were not swept.
