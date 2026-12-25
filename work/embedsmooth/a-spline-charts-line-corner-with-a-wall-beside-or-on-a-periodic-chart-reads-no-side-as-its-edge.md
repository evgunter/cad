---
id: a-spline-charts-line-corner-with-a-wall-beside-or-on-a-periodic-chart-reads-no-side-as-its-edge
kind: issue
title: A spline-lined corner with another wall or corner in reach, or on a periodic chart, still reads its side under no graph
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

`present_line_corner` (`crates/topo/src/injective.rs`) reads a corner on a
chart line as a rectangle whose side is the line across the whole cell. Where
the edge is not the line's own line or circle, no plane or graph through the
shared cell signs that side, and those separators read a second cover, the
wedge whose side is the edge from its vertex on (`wedge_on_edge`,
`Presented::on_its_edge`). Three corners get no such wedge, so no such
separator reads them:

- **another wall in the cell, or a second corner**. A smaller cell may hold
  the corner alone, so this costs depth and not the verdict unless the two
  never part.
- **a straight angle**, the other edge leaving along the line's own
  continuation. `leaves_line` reads it, but it has no slope off the line for
  the wedge to lean at (`rise_from_vertex` gives none).
- **a chart with a periodic axis** whose edge along a coordinate line is
  stored as a spline, a cylinder's ruling as a `Nurbs` line say. The wedge
  reads one copy of the other edge's image, so it does not take these.

**Not measured**: no body has been built to meet one of the three, so whether
one refuses for them is not known. They come from reading the function, beside
`a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph`, whose
bodies, and the cut lunes of its tests, meet none that stops them. The first step is a body: a loft wall whose seam ends
at a vertex the wall's own side edge also reaches within every cell, or a
cylinder ruling re-stored as a spline and cut.
