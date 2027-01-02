---
id: a-straight-edge-keeps-a-vertex-at-a-tip-that-touches-it-when-its-box-comes-last
kind: issue
title: A union leaves a box's straight edge in two at a wedge's tip that touches it, in the orders that fold the box last
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What a user meets

One drawing gives two bodies by the order of a union's members. The scene is the two
wedges and the frame of
`a-corner-that-a-solid-covers-is-still-named-at-the-vertex-left-there`, with a box
[-0.9, 0] by [-0.5, 0.5] by [0, 0.4]. It covers the second wedge's tip, and the
first wedge's tip touches its bottom edge at the middle, the origin.

| orders | vertices, edges, faces | the box's edge along x = 0, z = 0 |
|---|---|---|
| the 6 with the box last | 38, 57, 21 | two edges, which meet at a vertex of their own at the origin |
| the other 18 | 37, 56, 21 | one edge, which runs past the origin |

The first wedge's tip is a vertex with the same four edges in all of them. Every body
passes `validate` and `validate_geometric`. The vertex in the edge's middle joins two
runs of one line and no other edge, so the 18 are right.

In the 6, both vertices at the origin cite the second wedge's corner, which the box
covers. In the 18, the one vertex there does.

Measured over all 24 orders on the code of PR 12302 (`3eb3892fb31`), with the edges read
from the STEP text of one order of each kind. Before that PR the 6 refused their
names ("a copy of a corner held as several meets no recorded discard between them"), so the
body was there and nobody saw it. The scene is `one_behind_180` of
`review-probes/two-tips-12302/gen.py` (`gen.py one 0`) at `dabf7d097d6`.

## The cause, by reading

Not traced. The second wedge's tip is on the box's edge, so the join likely splits the
edge there. How the other 18 come to one edge was not looked at.

What keeps the vertex is `joins_at` (`crates/topo/src/edge_join.rs`): it joins every
vertex on a point or none, and the first tip has four edges, so it never joins. Only a
vertex in `Freed::alone` is read by itself, and this one is likely not there.

`lumps-that-touch-along-a-line-keep-a-vertex-where-their-edges-run-on` is a neighbour:
a vertex left where an edge runs on, there in every order.

## Done when

All 24 orders build the body of 37 vertices, 56 edges and 21 faces, with one table.
