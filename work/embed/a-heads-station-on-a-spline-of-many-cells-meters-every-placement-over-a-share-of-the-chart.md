---
id: a-heads-station-on-a-spline-of-many-cells-meters-every-placement-over-a-share-of-the-chart
kind: issue
title: A head's station on a spline of many cells costs 30 ms, since each placement in the trim meters its window over a share of the chart
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the review of PR 9999 (a dense net pays seconds a head), profiled in its fix pass. Nothing shipped asks it: heads and rests are read by the rest ask, which lands with PR 10220.

**The profile.** A flat degree-1 net of 200 rows, a face of four sides, one head from inside it at sine 1e-2, debug build, one 4-core box (nothing re-takes it):

| Part of the head | Readings | Time before | Time now |
|---|---|---|---|
| the search's seed (`NurbsSurface::project_seed`, every span again for each point) | 46 | 4.65 s | once, about 0.1 s |
| placing a station in the trim (`Trim::place`, `crates/topo/src/spline_trim.rs`) | 32 | 1.04 s | the same |
| the chart's Bézier cells and the trim, built for each station (`spline_chart_placement`, `crates/topo/src/spline_region.rs`) | 32 | 0.025 s | the same |
| the whole head, 79 cuts | | 5.9 s | 1.6 s |

The seeds are evaluated once for a head now (`Feet::seed`, `crates/topo/src/clearance/part_distance.rs`). **Keeping the cells and the trim with the face would save 25 ms of the 1.6 s**, so it was not built.

**What is left.** `Trim::read_window` meters a point over a window that is a fixed share of the domain (`WINDOW_SHARE`), and `window_arms` restricts every cell the window overlaps and takes its arms: 32 ms a station on 199 cells, against 1.2 ms on one cell.

**What would mend it.** Either a window for a head's station that is as small as its way out needs (a few bands along the chart), or the cells' arms kept with the trim and restricted only where the kept ones do not decide. Fewer stations is `embed/head-by-a-guess`'s, and it divides this cost too.

**A cost that is not this one.** The same review timed heads of 4 to 16 s on a sphere's and a cone's patch. Those counted here (eight on the sphere's) take about 1,070 cuts to a head of length zero: each starts off the face, so its first piece is halved toward the parameter 0 down to the least `f64`. An edge's head starts at a vertex that the two faces share, so the ask makes no such reading. The time is in clearing the stops, twice a cut at 1.5 ms.

## A rest pays it too, for each cell (2026-12-23)

`sweep::all`'s
`a_wall_against_itself_at_its_collapsed_side::a_loft_turning_past_a_full_turn_crosses_itself`
takes 1 s with the rest ask off. With it on, the row did not finish in 15
minutes, on `embed/rest-beside-a-spline-scratch` at `eea943a94a` (opt level
1), so PR 10176 does not settle it. All the time is in one rest of a cap's
edge beside a lofted wall. Every sampled stack reads `read_to_face` →
`region.station` → `spline_face_placement` → `Trim::read_window` →
`window_arms` → `nurbs_stretch_inf`, and one station there takes 0.24 to
2.3 s (11 timed, 0.8 s in the mean).

**Why so many.** `read_to_face` (`crates/topo/src/clearance/part_distance.rs`,
the `CellRegion::Undecided` arm) places a station for every cell across the
trim, to lower the distance's high end, and asks where the station lies
before it looks at how far off it is.

**Two ways to ask fewer, tried on that tree and not built:**
1. *Ask only where the station's distance is under the high end already
   held.* The answer is used for nothing else, so no verdict moves. The first
   dear rest goes from over two minutes to 1.4 s, and a later one still asks
   for every cell: its stations are not placed inside, so the high end never
   falls.
2. *And only where that distance is not past the band*, since a station past
   it refuses nothing. The row then takes 2.2 s and is green. **This one can
   move a verdict**: a lowered high end is also how `STALL_CUTS` sees that a
   cut paid, so a rest may stall sooner. One rest of the row did stall
   (`AtBand`, 8.1e-9 to 5.0e-8). Nobody has read whether it would have
   cleared.
