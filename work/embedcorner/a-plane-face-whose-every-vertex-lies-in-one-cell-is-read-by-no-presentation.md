---
id: a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation
kind: issue
title: A plane face a few hundred epsilon across, every vertex in one cell at the depth floor, is read by no presentation: a needle's sliver face in its difference refuses at depth 40
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

Traced by EMBEDCHART's lane `embedchart/departure-planar-edge`
(2026-12-06), on `embedgate/gate-measure` with main `155ff74153` merged
and the measure-only reading of
`an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector`
switched on (`TMP_RAY`, `TMP_QUAD`), so it is the refusal behind that
row's on its witness. Ground: `present_plane` (EMBEDCORNER's) and the
walk's depth floor (EMBEDWALK's `clearance.rs`).

**Witness.** `topo::all
contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`,
`1 mm edges`, its − (the slab less the needle): plane `1v1` (the slab's
top, notched by the needle's sliver) against plane `8v5` (a needle face
cut by the slab top) across edge `17v1`, near vertex `14v1`, at the
needle's far end (`x = 10`), where the sliver's short side is `5e-7` m
(500ε). At `Budget(Depth 40)`: `1v1`'s cell is `3.8e-5` m square and
holds three line edges `[4, 5, 6]` at `14v1`; `8v5`'s cell
(`7.1e-7 × 3.5e-7` in its chart) holds the whole face, three edges and
all three vertices `11v3`, `12v1`, `14v1`. Both are `Local`: the
three-edge arm reads a strip's end only where the cell holds the
corner's vertex and its cap's, never a third.

A cell holding every vertex of a face is presented by no reading at any
depth, but it is typed `Local`, so the walk spends the depth budget
first. The face's features are below the depth floor's cell on the
partner's chart (the slab's 40 m chart reaches `3.8e-5` m at depth 40),
so the pair cannot be split apart either. Whether that is a reading
owed (a whole small convex face is its own presentation: the triangle
as a convex polygon, enclosed by a parallelogram on its shared edge) or
a refusal with its own name is the unit's question.
