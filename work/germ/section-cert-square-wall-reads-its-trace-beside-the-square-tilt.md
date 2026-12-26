---
id: section-cert-square-wall-reads-its-trace-beside-the-square-tilt
kind: issue
title: section_cert's square-wall arm reads its trace and fold drift beside the square tilt one term at a time
status: open
opened: 2026-10-11
priority: P2
cost: M
---


## What

`topo::boolean::section_cert`'s `square_pose`
(`crates/topo/src/boolean/section_cert.rs:1325`) decides the wall's
axis square to the torus axis on `a·d` levered from the pivot
(`section_torus_square_wall_tilt`), then reads the wall's trace `(e, z0)`
at the pivot as if the axis stood exactly square. The turn that squares
it moves the wall by up to `|a·d|·(|centre − pivot| + radius)`, half the
band, anywhere the section can matter. `torus_square_cylinder` and
`square_folds` (`:1427`, `:1485`) then decide their rows on `(e, z0)`
alone: the top and bottom reach, the tube rows, the fold half, and the
served Zero of `section_torus_square_wall_fold_drift` (`:1516`), whose
drift carries the trace's rounding `slop` but not the turn's
displacement. A fold whose shallow angle stays inside the band for the
rounding can move `turn / sin θ` along the tube circles.

Found by the sweep of `section-cert-axis-pose-decides-tilt-and-offset-one-at-a-time`
(branch `cleave/section-cert-axis-pose`), which fixed the same shape in
`axis_pose`. There the measurement found no wrong verdict at the default
K: each definite row stands `K` bands past its flip, the residue under
one and a half. The same is likely here, which makes this a claim-level
P3.

## The shape of a fix

Read each row across the reach beside the turn's swing (`signs_across`
and `geom_brep::intersect::decide_across`, which `axis_pose` now uses), and add the swing to the
fold drift's numerator beside `slop`. The square-wall search
(`section_cert/square_search.rs`) measures what moves.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: the trace read as if the decided-square axis stood exactly square: margins decided one at a time, or one verdict read off two decisions: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEROOT (`work/honeroot/`) by `git mv`, id and body unchanged: whose charter is the boolean's root doors and sector readers and their margins. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

2026-10-31 (SPLICE's W5 lane, evidence only): one red of
`section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
at ε 1e-12 on `splice/w5-loop-free-sweep`. The harness logged its seed
(`fuzz::start`, and the assertion message), but the run's output was
filtered before the seed was kept, so it is lost; nine re-runs at 1e-12
were green. That branch changes no torus or cylinder
reading (the shared chart recursion gains a duty; its seeding and
accounting duties are unchanged), so the mismatch is this fuzzer's,
possibly this row's drift.

## 2026-11-01 (SPLITDOOR, `splitdoor/prism-tilt-reach`)

The seed was kept this time. At 1e-12, `CAD_FUZZ_SEED=0xa41aea6672750390` makes `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` disagree, at the "R-tan at Degeneracy … Tangent" case. It reproduces on main too (the SPLITDOOR review of PR 6212), so it is not that PR's.

## 2026-11-02 (SPLITDOOR, `splitdoor/cone-apex-vertex-pairs` dual review)

A second seed reds the same row at 1e-12:
`CAD_FUZZ_SEED=0xfce84d8f8954f2a6` makes
`section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
fail. The DUAL review of PR 6345 found it, and it reproduces on main
too, so it is not that PR's.

— SPLITDOOR

## 2026-11-09 (ONECOPY, `onecopy/ladder-climb-4` review)

A third seed reds the same row at 1e-12, also at the "R-tan at
Degeneracy … Tangent" case:

```
CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x1c7507972bf69fb0 CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p topo --ignore-default-filter \
  -E 'test(=boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section)'
```

The mismatch is "a pipe along the core's tangent": R 1.1570758887513275,
r 0.24101554485542587, (e, z0, rc) (-1.1570758887542922,
7.36691317364093e-13, 0.24101554528739833), tilt 7.927449870873391e-15,
read `R-tan at Degeneracy { tangent: 4.289158410009468e-10, top:
4.3122955206698066e-10 }: Tangent("ct_critical_gap")`. The review of
PR 6598 found it, and it reproduces on that PR's base, so it is not that
PR's.

— ONECOPY

Moved from HONEROOT to GERM on 2026-11-20, by `git mv`, when HONEROOT merged into GERM: HONEROOT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.
- 2026-11-23 (WALKS orchestrator) — another failing seed, at the default eps: `CAD_FUZZ_SEED=0x6d118be822e7ed84` fails `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` on both PR 7495's head and its merge base origin/main ba685969 (PR 7495's reviewer); hosted CI on 7495 drew it.
- 2026-11-23 (WALKS orchestrator) — a third failing seed: `CAD_FUZZ_SEED=0xafe93a1005a69c0c` (torus tangent degeneracy), reported by the WALKS surface-slot lane on PR 7495's branch, outside its diff.

## Evidence (germ/co-surface-table, 2026-11-23)

`topo`'s `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` is red on `origin/main` at seed `0x52e3da8fbe22079e` (re-run on a main worktree, 2026-11-23, from PR 7431's review).

## 2026-12-23 (SECTARMS): the seeds above are the torus gap's, and the row stays open

The mismatches this row collects at "a pipe along the core's tangent" were
`ct_critical_gap` left undecided by the sweep's rounding charge, which is
gone (`germ/the-square-wall-arm-reads-a-tangent-past-the-reach-its-row-allows-at-1e-12`).
The six seeds recorded above pass at ε 1e-12, and the last three at 1e-9.
They are no evidence for the claim above: `square_pose` still reads the
trace as if the axis stood exactly square, and that is unchanged.

## 2026-12-25 (SCALAR, PR 10970's slow set)

A third seed reds the row, at 1e-9: `CAD_FUZZ_SEED=0x02adfcfe0b33678e`, four
mismatches on two pipes along the core's tangent at tilt 0. Each spends its
16,384 `gap_cells` ("cells of the torus's turn"). In two of them the swapped
order prints the same refusal as the straight one and is still counted as a
disagreement. The PR touches no torus reading; the seed was not run on main.

A fourth seed, at 1e-9: `CAD_FUZZ_SEED=0x63bfdb9fe3e97886`, six mismatches,
the same six on main (`4ba46f61e5c`) and at PR 10940's head. Not looked into.
