---
id: a-cut-refuses-a-point-on-an-edge-that-uniting-its-tool-dropped
kind: issue
title: A cut whose tool's parts touch along a round wall refuses the point where they touch an edge of it, and unite first names it
status: open
opened: 2026-12-30
priority: P2
cost: M
---

A block x -0.5 to 3.5, y 0 to 3, z 0 to 2.8. A post of radius 0.5 about (1, 1.5), z 1.5 to 3. A bar
of radius 0.5 along x, axis at y 1.5 and z 2, from x 0.5 to 4.5. The post's wall is two halves,
and the edges between them, at y = 1 and y = 2, touch the bar from outside at z = 2.

| | |
|---|---|
| the block less `Union(post, bar)` | builds, and names the points: the post's edge meets the bar from outside |
| the block less `Assemble(post, bar)`, in both orders | refuses its names: parts of the cut's tool meet there |

The cut reads which sides an edge is covered on from which sides the united tool still has it
(`ToolEdges::meeting`, `crates/editor-core/src/names/tool_edges.rs`). Where the bar's end leaves the
wall open, the uniting makes one face of its halves and drops the edge between them, though
nothing covers it. So that the edge is gone says nothing there, and the point refuses.

Found by the review of PR 12344, in 10 of 56 variations of the scene, and in two random ones.

## Done when

The side of such an edge is read against the other parts themselves, as a union's pairwise
judgements read it, and the cut names the point as the union does. The *Not yet* in
`crates/editor-core/src/names/README.md` ("Vertices") comes out then. Held today as a refusal by
`a_point_on_an_edge_that_uniting_a_cuts_tool_dropped_refuses`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`).
