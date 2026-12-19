---
id: the-trimmed-lanes-area-rule-reads-a-long-rational-chart-for-a-minute
kind: issue
title: The trimmed lane's area rule spends about a minute on one face of a 22-span rational chart before its first round
status: open
opened: 2026-12-15
priority: P2
cost: M
---


Filed by `quad/rational-along-v` (the row
`a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane`).

## What

The trimmed lane takes a face's area once, at the entering round
(`props::quad::trimmed`, `trimmed_rounds`, the `area_at_first` block),
by `chord_polygon_area`: per sub-chord, a column of
`CHORD_AREA_CELLS` (64) cells plus the chart's `v` knots, each cell one
point read of `|S_u×S_v|` and one block hull. On a rational chart each
point read is a certified de Boor evaluation of six grids
(`Quotient::area_column`).

Lily wall 8's lofted blade walls are bidegree (3, 2) with 22 spans along
the loft. Measured on this box in release (a timing probe, reverted),
one face: the chart and its blocks 0.4 s, round 0's flux 0.9 s, the area
65 s (141 s before `Quotient::area_column` took the `u` collapse once
per column instead of once per point; 530 s with the chart transposed,
22 spans down each column). So the face's first reading costs a minute,
almost all of it the area, whose width (8.9e-2 on an area of about 1.7)
is a fixed-resolution gauge, not the meter. The union's result gate pays
it per such face, and the tour's mass properties pay it again.

## Fix

Not designed. Candidates: read the column's `g` from a per-column
polynomial in `v` instead of per-point de Boor; or let the area's
resolution follow the gate's need rather than the fixed 64×64 cells
per chord. The time is reached only by long rational charts on the
default-ε tour walk (nightly), so nothing per-PR waits on it.

