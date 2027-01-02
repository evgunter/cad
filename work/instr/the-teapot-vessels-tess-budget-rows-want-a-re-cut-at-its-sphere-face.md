---
id: the-teapot-vessels-tess-budget-rows-want-a-re-cut-at-its-sphere-face
kind: issue
title: teapot/teapotvessel's tess-budget rows want a re-cut: face 0 is a sphere where the baseline holds a NURBS face (pinned beside klein_loop in the nightly)
status: closed
opened: 2026-12-09
priority: P2
cost: E
closed: 2027-01-02
pr: 12497
---


Filed by GREEN (`green/main-reds-12-10`, 2026-12-10).

## Measured

The nightly's `k-lint (release-budget)` row: the tessellation-budget
gate (`tools/tess-lint` against
`docs/tess-budget-data/tess-budget-baseline.csv`) reports a second
finding beside the pinned klein_loop one, on nightlies 47993928472
(main `cc5202b3e4`), 48236222323 (`2acfd61461`) and 48479865826
(`4b00dc40d1`):

```
FINDING teapot/teapotvessel face 0: a different face: chart nurbs -> sphere — the per-face join is by ORDINAL, so this face and every face above it went uncompared
```

## Cause

The teapot vessel is a different body. On nightly 47612837657 (main
`bc14d9ff0d`, 2026-12-06) the sweep tessellates
`[teapot/teapotvessel] … 7 faces, 4416 triangles`; from 12-08 on,
`29 faces, 62862 triangles`. Between them SPLICE's joined teapot
merged (PR 8540, `splice/teapot-joined-pot`, 2026-12-06, with its
follow-up spelling the joined teapot as vessel, spout and handle), so
`teapotvessel` is now the joined pot and its face 0 a sphere. The
12-07 nightly's row died earlier (a tour wall panic) and read nothing.
The baseline's teapot rows describe the old vessel.

## Owed

Re-cut the baseline's `teapot/teapotvessel` rows (and read whether
`teapot/teapotlid`'s face 5, reported "a different face: chart
cylinder -> torus" without a FINDING, wants the same) by running
`scripts/tess_budget_sweep.sh <out.csv> --sizing-only` as the nightly
does, then drop this finding's pin from the
`tessellation-budget lint` step of `.github/workflows/nightly.yml`.
The pin goes red by itself once the finding is gone.

## Closed (2027-01-02, PR 12497)

Re-cut from a sweep of main `b5d6abb9d5`, and the pin is gone from the
nightly, whose step is a plain gate again.

**The cause above is corrected.** The baseline's rows were already the
joined pot's: they were re-cut on 2026-12-06 with PR 8540's branch, at 29
faces and 62862 triangles. What moved after is the order of the faces, so
that face 0 was a sphere from 12-08 and, since PR 11611 rewrote the scene,
is a spout wall again, another one. Read as a set, the 29 faces
are the same: every chart, every `nu` and `nv`, and the cell totals
(`grid_cells` 28016, `patch_cells` 18516, `opt_cells` 18244) agree, and the
joint cuts the spout's walls about 7e-5 further along `v`.

The re-cut also takes in 100 triangles (0.16%) that came with no change of
shape: 46 on each of two torus faces (432 to 478), and a few elsewhere.

`teapot/teapotlid` is not re-cut. Its two halves are one face each now,
which is its face 5's note, but its 1.06x is growth on an unchanged shape
(`work/tesslane/a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`).
