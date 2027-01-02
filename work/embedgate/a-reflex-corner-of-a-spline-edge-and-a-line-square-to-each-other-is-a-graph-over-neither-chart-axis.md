---
id: a-reflex-corner-of-a-spline-edge-and-a-line-square-to-each-other-is-a-graph-over-neither-chart-axis
kind: issue
title: A plane face's reflex corner of a spline edge and a line, each along one of the chart's axes, is read as a run over neither, so a pair sharing the spline edge refuses Departure at the corner
status: closed
closed: 2026-12-24
opened: 2026-12-24
priority: P1
cost: M
branch: embedgate/a-planes-corner-over-a-turned-axis
---

## Finding

Traced on the wavy loft's union with a block (`editor-core`
`names::emit_topo::wavy_loft::a_union_across_a_nurbs_edge_…`), on the gate at
ε 1e-9, and met on main by the same body asked a pair at a time
(`crates/sweep/tests/a_plane_across_a_spline_wall_is_read_along_their_edge.rs`,
whose two walls along `x` meet it).

- The plane `x = 1` cuts the loft's wall 9v1 along Edge 32v1, up to the loft's
  end, at Vertex 20v1. There the plane face's other edge is 22v3, the line where
  the plane cuts the loft's end cap.
- The plane face lies outside the loft's section, so its corner at 20v1 is
  reflex. It is read as one run of the two edges, a graph over one of the
  plane's chart axes (`graph_read`).
- **Over `U`** the spline edge does not advance: it runs along `V`, its rate on
  `U` reads `[−6.4e-14, 8.6e-14]`, and `monotone_run` reads no sign.
- **Over `V`** the line does not advance: it runs along `U`, and `line_onward`
  answers `Structural` at the vertex.
- So neither axis reads the run, and the two answers together are `Local`. The
  plane's part is presented at no depth. The wall's side runs on past the
  vertex along the next edge, which the plane does not hold, so the plane does
  not sign it either. The pair refuses `Departure` at Edge 32v1, after some
  800 to 1,600 splits; at Edge 29v1, vertex 19v1, the same.

It is a fact of the chart's axes and not of the corner: the same corner turned
within its plane would advance over both.

## What it does

Where neither axis of a plane's chart reads such a corner, the corner is read
in the plane's chart turned about its normal, by the same reader and with the
same refusals, and mapped back (`crates/topo/src/injective/turned.rs`, whose
docs hold the argument). The axis is chosen from the two edges' directions at
the vertex and is only where to look. The turn's rounding is in the
enclosures, and no ε is granted for it.

The pairs of two spline walls beside this one, at the cut's other corners, are
another cause (a side running on past the edge's cut end), traced by the
JUNCTION C lane.

## Read 2026-12-26 (nothing run)

Is the turned axis of "Next" on main? No. `Axis` (`crates/topo/src/injective.rs`) still has `U` and `V` alone, and `line_onward` still answers `Structural` where the line does not advance along the column.
What the change meets: `graph_read` takes its columns from `Pieces::column` and the piece's own `(u, v)` rectangle, and widens that rectangle to the vertex. So a third axis needs the cell's extent along the turned pair, and not only the edges read there.
