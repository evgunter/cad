---
id: a-spline-walls-side-over-two-arcs-of-a-circle-has-no-parameters-on-it
kind: issue
title: A spline wall's side over two arcs of one circle has no parameters on it, so a tilted D-loft whose rim is cut where its crease turns is refused at the cut
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [the-at-rest-gate-certifies-embedding]
---

## Finding

The body is that of `crates/sweep/tests/pinned_corners_at_the_loft_door.rs`,
`a_tilted_d_with_a_crease_hidden_between_stations_ends_that_edge_there`: a D lofted
to a tilted copy of itself. Main builds it, and refuses it when the embedding
question is asked of it (`topo::clearance::embedded`), as the gate's finish does.
At `f64`, ε 1e-9:

| pair | refused at | splits, asked alone |
|---|---|---|
| the base `2v1` and the wall `3v1` | vertex `7v1`, `Uncertified`, `Departure` | 287 |
| the base `2v1` and the wall `4v1` | vertex `8v1`, the same | 288 |

Each of the base's two quarters of its arc has a crease that turns, from convex to
concave or back, and the loft cuts the edge there. So the base and each wall share
two arcs of one circle, end to end at the cut.

## The cause

Two shared edges have one graph over both where both faces are read by a side along
them (`seam_of`, `crates/topo/src/injective.rs`). Two arcs of a circle ask that each
side have its parameters on the circle (`lists_both`). In a cell that holds the cut:

- the base is a plane, and is read by a curve along one of the two arcs;
- the spline wall is read by a side along both, with no parameters on the circle:
  its chart line's image is the arc, and nothing maps the one's parameter to the
  other's.

So no graph is over both arcs, and each arc's own ends at the cut.

## Not this

A loft's strut cut where it turns is the same shape on a spline, with both faces
read by a side. A graph over two pieces of one stored spline reads that one (the
branch `embedgate/a-graph-over-two-pieces-of-one-spline`), and does not reach this.
