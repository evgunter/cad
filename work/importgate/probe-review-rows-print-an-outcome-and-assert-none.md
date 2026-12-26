---
id: probe-review-rows-print-an-outcome-and-assert-none
kind: issue
title: "step-import: a dozen review-probe rows print what the import answered and assert nothing about it, one of them named for a refusal"
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection in a code-quality scan; not run.

## What

These rows print the import's answer in every arm and assert nothing
about it, so they fail only on a panic or a hang. The last of the arms is
often labelled `LAUNDERED`: the row says the outcome would be wrong, and
passes on it.

In `crates/step-import/tests/probe_review.rs`:

- `a5_nearly_coincident_planes_refuse`: named for a refusal, prints
  `a5b LAUNDERED: imported` and passes where the file imports.
- `a4_inference_on_demoted_bounds`: its doc says "never pick the pip", and
  an import whose tier 3 fails is only printed.
- `a1_control_box_face_sense_flip` and `a1_control_sphere_sense_flip`: a
  flipped face sense that imports is printed.
- `a6_unit_edges`, its `.MICRO.` half: prints a volume with "(expect
  1e-18)".
- `a3_sweep_all_tiers`: prints any tier that fails.
- `review_f5_cylinder_refusal_predicate`: prints, and only at ε 1e-7.

In the crate's `src`: `cr_r1_probes.rs`'s `p6_double_wound_circle_outcome`,
and `recognize_curve.rs`'s `r2b_c6_diagnostic`,
`d2b_is_the_mis_recovery_exploitable`,
`d6b_forged_turn_in_the_estimators_own_frame` and `d6c_which_arm_refuses`.

What it costs was seen in this scan. `a4_wrong_outer_designation_refuses`
planted its error by replacing the text `#59 = FACE_BOUND('', #58, .T.);`
in `die_pips.step`, which the fixture no longer holds (its `#59` is a
`CARTESIAN_POINT`), so the file it tested stated no wrong outer bound, and
the row passed whatever that file did. That row and the two unit rows of
A6 whose answer the code decides now assert their refusal.

## What would close it

Run each row, read what it prints, and pin it at the ε rows it holds at,
or delete the row where another already pins the same answer. The four
`recognize_curve.rs` rows are diagnostics of a certificate whose own rows
assert; check that before deleting them. Each `.replace` that plants an
error should check that its text was there.
