---
id: a-curved-side-a-rounding-past-the-edges-piece-is-read-under-no-graph
kind: issue
title: A curved side whose parameters end a rounding past the edge's piece is read under no graph, so its pair splits to the depth floor
status: closed
opened: 2026-12-23
priority: P1
cost: E
pr: 10029
branch: embedgate/graph-piece-and-heading
closed: 2026-12-23
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on a body whose plane
runs nearly through a torus's axis
(`a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size`), with the
torus's corner reading of PR 9971 in.

The shared edge's graph (`graph_pieces`, `crates/topo/src/injective.rs`) is
read over a piece of the edge that `edge_piece` finds from the cells' image
boxes. A curved side carries its own parameters on that edge, and is read
zero under the graph only where the piece holds them
(`Along::under_graph`). Of the 467 cell pairs of one plane and torus left
at the depth floor, 423 had such a side one to seven ulps of the parameter
outside the piece, and were read under no graph; every one of the other 44
was parted. The cells' edges land exactly on the points the search for the
piece splits at, so each side rounds one point its own way, and no smaller
cell changes that.

This is a side **refused**. The row
`edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding` is
another defect: a chart side with no parameters read **as zero** with
nothing checking that the piece holds it.

## The fix

The piece is grown to a curved side's own parameters where the edge's span
holds them and the side's chart curve moves over the gap by no more than
each axis's own slack (`Curved::misses_by_a_rounding`). Everything read of
the graph is read over the grown piece. On that body the slack admits about
50 ulps of the parameter.
