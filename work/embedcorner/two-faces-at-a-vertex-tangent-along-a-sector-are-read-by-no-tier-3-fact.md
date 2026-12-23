---
id: two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact
kind: issue
title: Two faces at a vertex whose corners overlap in one tangent plane are the body's tangency, and nothing reads them
status: closed
opened: 2026-12-13
priority: P3
cost: M
branch: embedgate/tied-faces
closed: 2026-12-23
---

## What

Found weighing PR 9070's list of where the body's tangency occurs
(designers A and B, round 3, both unprompted).

- Two faces that share a vertex and no edge there can have corners
  that overlap in one tangent plane. They are then tangent along a
  whole sector of directions, not one ray.
- DESIGN's body's tangency names this place (the fourth bullet, from
  PR 9070), and `[topology.tiers]` item 3 says tier 3 reads its side
  one order down and keeps it.
- Today nothing reads it:
  - tier 3 ties only pairs of half-edges (`tied_vertex::tied`,
    `crates/topo/src/tied_vertex.rs:100`);
  - the edge-and-face reading (`crates/topo/src/edge_in_corner.rs`)
    reads the sector at its rims alone: where two corners overlap, an
    edge of one runs inside the other's corner or along its rim, and is
    decided off that face or refused. It keeps a side for the edge, not
    for the directions between;
  - the injectivity question has no arm for it.
- Checking each face's edges against the other's corner (the
  edge-and-face case) is not enough. Inside the sector the two faces'
  relative curvature can be indefinite even where every edge bends
  away (designer B).

## Open

- Whether any valid body reaches this with a shared vertex, rather
  than through a point-key touch that tier 3′ records: unsure. No
  witness is known.
- What tier 3 keeps: a side over the sector, legal only where the
  relative curvature is definite across it. That follows from item 3;
  it is unbuilt.


## Note (EMBEDGATE, 2026-12-23)

A witness that shares edges is common: the lens at the node of two equal
cylinders (PR 9909, Ev). Its unit,
`tier-3-keeps-no-tie-at-a-lens-node`, builds one reading over the sector
that covers this row too. What stays open here is a body that reaches it
with no shared edge.

## Closed (EMBEDGATE, 2026-12-23)

The same reading covers it: with no edge shared, both rims of the sector are
decided, and the form between them (`crates/topo/src/tied_faces.rs`). A
witness: a rod's wall split at a node by its seam, whose far half shares the
node alone with the other rod's wall
(`sweep::all rim_star_nodes::a_wall_split_at_the_node_holds_beside_the_other_wall`).
