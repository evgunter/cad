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

No body is known to refuse for any of these. The corpus PR 10395 was measured
on has none left that a vertex between two planes would free.

## What is done when this closes

A body that refuses for one of them, and the growing that reads it; or each
shown to be unmet.
