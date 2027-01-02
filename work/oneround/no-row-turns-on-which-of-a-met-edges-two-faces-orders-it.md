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

| left out | a met edge, and a waiting one |
|---|---|
| the faces of a waiting end, both | red: `a_box_is_not_read_past_a_corner_that_stops_a_member` |
| the second face of a waiting end | red: the same row |
| the first face of a waiting end | green |
| the first face of a met edge and of a waiting one | green on the reviewer's 44 rows |
| the second face of both | red, in a fast row |

With either left out, about 71,800 points on ordinary bodies, 12,000 beside rings
and a blade and 30,000 boxes read as they do with both. So both are kept, as the
stricter reading, and no answer is known to rest on it.

**Closes when** a pose turns on each of the two, in a row; or an argument shows that
one is enough, and the other goes.
