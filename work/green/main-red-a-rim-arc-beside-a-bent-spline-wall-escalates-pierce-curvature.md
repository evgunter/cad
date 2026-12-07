---
id: main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature
kind: issue
title: main red: a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder fails on main with a PierceCurvature escalation
status: open
opened: 2026-12-07
priority: P1
cost: M
---


Found by the FULL review of PR 8688 (HELDRECORDS `rim-wrap`, 2026-12-07),
running `sweep`'s slow set on the PR's merge base and on its head.

## Measured

`crates/sweep/tests/a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs`
`a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder` (slow
set) fails on both sides with a `BooleanError::Escalated` whose decision
is `PierceCurvature`. So it is red on main, independent of PR 8688.
The reviewer reported it; this lane did not re-run it (it costs several
hundred seconds per union in a debug build, see
`work/ssiedge/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes.md`).
The rows that name the test (that SSIEDGE row on its cost, and closed
SPLICE and GAUGE rows) pin it at the description's `TubeStraddles`, not
at this escalation, so no open row names this red.

## Done when

The row is green on main at the default ε, or re-pinned to what main
does, with the reason the union now escalates `PierceCurvature` before
the description it was pinned at.

## 2026-12-07 — it now hangs (PR 8688's delta review)

On main cb8398482 and on PR 8688's head, the row no longer fails in
about 30 s. It hangs: it was killed at 608 s on base and at 1530 s on head.
Whatever owns the fix should read both the escalation and the hang.
