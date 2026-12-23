---
id: a-sides-departure-is-read-twice-levered-two-ways
kind: issue
title: A half-edge's departure from its vertex is read twice: tied_vertex::leaving levered at the edge's extent, validate::side at its reach from the vertex
status: open
opened: 2026-12-03
priority: P2
cost: M
---


## What

Found by PR 8097's dual review (A's and B's Q1). Two readings of "a
half-edge's departure from its vertex", which check 9's corner arm now
calls on the same half-edge:

- `crates/topo/src/tied_vertex.rs` `leaving`: the unit tangent, the
  curvature vector, and the edge's extent from below
  (`geom_brep::edge_extent_inf`) and from above (`edge_extent_sup`), the
  arm a tie is decided at;
- `crates/topo/src/validate.rs` `side`: the departure scaled to the
  edge's reach from the vertex (`cover::edge_reach_bounds`, both
  bounds), the lever the corner's first-order signs are read at; `None`
  for a NURBS edge.

So a tie kept at a vertex and the wedge that reads it are levered
differently, and the two disagree on which edges they read (`leaving`
reads a NURBS edge, `side` does not). `geom_brep::ConicBend::of` /
`ConicDeparture` carry the same bend a third time.

## The shape to give

One reading of a side's departure carrying its direction, its bend and
both levers, with each reader naming which lever it acts on.
