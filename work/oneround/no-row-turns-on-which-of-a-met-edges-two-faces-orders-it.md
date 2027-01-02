---
id: no-row-turns-on-which-of-a-met-edges-two-faces-orders-it
kind: issue
title: An edge that a ray meets is ordered by both its faces, and no row goes red with the first left out
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`topo::solid_contain` orders an edge by where the ray stands off the carriers of
both its faces (`along.rs`, `RayHit::on`): an edge that the ray meets, and an edge
that waits at its end. Of each, one of the two faces can be left out with no row
red. Run by PR 11880's author and its second reviewer, at the least ε and 1e-9:

| left out | a row red |
|---|---|
| the first face of a met edge and of a waiting one | none |
| the second face of both | a fast one |
| of a waiting end alone: the first face, the second, or both | none, wherever the end waits |

With either left out, about 71,800 points on ordinary bodies, 12,000 beside rings
and a blade and 30,000 boxes read as they do with both. So both are kept, as the
stricter reading, and no answer is known to rest on it.

**A waiting end may not need its faces at all.** Before PR 11767 an end waited at the
near bound of where the ray passes, and two poses by the inner corner of a thin plate
answered over a box, with nothing open, where a member was stopped by the corner.
There the member is no longer stopped: it reads the side, rightly. With the faces
left out the box still answers with nothing open, and now its members agree. A search
about those poses and about the outer corner's, and one over drawn thin plates, found
no box that answers over a member that refuses (1e-9, some 70 minutes of processor
time each). Of three more poses by the plate's corners, each with a member that the
corner does stop, every box stays open at the three ε with the faces left out, and
with no end waiting at all. So the corner row holds the answer and not the faces.
That shows no more than that nothing was found: it is no argument.

**Why no row turns on a waiting end's faces.** An end is a mark only where the ray is
in band of the edge's line, which both faces hold. So the place is in band of both
without being told of them, and neither face's crossing is shown before it
(`Waiting`, in `solid_contain.rs`). What its faces add is over a box, where a member
may be shown inside the end and then meets the edge, which stands for its faces'
crossings: a third face shown before the place, and not before one of those, is
counted at the box and summed at the member. That is the pose to look for, and none
is known.

**Closes when** a pose turns on each of the two, in a row; or an argument shows that
one is enough, and the other goes. For a waiting end, either the pose above, or an
argument that no member meets one, and its faces go.
