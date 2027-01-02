---
id: kernel-scalar-probe-rows-print-and-assert-nothing
kind: issue
title: Eight kernel scalar probe tests print what they measured and assert nothing about it
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

Eight `#[test]` functions build a fixture, print what they measured and
assert nothing about it, so no answer the kernel gives turns them red
(only a panic does). None is `#[ignore]`d.

In `crates/geom-core/tests`:

- `cert3r1_poison_detail.rs:19` `r1_poison_triage`, the file's only test: a
  zero axis through `Mat3::rotation_about` and
  `Mat3::identity_minus_rotation_about` at `Interval`. An operator that
  certified a finite entry there would pass. `r2_cert3_probes.rs`
  `r2_degenerate_axis_refuses_at_zero_angle` asserts that for the operator,
  so this one looks deletable.
- `r2_cert3_probes.rs:91` `r2_small_angle_scaling_extended`: prints the
  ratio of the translation's width to `θ · w(q)` and holds it to nothing.
- `r2_cert3_probes.rs:285` `r2_bit_movement_and_fixed_point_residual`:
  prints the fixed-point residual. `cert3r1_probes.rs`
  `r1_fixed_point_residual_f64` asserts one, on one anchor and one axis.
- `r2_cert3_probes.rs:363` `r2_anchor_fixed_point_under_degenerate_normalization`:
  its doc says "Measured, not asserted".
- `r2_cert3_probes.rs:407` `r2_where_does_the_residue_actually_come_from`.
- `m10_7_r1_sym_probes.rs:498` `r1_copysign_of_zero_by_a_poisoned_sign`:
  prints whether the symbolic tier proves `copysign(x − x, sqrt(−1))` zero.
  That is a verdict: a tier that began to claim, or stopped claiming, a
  theorem over a sign with no real value would pass.
- `m10_7_r1_sym_probes.rs:681` `r1_near_budget_product_cost`: prints a wall
  time, and counts that nothing reads.

In `interval-transcendentals/tests`:

- `m1r2_probe.rs` `probe_subnormal_reciprocal_corner` (compiled under
  `oracle-inari`): prints the endpoint steps between `powi(-1)` and the
  oracle just above `2^-1024`. It does not call `assert_contains`, so an
  enclosure that missed the oracle's passes.

## What closing it takes

For each row, assert the answer it prints, or delete it where a live row
already covers the fixture. The two `m10_7` rows and the four `r2_cert3`
rows were written as evidence for a review, and their questions are
answered.

## Not verified

Read, not run: what each row prints today is not recorded here.
