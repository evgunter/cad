---
id: uncalled-rounding-doors-readers-and-the-door-gate-are-deleted
kind: unit
title: The rounding doors and readers no production code calls are deleted, with the gate that counted reads through a door
status: closed
opened: 2026-12-11
priority: P1
cost: E
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/dead-doors
refs: [8299]
closed: 2026-12-11
pr: 8987
---


## The unit

U0 of the re-posing census (`analysis/oneround/reposing-census/units.md`
on `oneround/reposing-census` at `a2addf0122`, the parent row's cut),
under Ev's answer on PR 8299: nothing at `f64` holds a rounding bound,
so a charge behind a door is a charge.

1. Delete what no production code calls, with the tests that pin only
   it: `geom_core::running::euclidean`, `Rounded::abs`,
   `geom::curves::conic::Height::running_at`, and in
   `geom_brep::implicit` the arc readers `conic_residual_extremes`,
   `circle_residual_extremes`, `conic_arc_residual_range`,
   `harmonic_curvature_bound` and `sample_rounding`. The caller list is
   confirmed against the tree first; a reader that turns out to have a
   production caller stays and is reported.
   - `euclidean` stays: its one caller is `Tracked::net_drift`, inside
     `running`, which `spline-control-drift-is-not-charged-and-tracked-is-retired` retires.
   - `Rounded::abs` stays: `implicit::conic_cone_residual` reads it,
     and `curve_face::conic_quadric` reads that in production.
2. Delete `scripts/gates/rounded-bound-reads.{sh,counts}` and the
   bare-rounding gate's reason `door`; each row that carried it becomes
   `re-pose`.
3. `running`'s module docs say what PR 8299 decided.
4. `the-charge-gate-finds-charging-methods-by-their-name-prefix` is
   closed as moot, or kept with a line saying which later unit ends it.

Moves no production verdict and refuses nothing. No door is added to
`running` and no formula moves into one.

## Tier

E. A single STYLE review on Opus 5.5: deletions that can be read and
believed, and a missed defect (a deleted test that pinned more than its
dead reader) is cheap to restore.

## Closed

Landed by PR 8987 (2026-12-11 20:52Z). Reviewed once (a style review; approve with fixes, no major), and its fix pass, text only, read by the orchestrator. What it leaves is on the parent row `site-rounding-charges-owed-a-re-posing`: the sites the deleted gate registered, and the doors that keep a production caller.
