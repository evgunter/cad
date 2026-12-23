---
id: the-klein-loops-tess-budget-rows-want-a-re-cut-at-their-sub-arc-walls
kind: issue
title: klein/klein_loop's tess-budget rows want a re-cut: face 2 is half the wall it was since PR 7478 cut the loop's walls at their sub-arc joints (nu 44 -> 22)
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-15
---


Filed by GREEN (lane `green-p1-batch-a`) from
`work/green/main-red-the-klein-loops-tess-budget-face-2-moved-with-its-sub-arc-walls`.

## Measured

The nightly's `k-lint (release-budget)` row: the tessellation-budget gate
(`tools/tess-lint` against `docs/tess-budget-data/tess-budget-baseline.csv`)
fails on one finding, the same on every nightly since the merge (latest:
run 47043173611, job 144037450107, on main `4587b50c94`):

```
FINDING klein/klein_loop face 2: a different face: nu 44.0 -> 22.0 — the per-face join is by ORDINAL, so this face and every face above it went uncompared
tess-lint: GATE FAILED — 1 finding(s).
```

## Cause

PR 7478 (`lathe/skin-sub-arc-walls`, merged 2026-11-25) cuts the Klein
loop's swept walls at their sub-arc joints, so face 2 is half the wall it
was. Not bisected.

## Held by

`.github/workflows/nightly.yml`'s tess-budget lint step passes as pinned
(a warning) only while this finding is the gate's only one. Any other
finding is a plain red, and a gate that passes is red too: it means the
re-cut landed and the step goes back to a plain gate.

## Done when

tess-lint's recourse 4 is read: it is established that the wall is
genuinely split, a geometry change and not a renumbering. Then
`klein/klein_loop`'s rows in the baseline are re-cut with that reason in
the commit, and the nightly step goes back to a plain gate.
