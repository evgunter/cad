---
id: main-red-a-ball-touching-a-donut-at-x250-refuses-its-union-at-1e-12
kind: issue
title: Main red at eps 1e-12: torus_touch_off_faces' ball at x250 refuses its union (FallbackExtentUnsupported), ahead of the rod's pin
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-03
pr: 8085
---


Filed by ONEHOME's frames lane (2026-12-01), found while checking the
rod pin its PR 7659 moved in the same row.

## Measured

At `CAD_TOLERANCE_EPS=1e-12`,
`sweep::all torus_touch_off_faces::the_off_face_touches_build_at_every_scale`
(`crates/sweep/tests/torus_touch_off_faces.rs:482`, a slow-set row)
panics at `crates/sweep/tests/extent_scan_off_face_tangency.rs:127`:

> Union refused: FallbackExtentUnsupported { operand: A, face: FaceKey(4v1), what: "a curved face and a face of the other solid have tangent or near-tangent carriers and no crossing layer saw an event; the section's component count is not certified there" }

The pair that refuses is `donut ×2.5e2, ball: Union`, found by printing each
op's label in `assert_every_op`. The brick at ×250 builds every op before
it. Same panic on main `17b0e68dcb` and on PR 7659's merge head
`3c6c8e9d6e`. At the default ε the row passes. Not bisected.

## What it hides

The ball comes before the rod at ×250, and the row's rod pin
(`ROD_FRAME_COST`, `:542`, `props_cylinder_circle_off_axis` in
`(1.1e-12, 1.25e-12]`) only runs at ε 1e-12. So since this red, that pin
is never reached. With the ball skipped by a local edit, the rod pin holds
on `3c6c8e9d6e`, and it turns red at main's earlier band
`(1.65e-12, 1.8e-12)`.

## What is owed

Decide whether the ball's touch at ×250 should build at ε 1e-12 (the row
says it does, `:518`) or refuse at the extent scan as the rod does
from `ROD_SCAN_STOPS` on. Then fix it, or pin the ball's refusal the way
the rod's is pinned, so that the rod's pin is read again.

## Closed

Held and filed (PR 8085, GREEN U27). The row is `test_utils::pinned_red::row` at 1e-12 and runs as written at the default ε and 1e-6. The stop has moved since this row was filed. On main `d21a7a0eb7` (probe run 47049820759) a touch at ×250 escalates `Coincidence(TangentLocus, Moot)` at `st_critical_gap`, not FallbackExtentUnsupported, and the pin holds that. The fix is ORBIT's `work/orbit/the-off-face-touches-at-x250-escalate-a-tangent-locus-ahead-of-the-rods-pins-at-1e-12.md` (P2, beside its rod row). It names TANG's PR 7987 as the likely mover and keeps the rod pins' re-read as owed.

**The rod's pin is lifted (NEARPOINT, PR 9506, 2026-12-18).** `ROD_FRAME_COST` is gone: with the rim centre read across the axis, the ×250 rod finishes at ε 1e-12 (run locally with the ball skipped). The outer pin at `st_critical_gap` still stops the row first, so no live row witnesses the rod's finish.
