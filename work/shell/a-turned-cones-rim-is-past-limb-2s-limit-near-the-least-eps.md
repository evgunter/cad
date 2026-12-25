---
id: a-turned-cones-rim-is-past-limb-2s-limit-near-the-least-eps
kind: issue
title: A turned cone's long rim is past limb 2's limit near the least ε, where the body at home is not
status: open
opened: 2026-12-25
priority: P3
cost: M
---


## What

A frustum with a spindle cap (radii 300 m and 200 m, 300 m tall) revolves
and finishes, and its image under a rotation is then refused:
`EdgeCertification` with `AnalyticRung3(KernelLimit { operand: Cone })` on
the cone's two rims, whose nets are 566 m and 849 m across. A rigid motion
should not change whether a body is finished (`[intrinsic.contingent]`).

Limb 2's bound on the turned rims ends between 1.9e-12 m and 3.8e-12 m, so
the refusal is seen below about ε = 4e-12:

| ε | the cone stores its half-angle (main at `5d31e3967c`) | the cone stores its slope |
|---|---|---|
| 1.37e-12 | the revolve refuses the frustum at home | it revolves; its four turned images are refused |
| 3e-12 | two turned images are refused | all pass |
| 5e-12 | all pass | all pass |

The row is `a_finished_spindle_body_turned_rigidly_finishes_with_its_home_volume`
(`crates/sweep/tests/a_turned_spindle_body_stays_finished.rs`), which
skips a turned image refused by this limit alone under ε = 3e-12.

## Done

When the bound on a turned rim is as tight as at home, or the limit is
read before the body is called finished, and the row's skip is gone.
