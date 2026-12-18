---
id: a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex
kind: issue
title: A torus wall or a chart line read alone through a corner keeps its columns' parameters past the vertex and records no stop, so a run ending there refuses it by the chart's rounding
status: open
opened: 2026-12-05
priority: P2
---


## Finding

Found by the sweep of `embedchart/curve-ulp-past-v` (2026-12-05), whose
unit records a stop for a curve read alone through a corner
(`Graph::stops` in `graph_read`, turned into `Along::stops` in
`present_curved`) where its columns end at the vertex's own chart
reading. The same shape, unmeasured, has two more sites on this
track's ground in `crates/topo/src/injective.rs`:

- `present_wall`: a torus wall read through a corner widens the cell
  to the vertex's chart point (`chart.at(at(th.t))`), takes the
  parameters its `v` columns hold (`w.at_v(lift, a)`), and builds its
  `Zero::Curve` with `params` from them and `stops: Vec::new()`,
  `past: None`. `Along::under_graph` reads `params` whenever they are
  `Some`, not only on a whole zero, so under a graph whose run ends at
  that vertex the wall is zero only if its parameters stop at the
  vertex's, which the columns' rounding can overrun.
- `present_line_corner`: a chart line's side at a corner takes
  `iso_params` over `R`'s range (`Along::over(.., || iso_params(..))`)
  with no stop at the corner's vertex.

No witness reaches either yet: the tie bar's three refusals are plane
curves (`present_curved`), and the fat corner bar's 24
`graph_of:graph_run` stamps are all the advance check
(`graph_run:advance`), none past the vertex.

## Fix

As `graph_read` does: record the stop only where the column end on the
vertex's side is exactly the vertex's own reading, and argue the
direction (which column end the parameters past the vertex's lie
toward) from the wall's `sigma` and the end. A row each: the overrun
witnessed and cut, and a cell reaching past the reading left uncut.

## 2026-12-05: walls answered by `embedchart/corner-extreme-stop`; the chart line remains

That unit records the wall's stop in `present_wall` by
`stops_at_vertex` (the exact reading, or the corner-extreme rule, with
the strip past the reading read over `R` as widened). In
`present_wall` every condition but the reading's side holds by
construction wherever the wall is presented through a corner: the other
edge is a parallel (`Reading::Wall`), so it lies exactly on the
column's coordinate line; `leaves_graph` decided it onto the face's
side; and `alone` admits no other edge in reach of `R`.

What is left is `present_line_corner` (and, on EMBEDCORNER's slate,
`present_plane_corner`,
`a-plane-corners-side-read-through-a-vertex-records-no-stop-at-it`).
The corner-extreme rule does not carry over as a small change there:
the zero is a side whose moving axis is the line's, the other edge is
the chart path `h` (a curve, or another coordinate line's segment), so
(a) holds exactly only where `h` is a coordinate line of the other
axis; a curved `h` needs the generalization of (a) the brief puts out
of that unit. Neither presentation keeps a `Through` or the widened
`Local` the predicate reads (`R` there is the cell and the vertex,
clipped to the line's face side, its walls read by `corner_beside` /
`walls_read`). Still unmeasured: no census witness exits there.

## 2026-12-15: the tie bar is no witness now (PR 9422)

The tie bar's three refusals cited above are gone. In PR 9422 the
plane's cap side is a `Form::Cap`, and the torus's carrier signs it,
so `T ∪ P`, `P ∪ T` and `T ∖ P` are `Embedded`
(`germ_plane_torus_frame::the_tie_bars_every_op_is_embedded`). They
never reach a zero read alone through the corner. This row now has no
body witness at all, the fat corner bar's stamps aside (as above, none
past the vertex).

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: the chart-line half has no witness (the row's 2026-12-15 section).
