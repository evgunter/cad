---
id: main-red-klein-wall-3-refuses-spline-crossing-unsettled-floor-at-1e-12
kind: issue
title: Main red: klein wall 3 answers SplineCrossingUnsettled { why: Floor } at 1e-12, so the tour panics (the wall MOVED)
status: closed
opened: 2026-12-19
priority: P0
cost: M
refs: [curved-demo-joins-build, 9446, 9601]
closed: 2026-12-20
---

Filed by the ORIGIN cross-program sitting, which met it on PR 9601's
hosted run (CI run 50446974186, job `demos (tour walk at eps 1e-12)`)
and reproduced it without that PR's change.

## What

`demo-tour eps_regression::tour_runs_green_at_eps_1e_12` fails. Klein
wall 3 (`demos/tour` `klein.rs`, "join the loop to the bulb (annular
mate)", `topo::union(&bulb_body, &top, tol)`, pinned by
`wall3_pinned`) answers

```
SplineCrossingUnsettled { operand: A, edge: EdgeKey(14v1), face: FaceKey(3v3), face_of: B, why: Floor }
```

and `walls::join_wall` panics "the wall MOVED" (`walls.rs`, `probe`).

Reproduced locally at main `d4839b7578f` (PR 9446 and PR 9578 merged)
with `cargo build --profile ci-tour --bin demo-tour` in `demos/tour`
and `CAD_TOLERANCE_EPS=1e-12 demo-tour <outdir>`: the same refusal,
exit 101.

Not bisected. The last PR runs with this job green are from before
PR 9446 (`oneround/loop-stops`, merged 2026-12-19T04:25Z, which
reworks the spline-wall stops: `ring_path/spline_wall.rs`,
`boolean/face_reading_rows.rs`). Every hosted run of that PR skipped
both demos jobs because `test (kernel)` was red, so the tour never ran
against it. `test (kernel)`'s red there is
`held-gained-located-and-the-named-mints-test-was-not-told`, which is
unrelated.

## Done when

The wall's stop is re-derived (either a re-pin of `wall3_pinned` with
`walls::CURVED_JOIN_STOPS` and `curved-demo-joins-build`'s row, or a
fix if `Floor` here is wrong), and the tour walk at 1e-12 is green.

## Closed

2026-12-20, by the SPLICE orchestrator, on hosted evidence: klein wall 3
is back on its pin (`wall3_pinned`, `GermFrameUnsupported { Cone, Nurbs }`)
at ε 1e-12, with no re-pin. The job `demos (tour walk at eps 1e-12)`,
which runs `walls::join_wall`'s "the wall MOVED" probe, is green with its
scene-walk step executed:

- run 50599795735, `boxfinish/two-doors` at `250019be83`, 2026-12-20 08:47Z
  (the earliest green found; every hosted run between PR 9446's merge and
  it skipped the job);
- run 50646401041 at `bdfc81641d`, a commit now on main, 2026-12-20 16:35Z.

Not bisected: the merge that took wall 3 off `SplineCrossingUnsettled
{ why: Floor }` is not named. PR 9591 (`oneround/conic-distance-walk`),
which reworked how a crossing near a span's end is placed, merged in
that window and is the likely one; this row does not rest on it.
