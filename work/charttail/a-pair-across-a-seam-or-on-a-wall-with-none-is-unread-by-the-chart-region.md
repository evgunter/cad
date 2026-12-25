---
id: a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region
kind: issue
title: The chart region refuses two faces drawn on different branches of a closed chart, or on a wall whose loops wind, though their shared area is there to read
status: open
opened: 2026-12-25
priority: P2
cost: M
---


`chart_region.rs` reads a pair's shared area off two polygons in one chart, compared where they are drawn. It refuses two shapes of pair whose contact is there:

- **`SeamBranch`** (`seam_gate`): the pair's hull is over a period of a channel the chart closes in. The two may share an area (a ring's walls in its cavity) or be truly apart.
- **`LoopWinds`** (`loop_uv_polygon`): a loop runs round the surface, so it is an open chain in the chart and bounds no region of it.

## What it reaches

`finish` refuses a true record of such a pair as `CensusUnsupported`, and the at-rest census leaves the two solids undecided. Both are pinned in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`.

## What closing it takes

- For `SeamBranch`: read the one face against each copy of the other, moved by the whole periods at which their hulls meet. The pair shares an area where one copy does, and is `Empty` only where every copy is.
- For `LoopWinds`: the region between two winding loops over one period, cut at a chosen place, or the band's own reading.
