---
id: the-seams-chart-arm-builds-every-cell-of-the-chart-per-read
kind: issue
title: The seam's chart arm builds every cell of a spline chart, uncached, for each spline face of each seam it reads: about 0.85 s a read in debug on lily's walls
status: closed
opened: 2026-10-27
closed: 2026-12-24
priority: P1
branch: lathe/spline-repeats
pr: 10836
cost: M
---


Filed by the SPLICE lane that gave the result's seam a spline reading
(`the-results-seam-between-two-spline-walls-is-read-by-no-dihedral`), on
its review (PR 5868, both reviewers).

## What

`offset_meters::chart_arm` (through `NurbsLane::chart_arm`, which
`geom_brep::classify_seam` calls once per spline face of a seam) builds
every cell of the chart at `RATIONAL_CERT_SPLITS` per span
(`patch_cells_refined` or `patch_cells_across_creases`), then keeps the
cells within the reach. Nothing is cached: `describe_edges` reads it again
for every face of every seam, and a chart shared by several seams is
re-celled each time.

Measured (debug, the sweep row
`a_sheath_grafted_on_its_blade::a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim`):
four reads on the row's rational loft walls (15 control points each) took
0.80 to 0.92 s apiece, about 3.4 s of the row's 100 s.

A second reach (PR 10489): a merge restates the edges the merged face
keeps by the same `describe_edges`. On a wall of 18 by 3 control points
with six kept edges (`merge_faces::spline_rows::cut_wall`) that merge takes
16 to 18 s (debug), and everything else in the row under half a second. Two
of three stack samples stood in this arm, the third in
`ssi::certify::nurbs_limbs`.

## The likely shape

Cell only the spans whose control hull comes within the reach of the
point (a span's surface lies in its active control points' hull), or
cache a chart's cells beside its key for the length of one describe pass.

Moved from SPLICE to SPLICESEAM on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICESEAM to SPLICE on 2026-11-02, by `git mv`, when SPLICESEAM merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## Closed (2026-12-24, LATHE)

Raised to P1: a Boolean on a spline wall is slow, and this is part of why.
`chart_arm` reads its cells through the memo that the span cells already
had (`offset_meters::chart_arm_cells`), keyed by the chart's numbers and
the cut, so a chart is bounded once a thread however many of its vertices
and seams are read. The memo is held to a weight of cells and not to a
count of charts, since one rational span cell is 256 of them.
`a_charts_arm_is_asked_often_and_its_cells_bounded_once` counts it.
