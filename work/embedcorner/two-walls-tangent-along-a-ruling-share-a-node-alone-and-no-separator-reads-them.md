---
id: two-walls-tangent-along-a-ruling-share-a-node-alone-and-no-separator-reads-them
kind: issue
title: Two walls tangent along a ruling that share a vertex alone are parted by no separator, though tier 3 keeps their side
status: open
opened: 2026-12-23
priority: P1
cost: H
---

## Finding

`sweep::all sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`:
a rod of radius 1 about `(1, 0)` under `z = y·tan t_a` and one of radius 2
about the origin over `z = y·tan t_b`. The walls touch along the ruling
`x = 2, y = 0`, and the rims cross at `(2, 0, 0)`, which in `B ∖ A` is all
that a wall of each rod shares.

One face's corner there is a straight angle, the other's the sector between
the rims, inside it. The relative curvature is zero along the ruling alone,
which is outside the sector at every tilt of the row, so tier 3 can read the
side. The question has no separator for it: the two carriers differ by a
plane, not by the product of two planes through the vertex, so
`injective::vertex_pencil` reads nothing, and the pair refuses `Departure`.

This is cause 9 of
`work/embedgate/fourteen-bodies-refused-where-two-faces-meet-at-one-vertex.md`
on `embedgate/tangent-at-a-vertex`. Tier 3's fact, which that page says is
missing, is now kept; what is left is the separator. The order-two readings
of `embedgate/pinned-two-face-pair` do not give it: measured there, with
those readings merged, none of the page's tests certified, and both of the
corner's axes are tangent to the other surface. The same bodies need its
causes 7, 8 and 10 as well.

**`A ∪ B` holds another contact**
(`the-tangent-rods-union-keeps-two-tied-edges-and-its-walls-are-parted-by-nothing`).
With PR 10402, which reads the plane against the cylinder at the node, this
pair is the only one left refused in `B ∖ A` at tilts (0, 0.3), (0.45, 0.5),
(0.3, −0.4) and (0.5, 0.2). Tier 3 keeps its side at each, both rims decided.
