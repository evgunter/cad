---
id: an-edge-that-parts-from-a-face-one-order-down-can-be-classed-on-it
kind: issue
title: An edge that leaves along a face and parts from it only by its bend can be classed on the face, though it goes into the solid
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Main has it too, and PR 11904 leaves it. `vtxfac::cone_classes` reads such an
edge `On` where it is `In`. A name asks only whether a class is `Out`, so an edge
that is inside is named right by it; one that is outside and reads `On` is not.

**One cause, traced** on a ball through the touching point, its seam leaving
along the partner's own edge (`rod` 797 of the branch
`probe/self-touching-faces`). The partner has two vertices at the point, the
second 4e-17 off the first. For a corner at the second vertex, the bound-side
reading takes the edge over that distance, and its *slack rule*
(`bound_side::Tie::read_down`, `Unresolved::Slack`) gives no side of a curved
edge on a plane over any distance but none. So the corner's side of the edge is
not handed to the cone, the cone reads the edge at first order, on the corner's
bound, and says `On`. The corner at the first vertex is of the same face, and its
side is given.

**Not traced**: the same words with the edge and the face both curved.

| Family | Read `On`, inside | Read `On`, outside |
|---|---|---|
| `through` (400 seeds) | 117 | 30, and 102 at a point with one vertex |
| `thrice` (400 seeds) | 24 | 6, and 18 and 3 |

The point just along the edge is 1e-3 away there, which may decide by itself
near a face that is tangent to the edge.

**Done when** the traced pose is classed `In`, and the table's counts are none or
each has its cause.
