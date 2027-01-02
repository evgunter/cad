---
id: lumps-that-touch-along-a-line-keep-a-vertex-where-their-edges-run-on
kind: issue
title: Lumps that one cut leaves touching along a line keep two vertices on it where the cut was made in parts
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

The block [0, 4] × [0, 4] × [0, 3] less two pockets on the square with corners
(2, 0), (4, 2), (2, 4), (0, 2), one from z = -1 to 1.5 and one from 1.5 to 4.
Together they cut right through and leave four corner posts, which touch along
the upright lines at the walls. With both as tools of one `Subtract`, or one
after the other, in either order:

| | vertices | edges | faces |
|---|---|---|---|
| one tool, from -1 to 5 | 24 | 36 | 20 |
| the two | 32 | 44 | 20 |

The volume is 24 in both, and the body passes. The names of the extra vertices
and of the edges they part say where the cut was divided. Edges at rest are to be
maximal (`docs/DESIGN.md`, `[topology.conventions]`).

Found by the review of PR 12237, and run again through Python at ε 1e-9: main at
`1e0d0553fc` and that PR give the same.

## The cause, by reading

It is what PR 12237 cures within one shell. Here the two vertices on a point are
of two shells. `joins_at` (`crates/topo/src/edge_join.rs`) joins every vertex on
the point or none, `tied` pairs two of one shell only, and `free_vertices` frees
one of another shell only where a record names it.

## Next step

Let `tied` pair the vertices of two shells by the same evidence: edges that run
along each other on both sides of the point. The records carry on as they do
within one shell. To check first: the gate and the census read two shells' touch
as they read one's.

## Done when

The two pockets leave the one tool's body, in vertices, edges and records, in
both orders, as one `Subtract` and in sequence. The *Not yet* beside "Edges at
rest are maximal" in `crates/topo/README.md` no longer lists it.
