---
id: a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region
kind: issue
title: The chart region refuses two faces drawn on different branches of a closed chart, or on a wall whose loops wind, though their shared area is there to read
status: open
opened: 2026-12-25
priority: P1
cost: M
---


`chart_region.rs` reads a pair's shared area off two polygons in one chart, compared where they are drawn. It refuses two shapes of pair whose contact is there:

- **`SeamBranch`** (`seam_gate`): the pair's hull is over a period of a channel the chart closes in. The two may share an area or be truly apart.
- **`LoopWinds`** (`loop_uv_polygon`): a loop runs round the surface, so it is an open chain in the chart and bounds no region of it.

## What it reaches

`finish` refuses a true record of such a pair as `CensusUnsupported`, and the at-rest census leaves the two solids undecided. Both are pinned in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`.

Two everyday poses, for which this is P1 (verb breadth past the everyday shapes):

- **A ring at rest in its groove.** Of 432 poses of a ring torus in its matching cavity, 426 refuse every pair of walls that share an area.
- **A pad in the notch of a donut.** The donut is one full circle revolved, with a notch cut from it. A pad that stands in the notch shares nothing with the tube, and the pair refuses in 3 of 3 poses. It read `Empty`, rightly, before the gate asked a torus.

A torus's tube seam and a closed spline's do not move when the part is turned about its axis, so there the caller has no way round it.

What comparing the copies a period apart would win back, in the tables of
PR 11058's review (pairs of trims of one wall; each wall has more than 5,000
pairs that share an area). These read `PositiveArea`, rightly, where the pair
was compared as it was drawn, and refuse as `SeamBranch` since the gate asks
every kind:

| wall | right answers lost |
| --- | --- |
| sphere zone with a seam | 229 |
| torus, one belly wall | 221 |
| cone with a seam | 195 |
| ball with its poles | 20 |
| cone to its apex | 20 |

## What closing it takes

- For `SeamBranch`: read the one face against each copy of the other, moved by the whole periods at which their hulls meet. The pair shares an area where one copy does, and is `Empty` only where every copy is.
- For `LoopWinds`: the region between two winding loops over one period, cut at a chosen place, or the band's own reading.

## Read 2026-12-26 (nothing run)

Where the `SeamBranch` half would go, in `crates/topo/src/chart_region.rs`. The caller of `seam_gate` takes the pair's window (`pair_window`), certifies the lower arms over that window (`certified_arms`), gates, then builds two `ScaledFace`s and calls `shared_area`. The gate's own refusal is one loop at its end, a channel at a time, through `seam_span_over`.
So a shifted copy has to be made before the window is taken, not after the gate: the window and both arm readings are of the pair as drawn, and moving one face by a period changes them. The number of copies is per channel, and a torus closes in both.
`seam_gate` also answers the `LoopSides` that `ScaledFace::build` needs, which depends on the surface alone and not on the drawing, so it can be read once for all copies.
