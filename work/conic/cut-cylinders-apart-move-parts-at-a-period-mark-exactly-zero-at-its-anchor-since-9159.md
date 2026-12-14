---
id: cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159
kind: issue
title: cut_cylinder's apart move parts at a period mark read exactly zero at the nominal since PR 9159 anchored the arc-held ellipse
status: open
opened: 2026-12-14
priority: P1
cost: M
---


Filed by PICKUP (PR 9309) while re-pinning `crates/editor-core/tests/revalue_corpus.rs`.

## What

`revalue_corpus::revalue_cut_cylinder` was pinned `Apart`. On main, the
apart move now parts the two builds, so `compare` falls back to the in-step
move and the row reds "compared under another move than its pin".

**The merge.** A first-parent bisect on hosted `probe.yml`, running that row
alone, names merge 539 `93632ed84`: **PR 9159** (`conic/anchor`, "an
arc-held ellipse's parameter is zero at its anchor at any phase; the
cylinder's section is held on its arc"). Merge 538 is green.

**Where it parts.** A probe at merge 539 printed the decisions around the
first difference:

| # | p0 | p1 |
|---|---|---|
| 970 | `period_near_mark` 5.261972067945381 (+) | `period_near_mark` 5.261972082760513 (+) |
| **971** | **`period_near_mark` 0.0 (Zero)** | **`period_near_mark` 4.440892098500626e-16 (+)** |
| 972 | `period_run_behind` π (+) | `period_near_mark` −2π (−) |

Decision 971's margin is exactly zero at the nominal and one rounding off it
once the variables move apart. So the zero is not a theorem the build
carries. It comes from the anchor's parameter landing exactly on a
period's mark, and the move breaks the tie by rounding. 970 decisions are in
step before it. It is the class of `plate_param`'s `point_in_loop_arm`
parting
(`work/inlane/under-the-guided-lift-plate-params-apart-move-parts-at-a-point-exactly-on-its-loop.md`)
and of
`work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`
(two `period_near_mark` margins of exactly 0 against 8.9e-16).

## How it is held

The row is re-pinned `InStep`, and a new row,
`revalue_cut_cylinder_apart_to_its_parting`, holds the apart move up to
this parting and names this item.
`holds_until_parting` now admits the one flip at the last decision in step
under any predicate. Here the flip is `period_near_mark` and the parting
predicate is `period_run_behind`.

## Owed

Whether the period mark should be decided on an exact zero the anchor
puts there. If the anchor makes the coincidence by construction, the
comparison should know it as a theorem. Once it does, the apart move
holds the whole document again: the row goes back to `Apart`, and the
apart-to-parting row is retired.
