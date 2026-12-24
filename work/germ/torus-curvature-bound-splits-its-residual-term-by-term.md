---
id: torus-curvature-bound-splits-its-residual-term-by-term
kind: issue
title: implicit.rs torus_curvature_bound bounds the torus residual's curvature summand by summand, so it is non-zero on a circle lying on the torus
status: closed
opened: 2026-11-29
closed: 2026-12-24
priority: P2
cost: M
refs: [a-torus-meridian-rims-span-bound-is-wider-than-the-band]
---


Filed by the TANG orchestrator from a designer's report on `a-torus-meridian-rims-span-bound-is-wider-than-the-band` (2026-11-29). Not probed.

## Finding

`geom_brep::tangent`'s circle arm bounded the torus residual `(|p−c|² + R² − r²)/2r − (R/r)·|w|` by bounding each summand's second derivative and adding them. On a meridian the two summands swing by about `R` each and cancel exactly, so the bound reads 1.21 m on a circle that lies on the torus (TANG is retiring that arm for C2 limb 2). `implicit.rs` `torus_curvature_bound` (the arc residual curvature of the torus spec's PR-2) looks like the same summand-wise construction: worked by hand at about 0.24 per rad² on a meridian, non-zero on exact circles. Measure it, and check whether its consumers (the circle and arc residual range) should read the composite (C2 limb 2: "the cancellation that is the whole content of the claim survives into the bound").

`torus_curvature_bound` and both its consumers (`circle_arc_residual_range`, `circle_residual_curvature_bound`) are deleted by `oneround/dead-doors` (2026-12-11): no production code called them. Nothing is left here to measure.

## Closed (2026-12-24, tracker clean-up): moot

`torus_curvature_bound` and both its consumers were deleted by `oneround/dead-doors` (PR 8987); no symbol of the name is left in `crates/`.
