---
id: main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728
kind: issue
title: Main red: review_4781's r1 and r2 touch rows refuse at 1e-12 as limb 2's KernelLimit on a cylinder since PR 5728
status: open
opened: 2026-10-28
priority: P2
cost: M
---


Found by GREEN's full-suite pins lane (`green/full-suite-pins`,
2026-10-28) in nightly run 40637814390 (main `a1cfd1cfdb`), job `full
suite (every eps row, slow set included)`; re-run on main `91c83c38`.
Red at `CAD_TOLERANCE_EPS=1e-12` only.

## What

Both rows stop on the same refusal:

- `sweep` `review_4781_r1_probes::review_4781_touch_pairs_every_op`
  (`crates/sweep/tests/review_4781_r1_probes.rs`, the fixture's `unwrap`);
- `sweep` `review_4781_r2_probes::r2_every_same_side_touch_pose_answers_as_a_touch`
  (`crates/sweep/tests/review_4781_r2_probes.rs`, the same).

```
Op { source: Certification { error: AnalyticRung3(KernelLimit {
  operand: Cylinder, bound: 3.667082637548463e-12,
  margin: MarginDiag(Value(3.667082637548463e-12, None, ZeroWord(0))),
  width: 4.320099833421409e-12, extent: 2236.067977499794 }) } }
```

A cylinder fixture at extent 2236 cannot get its certified distance
bound under ε = 1e-12: the class of
`main-red-five-slow-rows-refuse-at-limb-2s-kernel-limit-since-5728`.

## Old values

The night before (run 40455870959, main `fb476030a9`) both rows were
already red at 1e-12, further on and differently:

- r1: `box on seam, tall box s=1e3 … Union: REFUSED PointInFaceRefused
  { operand: A, face: FaceKey(3v1), refusal: RayExhausted }` (PR 5664,
  `work/charttail/main-red-ringed-curved-doors-reds-four-sweep-rows`);
- r2: `pc corner +y ×1e3, A ∪ B: 3′ on its records: Err([CensusEscalated
  { … predicate: Some("curve_pair_pose_offset") } …])` (PR 5162,
  `work/cpair/a-same-side-touch-pose-escalates-the-curve-pair-extreme-at-1e-12`).

So the kernel limit now stops each row at a fixture build, before the
reds those rows own.

## Merge

Two-point check, `sweep`'s `all` binary built at each side, both rows
run at 1e-12: at `97ce6f95` (the first parent of PR 5728's merge) both
stop on their old messages above; at `b8974faa` (the merge of PR 5728,
`offset/limb2-for-every-carrier`) both stop on the `KernelLimit` above.
So the move is PR 5728's.

## Pinned

Each row is pinned whole at 1e-12 with
`test_utils::kernel_limit::pinned_row`, as PR 5935 pinned its five. The
pins go red the day the rows build past the fixture; closing this row
removes them, and the charttail and cpair reds behind them are then
measured again.

## What closing it takes

The question of the five-row row: whether limb 2's bound on a cylinder
at extent 2236 is an accepted kernel limit at 1e-12 (then these rows
take a typed refusal at that ε, or a smaller fixture) or a regression.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --profile
ci --ignore-default-filter -E 'test(/^review_4781_r[12]_probes::/)'`.

Un-pinning owes a re-measure: each pin stops its row at main's first stop, so whatever runs after it in the row is unmeasured. Known behind it: r1's `RayExhausted` (once this row is un-pinned, decide whether that refusal is right: a refused point-in-face on a box against a seam is suspect; handed over when CHARTTAIL closed `main-red-ringed-curved-doors-reds-four-sweep-rows`, 2026-11-20) and r2's `curve_pair_pose_offset` escalation (`cpair/a-same-side-touch-pose-escalates-the-curve-pair-extreme-at-1e-12`).

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

**Rescaled (2026-11-09, `onecopy/main-reds-stations`).** The ×1e3 fixtures reached 5 km, past the session box (`[tolerance.units]`: no coordinate past 1 km), and the finished-body gate now refuses them `OutsideSessionBox`. `r2_every_same_side_touch_pose_answers_as_a_touch` runs at ×1.5e2, where its farthest fixture, `cc unequal`'s B cylinder rim at about 5.1 units, stays inside. Its large-scale skip is gone: every corner builds at the default ε and at 1e-6. At ε = 1e-12 it still stops on limb 2's kernel limit, on `cc unequal` at extent 670.8 with bound 1.33e-12, and its pin says so.

## Evidence: the pin's values moved with the far scale (ONEHOME, 2026-11-10)

`onehome/session-box-fixtures` moves `review_4781_touch_pairs_every_op`'s far scale from ×1e3 to each pair's 900 m reach, which is inside the 1 km session box. At ε = 1e-12 the row still stops on limb 2's kernel limit, now on a cylinder of extent 670.82 at bound 1.334e-12 (it was extent 2236.07 at 3.667e-12), and its pin names those values. The subject is unchanged. (ONEHOME session-box-fixtures lane)

- 2026-12-14 (PR 9150, `conic/polynomial`): since the polynomial along a
  conic charges each conic form's coefficients their own chains, the r1
  row `review_4781_r1_probes::review_4781_touch_pairs_every_op` answers
  at ε 1e-12 and its own checks hold; its pin is gone.

## 2026-12-15: the r2 row's stop moved (HELDRECORDS PR 9314)

PR 9314 levers a face pair's second order at how far both faces run off
the locus (`geom_brep::shared_run`). At ε = 1e-12, `cc unequal` ×1.5e2
`A ∪ B` now stops at `CurvedPierceUnsupported { operand: B, face:
FaceKey(3v1), edge: EdgeKey(1v1), .. }`, earlier than limb 2's
`KernelLimit` on the same edge 1v1. The row's pin
(`review_4781_r2_probes::r2_every_same_side_touch_pose_answers_as_a_touch`)
names the new stop. It is still a refusal on the same pose at the same ε:
refused → refused. The r1 row's stop did not move.
