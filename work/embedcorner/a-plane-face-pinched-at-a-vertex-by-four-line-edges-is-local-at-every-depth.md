---
id: a-plane-face-pinched-at-a-vertex-by-four-line-edges-is-local-at-every-depth
kind: issue
title: A plane face whose loop passes a vertex twice, four line edges there, reads Local at every depth and is split to the depth floor
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: embedcorner/pinched-plane-vertex
---


## Finding

Traced by EMBEDCHART's lane `embedchart/departure-planar-edge`
(2026-12-06), on `embedgate/gate-measure` with main `155ff74153` merged
(`origin/embedchart/departure-planar-edge-measure`, `TMP_TRACE`).
Ground: `present_plane`'s dispatch on its line edges in
`crates/topo/src/injective.rs`, EMBEDCORNER's by the seam in
`work/embedchart/program.md`; filed here as the brief asked.

**Witness**, the cheapest of the census's Plane/Plane vertex bucket (9
tests): `topo::all
vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`,
its `slab (0.3, 0.7)` union. Plane `11v1` against plane `16v3`, which
share two edges at the vertex `55v1` (their edges `1`↔`2` and `4`↔`4`).
Each face's cell holds four line edges and the one vertex: `11v1`'s
cell `u ∈ (−0.25, −0.2495)`, `v ∈ (−4.9e-4, 1.9e-16)`, edges
`[1, 4, 6, 7]`; `16v3`'s `u ∈ (0.2495, 0.25)`, `v ∈ (−4.9e-4, 5.6e-17)`,
edges `[2, 4, 6, 7]`, `local.vertices = [55v1]` on both. So each face's
loop passes `55v1` twice.

`present_plane` reads one edge (`along`), two (`pieces`, or a corner),
or three (a strip's end); any other count is `Err(Local)`
(`present_plane`'s final `_` arm). Every cell holding the vertex holds
the four edges, so `Local` holds at every depth: the pair splits to
`Budget(Depth 40)` and refuses `Uncertified { shared: Vertex(55v1),
arm: Departure }` (the body's `ResultInvalid`), after the depth's worth
of splits.

**Two defects.** The reading is missing, and it is typed wrong: a fact
of the face read as `Local` costs the depth budget on every ask where
`Structural` would refuse at once. A reading would present the face as
its two sectors at the vertex (two two-line corners, each a convex
piece or a `pieces` pair), the pair under every piece pair, as
`Presentation::Pair` already does for one corner; each sector's
shared edge is its zero. The curved twin is
`a-planes-four-walls-at-one-vertex-are-read-by-no-presentation`, read
by `curved_walls` and `Structural` there.

Not traced: the body's geometry at `55v1` (which edges are shared with
which face), and the other eight tests of the bucket.
