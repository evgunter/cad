---
id: main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686
kind: issue
title: Main red at the default eps: ten revalue_corpus rows and m10_p_lift's fixed-box row, red since before PR 7686 and seen by no nightly
status: open
opened: 2026-12-05
priority: P1
cost: M
---


## Measured

By BOXFINISH's retry-rows lane, 2026-12-05, CI's profile, `editor-core`
with the slow set. Red at `39e0a47f54` (PR 7832's merge, 2026-11-28),
at `4dd7fb8f45` (PR 7686's merge) and on main `b3dc7dfb03`; so PR 7686
is not the cause, and the last green commit is not known. The nightly
cannot show them
(`the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`).

- `revalue_corpus`, ten rows (`revalue_loft_prism` is green):
  `a_chart_on_a_cap_tilted_at_zero`, `boss_union`,
  `boss_union_apart_to_its_parting`, `cut_cylinder`,
  `declared_tangency`, `die_chamfer`, `heat_sink_fins`, `measured_web`,
  `plate_param`, `plate_param_apart_to_its_parting`. First line, nine of
  them (`revalue_corpus.rs` near 394 or 513): "a decision's DAG
  re-valued at p0 is not the p0 build's own bits — revalue no longer
  computes an op as Sym builds it", with `laundered` naming
  `carrier_on_surface_1/2`, `within_band_plane_offset`,
  `witness_on_surface_1/2` (`cut_cylinder`'s set starts with a
  `bool_ruled…` predicate). `heat_sink_fins` first fails its pinned
  stop under the apart move (`left: Some(InStep) right: Some(Apart)`).
  `a_chart_on_a_cap_tilted_at_zero`: `Found { compared: 2312, moved:
  1478, drifted: 52, opaque: 53, … }`.
- `m10_p_lift::at_sym_a_fixed_box_is_the_build` (near line 601): "a
  margin of the held run moved with a parameter symbol: a Fixed axis
  bound one".

## Related rows, read and not the same

- `main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411`
  (closed 2026-11-23 by PR 7678) held the same laundered predicates at
  an earlier date, so the window to bisect starts at PR 7678's merge
  (`9d9de17f0a6`).
- `work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`
  (open) says why revalue drifts on a plane offset; whether it is this
  red's cause is not established.
- `work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`
  is `boss_union` at 1e-6 and 1e-12, another failure.

Not bisected. BOXFINISH has a lane bisecting both this row and
`main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686`
(its log, 2026-12-05); the cause merges are appended here when it
reports.

Signed: (BOXFINISH orchestrator)
