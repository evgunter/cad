---
id: a-plane-corners-side-read-through-a-vertex-records-no-stop-at-it
kind: issue
title: A plane corner's side read through a vertex keeps R's parameters past it and records no stop, so a run ending there may refuse it by the chart's rounding
status: open
opened: 2026-12-05
priority: P3
---


## Finding

Found by the sweep of `embedchart/curve-ulp-past-v` (2026-12-05), which
records a stop at the vertex for a curve read alone through a corner
where its columns end at the vertex's own chart reading
(`Graph::stops`, `graph_read`). `present_plane_corner` in
`crates/topo/src/injective.rs` builds its side's parameters over `R`'s
affine range (`Along::over(.., || segment_params(ta, tb, x))`) with no
stop at the corner's vertex, so where `R` was widened to the vertex,
its parameters can run past the vertex's by the rounding of its
reading, and under a graph whose run ends there (`graph_run`,
`Along::under_graph`) the side then reads as not zero. A stop
recorded by key (`Along::stops`) is not filled here: that field is
filled by `present_chart`'s clips (`corners`) and by `graph_read`.

Unmeasured: no census witness exits there yet. Check whether `R`'s
end on the vertex's side can be its reading, and if so record the stop
only there, as `graph_read` does, with a row each way.

## 2026-12-05: the corner-extreme rule, from `embedchart/corner-extreme-stop`

That unit records a curve's or a wall's stop at its vertex by
`stops_at_vertex` (`crates/topo/src/injective.rs`): the exact reading,
or the corner-extreme rule (the other edge on the column's coordinate
line through the vertex or leaving it away from the strip, the curve
leaving away, the corner convex, every other edge in reach of `R` as
widened read off the strip by `strip_clear`). Its sweep looked here and
did not apply it: the side's moving axis plays the column's part, and
the other edge is `present_plane_corner`'s path `h`, which satisfies
(a) exactly only where it is a line square to the read line; a curved
`h` needs a generalized (a). `present_plane_corner` keeps no widened
`Local` of `R` to read (d) over. A fix here can reuse `PastVertex`,
`corner_extreme`'s plane arm and `strip_clear` once that is settled.
