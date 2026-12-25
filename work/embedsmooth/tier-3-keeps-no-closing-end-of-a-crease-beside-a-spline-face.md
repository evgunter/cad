---
id: tier-3-keeps-no-closing-end-of-a-crease-beside-a-spline-face
kind: issue
title: Tier 3 keeps no fact that two spline walls are tangent where their crease closes at a vertex, so the embedding question rests on the rims' tie there
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [the-second-order-arm-certifies-a-declared-wedge-0-edge, a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

## Finding

A crease's sign is a fact of the whole edge
(`crates/geom-brep/README.md`, C7), and tier 3 keeps nothing of how its faces
stand at the edge's ends. Whether they are tangent at a vertex is asked at the
vertex.

The embedding question reads a crease between two spline walls that closes at
a vertex at second order (`crates/topo/src/injective.rs`, `closing_crease`),
and has to rest on a fact of tier 3's that the faces are tangent there. It
takes the tie between the two walls' rims at the vertex. That is a fact of
the rims, which the cap's corner makes, and not of the crease. So a crease
that closes at a vertex where the rims leave along different rays, or where
one face's rim is no edge of a corner tier 3 ties, is not read, and spends
its budget.

Three more cells beside such a vertex are not read, whatever tier 3 keeps,
and split:

- the crease is a curve of either face's chart, and no side of its
  rectangle;
- the cell's zero is the vertex alone, or a corner there;
- the cell is near a second edge that the two faces share.

No body is known to reach any of these. Tier 3's reading of two faces tangent
at a vertex (`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`) is the
fact the arm would ask for in place of the tie.
