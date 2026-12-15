---
id: a-rim-span-across-a-period-closing-charts-seam-is-boxed-across-the-whole-chart
kind: issue
title: A rim span across the seam of a period-closing chart is boxed across the chart's whole width, so that rim never carries its crease
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## What

`SideImage::windows` (`crates/geom-brep/src/edge_wedge.rs:559`) boxes a
rim span that crosses the face's own closed edge as the inner arc, the
wrapped pieces, and the two boxes joining the image's points at the
edge's end and its start. On a chart where the image closes on itself
(a flat face's circle) the joining box is a point. On a chart that
closes a period (a revolved spline face, whose rim runs from `u = 0` to
`u = 1` along a row), the image's end and start are the two sides of
the chart, so the joining box spans its whole width.
`NurbsLane::window_normal_turn` then reads the turn over every cell of
that strip and the chart path across the whole width, which no
station's sine clears. So the span that crosses the seam is never
carried, and such a rim's crease escalates at `WedgeRung::Span`,
unmarked, on every body. The bound stays sound; it only reads too much.
The delta review of PR 9344 found this.

## Owed

Join a period-closing chart's two sides as one point: read the joining
box on the chart's period, or treat it as empty when the image's end and
start are one point of the surface (within the run's ε). Add a row with a
revolved spline face's rim crossing its seam.
