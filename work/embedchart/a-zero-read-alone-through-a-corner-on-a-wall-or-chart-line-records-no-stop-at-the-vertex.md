---
id: a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex
kind: issue
title: A chart line read alone through a corner records no stop at the vertex, so a run that ends there refuses it by the rounding of the chart
status: open
opened: 2026-12-05
priority: P3
cost: E
---

## Finding

`present_line_corner` (`crates/topo/src/injective.rs`): a chart line's side
at a corner takes `iso_params` over the rectangle's range
(`Along::over(.., || iso_params(..))`) with no stop at the corner's vertex.
`Along::under_graph` reads those parameters, so under a graph whose run ends
at that vertex the side is zero only if its parameters stop there, which the
columns' rounding can overrun. It is a refusal and not a wrong certificate,
and no body is known to reach it.

A curve and a torus wall read through a corner do record the stop
(`Graph::stops`, `stops_at_vertex`; `embedchart/corner-extreme-stop`).

## What a fix needs

The corner-extreme rule of `stops_at_vertex` does not carry over as it is.
The zero here is a side whose moving axis is the line's, and the other edge is
a chart path: its premise that the other edge lies on the column's coordinate
line holds exactly only where that path is a coordinate line of the other
axis. A curved one needs the generalisation. The presentation also keeps
neither a `Through` nor the widened `Local` that the rule reads.

A row each: the overrun witnessed and cut, and a cell reaching past the
reading left uncut. The same gap on a plane's corner is
`a-plane-corners-side-read-through-a-vertex-records-no-stop-at-it`.

2026-12-24, tracker clean-up: trimmed to the half that is left. P2 to P3, as
no body is known to reach it and it can only refuse.
