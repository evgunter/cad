---
id: an-edges-crossing-arm-bounds-the-whole-spline-wall-so-an-import-takes-twice-as-long
kind: issue
title: Reading how two walls meet bounds the whole spline wall's curvature, so a wall in 4 by 4 spans imports in twice the time
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 10968
---

Main got slower with PR 10661 (merged as `0a499276a4e`, 2026-12-24). Found by
the review of PR 10431 (LATHE), and bisected over main's first parents.

Release, CPU seconds of `import_step`, the solid 2 m tall with one wall of the
degrees and spans given; three runs of the first wall and one of the others:

| wall | the commit before | PR 10661 | PR 10836's head, `b387c249915` |
|---|---|---|---|
| rational (8, 8) in 4 by 4 spans | 15.2 to 18.1 | 30.8 to 31.9 | 30.5 to 31.7 |
| rational (5, 5) in 4 by 4 | 9.1 | 10.3 | 9.3 |
| rational (8, 8) in one | 0.97 | 2.1 | 2.0 |
| polynomial (8, 8) in 4 by 4 | 0.75 | 0.92 | 0.85 |

Only the first wall was bisected. The commit before it, `3b59efb60e9`, is
PR 10661's first parent.

## Where the time goes

Stacks taken every half second: before the PR every sample is in the volume,
and with it about half are in the new reading,
`WedgeWalk::contact_class` → `contact::contact_along` → `factor_margin` →
`curvature_arm::chart_arm_over` → `ChartArmCells::spans` →
`patch_bound::rational_cells`. An edge's crossing is decided at the wall's
curvature arm, and the arm bounds every cell of the chart, 256 to a rational
span cell, before it asks which of them lie near the edge.

The import asks twice. The first ask takes 16.4 s and the second 0.4 s, since
the cells of an uneven-weighted wall are held in a memo already.

**What PR 10836 (LATHE, `lathe/spline-repeats`) leaves: all of it.** It holds
the cells of the other charts too, so it saves a repeat, and this is the first
ask.

## What it asks

An arm read at an edge bounds the span cells that lie within the reach of it,
as the seams' windows do through `offset_meters::span_cell_cells`, or decides
the crossing first where a coarser bound is enough. Not tried. The arm's
looseness is another row's:
`work/embedsmooth/an-edges-chart-arm-is-bounded-over-whole-knot-spans-so-a-wide-or-polar-span-gives-none.md`.

`tables.sh cost <importer> ell,8,8,4,4` in `review-10431/` on
`lathe/review-10431` takes the first row again.

## Done when

The first wall imports in the time it took before PR 10661, with the same
classes read.

## Outcome (2026-12-25, PR 10968)

An edge's crossing is decided on one cell per span cell of a rational wall
first, and the finest cells are bounded only where that reads no crossing.
The first wall imports in 19.4 to 22.5 s, where main took 38.3 to 44.9 and the
commit before PR 10661 took 20.9 to 26.2, all on one box. Over the importer's
fixtures every class is the one main reads. Bounding only the cells near the
edge would have saved nothing: from the edge's middle, with half its length
as slack, every cell of these walls is within the reach.

What is left of the first ask is about 2.2 s, the forming of each span cell's
quotients, which is LATHE's code.
