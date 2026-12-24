---
id: a-heads-station-on-a-spline-of-many-cells-meters-every-placement-over-a-share-of-the-chart
kind: issue
title: A head's station on a spline of many cells costs 30 ms, since each placement in the trim meters its window over a share of the chart
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the review of PR 9999 (a dense net pays seconds a head), profiled in its fix pass. Nothing shipped asks it: heads are read by the rest ask, which is not wired.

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

## A head's side is read in the chart (2026-12-24)

`Feet::off_face` asked which side of the trim a foot is on by the same point
door, at each doubling along the edge. On the loft above one head took 176 s,
and on the pinned square lofted 6.0 radians round, a valid body, over 400 s.
Two things made it so, and both are mended on
`embed/a-heads-side-is-asked-once`:
- the foot of an edge at a side that is a point was never found, so none of
  the feet along the edge had a side;
- the side of a spline's station was read by its point in space. It is a chart
  point, and is placed as one: 0.3 ms in place of 3 s there.

The side is also asked only where the caller's answer hangs on it. The loft
takes 4.8 s and the pinned square 0.5 s with the rest ask on.

The first table's cost is what is left: a placement in the chart still meters
a window over a share of it.
