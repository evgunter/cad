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

## What closing it takes

- For `SeamBranch`: read the one face against each copy of the other, moved by the whole periods at which their hulls meet. The pair shares an area where one copy does, and is `Empty` only where every copy is.
- For `LoopWinds`: the region between two winding loops over one period, cut at a chosen place, or the band's own reading.
