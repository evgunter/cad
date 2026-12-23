---
id: some-uneven-knot-apex-nets-refuse-in-band-at-1e-12
kind: issue
title: Some apex-ended nets with uneven knots refuse in band at check 4's envelope terms at ε 1e-12, their apex part's whole bound near the band's edge
status: open
opened: 2026-12-22
priority: P3
cost: M
---


Filed by `sectcone/apex-arc-chart` (PR 9745's second fix pass), 2026-12-22, from its confirming review's note 5. The code is PCERT's (`geom_brep::pcurve_cache`, `projected.rs`).

## What

A spline carrier on a cone that leaves or reaches the apex, with its end stated, images and certifies (`apex_end_rows`) on the rows' graded knots. The PR 9745 confirming review swept nets with uneven knot refinements, weights and scales: at ε 1e-12, 32 of 528 configurations refuse, typed, in band at check 4's envelope terms (`Escalated { check: EnvelopeTerm(Incidence) | EnvelopeTerm(Fidelity), .. }`, margins about `1e-12`): the knots `[1e-6, 0.5]` at every weight, `[1e-3]` at weights `10ⁱ`, and `[1e-4, 0.3, 0.9999]` at weights `(1/3)ⁱ`. The earlier schedule (the speed bound times the weight ratio, before the first fix pass's reach-off-the-controls grading) refused more of them.

Every apex edge's envelope is set by `APEX_SHARE` and the apex part's reach (`projected.rs`, the doc of `APEX_SHARE`: up to `0.86·ε` at 1e-12 on nets of one to four spans), so a net whose end span is long against its first refined knot, or whose weights push the apex part's reach or a neighbour part's fidelity up, reads within the band of ε and escalates.

## The likely shape

Grade the end span until the apex part's whole bound, not its reach, is under the share (the whole bound is about `2.4·R`), or derive the share from the run's band and the part's own terms rather than fixing it at `1/8`; or cut the first knot span by the weights' ratio as well as its length.

## Done when

The swept uneven nets certify at ε 1e-6, 1e-9 and 1e-12, or each refusal left is pinned with its reason.
