---
id: a-heads-station-on-a-spline-of-many-cells-meters-every-placement-over-a-share-of-the-chart
kind: issue
title: A head's station on a spline of many cells costs 30 ms, since each placement in the trim meters its window over a share of the chart
status: closed
opened: 2026-12-23
closed: 2026-12-24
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

**Built: the door is asked only of a station not past the band**
(`embed/a-station-only-where-it-pays`). A station past the band cannot
refuse the part, and the low end is not read from stations, so nothing is
lost by passing it over. A cut that passes one over is idle, as any other
(`STALL_CUTS`). The row takes 2.1 to 2.6 s with it, and 13 to 15 s where
cells are also cut across the side longer in space, which without it takes
173 s. What is left there is the stations within the band that no door
places inside, about 0.6 s each.

Read with it and with every station asked, verdict by verdict: the tour's
14,836 rests and 84 bodies, and the rests of the curved pair, the needle's
fillet, the L plate and the near-right-angle drums. None differs. Two of the
loft's own rests do not clear either way; its body crosses itself.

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

## Closed: a station reads the cells beside it (2026-12-24)

`Trim::window_side` (`crates/topo/src/spline_trim.rs`) tries a query's windows
from the narrowest up and takes the first whose way out is past the band, which
is all that a window has to be. The widest one was tried first before, and
nearly always taken. The gap of two loops still takes the widest of the same
windows (`Trim::meter_about`, `crates/topo/src/spline_trim/loops.rs`), since the
window's way out caps the gap that it can show.

A narrow window often ends at a knot but for rounding. The part of the next cell
that it then cuts an ulp wide is read over a thousandth of the window
(`Rect::held_wide`): its own control points' differences are rounding.

On the flat net of 200 rows (opt level 1, one 4-core box):

| | before | now |
|---|---|---|
| one station in the chart | 2.2 ms | 0.3 ms |
| cells read by a head's stations, from inside | 52 | 4 |

A head there places two stations now, so all of it takes 0.1 s with either. What
is left of a station is the chart's cells and the trim, built for each. On the
tour (2,320 stations, 2,318 of them on the teapot's vessel) every station is
placed alike by both orders, in 0.39 s and 0.70 s.

**No body of the tour paid this row's price**: the lily, whose nets have 22
cells, places two stations, 0.8 ms each before. The stations that two faces' distance
places in space are another matter:
`a-bracket-against-the-band-places-stations-far-past-it-by-their-points-in-space`.
