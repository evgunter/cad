---
id: a-fold-back-past-a-short-curved-next-edge-certifies-a-crossing-beside-the-vertex
kind: issue
title: The fold-back past a short curved next edge drops part of the face, so two faces that cross beside a vertex are certified apart
status: closed
opened: 2026-12-29
priority: P0
cost: H
closed: 2026-12-29
branch: embedgate/fold-back-off-the-near-side
pr: 12100
---


## Finding

Found by the review of PR 12059, which widened the hole, and then on main
`17b15543f9c`. The fold-back past a curved next edge is PR 11539's.

A spline has no form past its vertex. Where the next edge `O` does not run on
with the shared edge `E`, `graph_read` stops the cell's rectangle `R` at the
vertex's column and drops the rest, on the argument that the rest holds none of
the face. That is false where `O` leaves `R` by its near side, the one across
from the face: then all of the rest is face. A partner that crosses the face
there is certified apart from it.

**What it takes on main.** `O` is read over 1/64 of itself, and may stray onward
by ε, so an edge up to about 80 ε long qualifies at any corner angle. A longer one
would if its parameter ran slowly beside the vertex (by reading, not tried). The
cell has the vertex on its side, and holds no other vertex.

**Measured.** A curved wall and a plane that cross clear of their shared edge, of
the faces' other edges and of the cells: with the vertex on the cell's side, 50
of the 62 pairs whose cell holds the corner alone are certified, both ways round,
crossing up to 23 ε deep, at ε 1e-9. The same body, sized in ε, is certified at
1e-6 and 1.37e-12 too.

**Not shown: a whole body falsely embedded.** The crossing has to lie in cells of
that one kind. None was looked for.

**The straight next edge's fold-back is sound:** it takes an edge decided never to
step onward.

## The fix

The rest of `R` is off the face where a path that meets no boundary joins it to a
point known to be off the face: from just past the vertex to `R`'s near side, and
along that side. So `O` is asked to be off the near side, past the band, and the
fold-back is not taken where that is not decided (`off_the_near_side`).
