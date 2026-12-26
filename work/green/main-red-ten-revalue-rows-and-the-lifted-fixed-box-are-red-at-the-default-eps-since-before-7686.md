---
id: main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686
kind: issue
title: Main red at the default eps: ten revalue_corpus rows and m10_p_lift's fixed-box row, red since before PR 7686 and seen by no nightly
status: closed
opened: 2026-12-05
priority: P1
cost: M
closed: 2026-12-06
refs: [a-sym-posed-reading-carries-a-value-its-node-does-not-compute, main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411]
---


## Measured

By BOXFINISH's retry-rows lane, 2026-12-05, CI's profile, `editor-core`
with the slow set. Red at `39e0a47f54` (PR 7832's merge, 2026-11-28),
at `4dd7fb8f45` (PR 7686's merge) and on main `b3dc7dfb03`; so PR 7686
is not the cause, and the last green commit is not known. The nightly
cannot show them
(`the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`).

- `revalue_corpus`, ten rows (`revalue_loft_prism` passed then, as a red
  pinned at its stop; it fails since, see the end of this row):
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

## Bisected so far (2026-12-06, BOXFINISH's bisect lane): red before PR 7678

Two builds, CI's profile, the slow set. The rows are red at PR 7678's
merge `9d9de17f0a` AND at its first parent `632ec4483d` (2026-11-24),
with the same drifted counts at both and at `f767b3f1e9` (after
`39e0a47f54`): so the turn is older than `632ec4483d`, PR 7678's merge
changed no `crates/*/src` and did not make them green at the default
eps on main, and no merge in `9d9de17f0a..39e0a47f54` moves them.

| row | drifted at `632ec4483d` = `9d9de17f0a` = `f767b3f1e9` | at `128db74224` |
|---|---|---|
| `a_chart_on_a_cap_tilted_at_zero` | 50 | 52 |
| `boss_union` | 244 | 250 |
| `boss_union_apart_to_its_parting` | 228 | 234 |
| `cut_cylinder` | 285 | 310 |
| `declared_tangency` | 172 | 174 |
| `die_chamfer` | 322 | 446 |
| `heat_sink_fins` (its pinned stop) | 1120 | 1120 |
| `measured_web` | 39 | 41 |
| `plate_param` | 662 | 678 |
| `plate_param_apart_to_its_parting` | 466 | 478 |
| `m10_p_lift` fixed box (margins moved) | 662 | 678 |

- `m10_p_lift`'s fixed-box count equals `plate_param`'s drifted count at
  every build: one cause for both is inferred, not established.
- The laundered sets at `9d9de17f0a` are `carrier_on_surface_1/2` and
  `witness_on_surface_1/2`, with row extras (`cut_cylinder`:
  `curve_carrier_clear`, `curve_face_pose_*`,
  `rechart_boundary_residual`; `declared_tangency`: `tangent_*`;
  `plate_param`: `bool_point_in_solid_plane`).
- Later moves on rows already red: `within_band_plane_offset` joins the
  laundered sets at PR 7923 or PR 8040, and every count grows a little
  by `128db74224`.

Not established: the turning merge; whether PR 7678's branch head was
green. The lane goes on (PR 7678's branch head, then back along first
parents to a green and a bisect, eight builds at most); its result is
appended here.

## Bisected (2026-12-06, BOXFINISH's bisect lane): PR 7411, and this row is a third filing

Seven more builds, CI's profile, the slow set, first-parent merges that
touch `src` or `editor-core`'s tests in `632ec4483d..88c7064bd9` (75).

| # | commit | PR | `plate_param` | `m10_p_lift` fixed box | other revalue rows |
|---|---|---|---|---|---|
| 1 | `632ec4483d` | (first parent of 7678) | 662 | 662 | red (`boss_union` 244, `cut_cylinder` 285) |
| 38 | `032c2f9f5e` | 7509 | 662 | 662 | red (`boss_union` 228, `cut_cylinder` 260) |
| 57 | `739ffae37c` | 7431 | 702 | 702 | red (`cut_cylinder` 264, `plate_apart` 506) |
| 66 | `ab476653ff` | 7517 | 702 | 702 | red, as #70 |
| 70 | `3547fe5764` | 7411 | 702 | 702 | red: chart 50, `boss_union` 228, `boss_apart` 228, `cut_cylinder` 264, `declared_tangency` 172, `die_chamfer` 322, `heat_sink_fins` 1120 (its stop), `measured_web` 39, `plate_apart` 506 |
| 71 | `1883da3554` | 7437 | green | green | all green |
| 76 | `88c7064bd9` | 7540 | green | green | all green |

- **The turn is PR 7411** (`germ/plane-pose-far-frame`, merged
  2026-11-23): all eleven rows are green at its first-parent neighbour
  and red at it. PR 7678's branch head `645815bbd0` is red with the same
  counts.
- **One cause through two rows, measured:** `plate_param`'s drifted
  count and the fixed box's moved-margin count are equal at every build
  (702, 702, 702, 662, 662, 662, and 678 at `128db74224`) and turn
  together. That the mechanism is shared is inferred.
- **Later moves on rows already red, not bisected:** between PR 7431
  and PR 7509 `plate_param` and the fixed box go 702 to 662 and
  `plate_apart` 506 to 466 (`plate_param`'s laundered set drops
  `point_in_loop_plane` and `point_in_loop_query`); after PR 7509
  `boss_union` goes 228 to 244 and `cut_cylinder` 260 to 285 (it gains
  `curve_face_pose_belly_graze`); `within_band_plane_offset` joins at
  PR 7923 or PR 8040. Each is a count moving under the one failing
  assertion (`found.drifted == 0`), so none is bisected: what is left
  red once the cause below is fixed is its own red.

## Closed (2026-12-06): held by SYM's row, as GREEN's U19 decided

This is the red of
`main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411`,
which GREEN closed on 2026-11-23 (PR 7678) **with the rows left red**:
the cause is `Sym`'s posed readings (`difference_dot`, `harmonic_belly`)
carrying a value their node does not compute, and the fix is a
node-shape choice on SYM's slate,
`work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`
(open, P1, `design: true`). That row holds these eleven rows; the table
above and the `m10_p_lift` reading are copied to it. BOXFINISH filed
this row not knowing that: the closed row's title names the cause and
its close says the rows stay red, but nothing a lane reads when a row
goes red (the test, its failure text, the nightly) says a row holds it,
and the nightly cannot show these at all
(`the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`).
It is the third filing of the one red (11-23, 11-24, 12-05), and this
one cost a nine-build bisect.

Signed: (BOXFINISH orchestrator)

## `revalue_loft_prism` is not green (2026-12-26, ATTEMPTS)

It passed above because it is a `pinned_red::row`: it is pinned to stop on
"compared under another move than its pin", in step. On main at `e5036646f6d`
it fails at the default ε: the two builds now compare under `Move::Apart`, and
the row stops on six `topo::CensusRead::EdgesParallel` turns that it does not
owe. The open row that holds it is
`main-red-two-revalue-rows-count-other-steps-since-10657s-pins`.
