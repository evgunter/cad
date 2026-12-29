---
id: a-corners-next-edge-is-asked-its-advance-where-its-height-alone-would-do
kind: issue
title: A corner's next edge is halved until its advance along the columns is told, though its height over the shared edge is enough
status: open
opened: 2026-12-29
priority: P3
cost: M
refs: [a-corner-curves-return-into-r-is-guarded-twice-and-reached-by-no-row]
---

## Finding

`leaves_curve` (`crates/topo/src/injective.rs`) reads a corner's next edge in
pieces from the vertex. Each must rise over the shared edge's graph, which puts
it on the face's side, and must advance one way across the columns. An edge that
all but keeps to one column has its rise told at once and its advance only over
a piece no longer than its rate along the columns: 26,217 pieces for a great
circle a hundred-thousandth off its meridian
(`sphere_run_rows::a_next_edge_by_its_meridian_is_read_at_the_vertex_alone`).

Where the answer is only whether the corner is reflex, the edge is read at the
vertex alone (`leaves_reflex`), so that row is quick. The long walk is left where
the whole answer is used: a shared edge with a form past the vertex, and a chart
that runs any corner on. No body is known that takes it there.

## Why the height is enough

- The rise is told against every slope the graph has over the cell's columns, so
  the edge climbs over the graph, and over the graph run on straight past the
  columns, whichever way it runs along them.
- Told pieces follow one another from the vertex, where the height is zero, so
  wherever the edge is in the columns it is on the face's side.
- After the first piece that misses the cell's rectangle no later one may meet
  it: the walk's `gone`, which stands alone under `ColumnsRead::Reach` today.

The advance has to stay where the piece at the vertex is read at second order or
by a tie: both bound the bend over the stretch from the vertex, and need that it
runs one way.

## What is needed

Ask no advance of a piece told at first order, unless the walk used one of those
two. It changes which cells are read, so it wants rows: an edge that leaves the
rectangle and comes back on the far side (refused by `gone`), one that rises and
comes down in the cell (not read), and one that doubles back while rising (read).
Worth it once a body needs it.

## Tried beside it, and dropped

Reading a point of a spline curve straight off its net, for the halvings that
find where the curve crosses the columns: a rod took 61 and 64 s against 63 and
73 s, ten crossing rods 47.9 s against 50.0 s, splits the same.
