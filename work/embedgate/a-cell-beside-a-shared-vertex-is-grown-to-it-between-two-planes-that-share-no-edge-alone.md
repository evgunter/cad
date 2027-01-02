---
id: a-cell-beside-a-shared-vertex-is-grown-to-it-between-two-planes-that-share-no-edge-alone
kind: issue
title: A cell beside a vertex two faces share is grown to it only where both are planes and share no edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The gap

`injective::to_vertex` (PR 10395) reads a pair of cells again grown to hold a
vertex their faces share, where the cells themselves do not part. It declines,
so the pair splits to its floor and refuses `Uncertified { Departure }`:

- **a face that is no plane.** The vertex's place in its chart is a solve, and
  the least rectangle that holds it and the cell may cross the chart's seam or
  a collapsed side;
- **a pair that shares an edge elsewhere.** `injective::strip` is asked, which
  grows to the edges alone. Two faces that share an edge and, apart from it, a
  vertex are read beside the vertex by distance.

`strip` has a gap of its own: a straight edge on a curved face, a cylinder's
ruling, is grown to by neither of its two ways.

**A curved edge at the vertex on a plane face is read** where it bows out of
the face
(`to_vertex_rows::a_corner_with_a_curved_edge_is_parted_beside_its_vertex`).
How often such a corner is presented on the grown cells is not measured.

**One body is known to refuse for the first** (2026-12-29, ε 1e-6, `f64`): a loft from
the square (0,0), (0.004,0), (2,2), (0,2) to the triangle (0.5, 1), (1.5, 1 − 50 ε),
(1.5, 2) a unit up, the square's short side going to the triangle's first corner. The
walls either side of the short side's wall share that corner alone, 4e-3 rad apart,
and spend the pair budget. At 1e-9 the body is embedded.

**At 1e-9 it takes a thinner wall.** The same loft with the triangle's second corner at
(1.5, 1.5), by the width of the square's short side (PR 12116's head, `f64`):

| wide | whole body |
|---|---|
| 1e-3 | embedded, 709 splits |
| 1e-4 | refused at the shared corner, `Departure`, 4,701 |
| 1e-6 | refused, the pair budget, 82 s |

Main without that PR refuses all three, the first two at the thin wall itself.

For the others none is known. The corpus PR 10395 was measured
on has none left that a vertex between two planes would free.

## What is done when this closes

A body that refuses for one of them, and the growing that reads it; or each
shown to be unmet.
