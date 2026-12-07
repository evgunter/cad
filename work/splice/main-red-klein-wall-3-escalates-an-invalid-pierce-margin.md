---
id: main-red-klein-wall-3-escalates-an-invalid-pierce-margin
kind: issue
title: "Main red: klein wall 3 answers Escalated PierceCurvature with an Invalid margin on bool_pierce_sector_side_curved, so the tour panics (the wall MOVED) at 1e-9 and 1e-12"
status: dispatched
opened: 2026-12-07
priority: P0
cost: M
refs: [curved-demo-joins-build, 8579]
branch: splice/klein-wall-3-invalid-pierce-margin
---

Reported by TESSLANE on `curved-demo-joins-build` (2026-12-07); that row
holds the runs and payloads.

## What

Klein wall 3 (`demos/tour` `walls`, `wall3_pinned`) used to stop at
`GermFrameUnsupported { 6v1 Cone, 3v3 Nurbs }`. On main it now answers
`Escalated { decision: PierceCurvature, diag: Indeterminate { margin:
MarginDiag(Invalid), .. }, predicate: Some("bool_pierce_sector_side_curved") }`,
and `walls::join_wall` panics "the wall MOVED".
- At ε 1e-9: the render's tour step (run 47754186407).
- At ε 1e-12: `demo-tour eps_regression::tour_runs_green_at_eps_1e_12` (run 47754035011).

Every render on a branch carrying main fails at the tour step.

It was green at main `a567e859fd9` and red at `2e4b4e04f8e`. The merges
between those that touch boolean source are PR 8579 (SPLICE's germ-plane
unit, which reworked the sector-side readers in
`topo::boolean::sectors`), PR 8628 and PR 8667. Not yet bisected.

An `Invalid` margin is not a band verdict. It says a margin was built from
something that is not a number (a degenerate wall, a zero normal, a NaN),
so this is not simply a wall to re-pin.

## Done when

- The move is bisected to its PR.
- The `Invalid` margin is traced to its source and fixed there. A wall
  that legitimately moves to a new honest stop is re-pinned with its
  probe and findings entry re-derived; a margin built from a non-number is
  a bug, not a stop.
- The tour runs green at 1e-9 and 1e-12, with a row in the crate that
  built the margin pinning the pose.
