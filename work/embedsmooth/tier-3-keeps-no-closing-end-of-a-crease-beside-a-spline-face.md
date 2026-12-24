---
id: tier-3-keeps-no-closing-end-of-a-crease-beside-a-spline-face
kind: issue
title: Tier 3 keeps no closing end (CreaseCloses) of a crease beside a spline face, so the embedding question rests on the rims' tie at that vertex
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [the-second-order-arm-certifies-a-declared-wedge-0-edge, a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

## Finding

Where a crease's faces close toward an end of its edge, tier 3 keeps that
end and the order they close at (`geom_brep::contact::CreaseCloses`,
`Tier3Facts::closes`). It keeps it only between two analytic faces along a
line or a conic: a spline face's cover may run against the edge, so its
ends are not named (`crates/geom-brep/src/contact.rs`, `CreaseCloses`).

The embedding question reads such a crease between two spline walls at
second order (`crates/topo/src/injective.rs`, `closing_crease`), and has to
rest on a fact of tier 3's that the faces are tangent there. It takes the
tie between the two walls' rims at the vertex. That is a fact of the rims,
which the cap's corner makes, and not of the crease. So a crease that closes
at a vertex where the rims leave along different rays, or where one face's
rim is no edge of a corner tier 3 ties, is not read, and spends its budget.

Three more cells beside such a vertex are not read, whatever tier 3 keeps,
and split:

- the crease is a curve of either face's chart, and no side of its
  rectangle;
- the cell's zero is the vertex alone, or a corner there;
- the cell is near a second edge that the two faces share.

No body is known to reach any of these. With the closing end kept for these creases
the arm would ask for it in place of the tie.
