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
