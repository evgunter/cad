---
id: the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main
kind: issue
title: the rounded pocket's every-edge embedding row pins a refusal at an edge and reads one at a vertex on main
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P2
cost: E
---


Found by the STRUT seam-crossing lane while running the closed mixed
rim's slow rows as mutant witnesses.

`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
fails on main at `e69accbb23` (debug, default eps, run alone, about
240 s), with and without that lane's diff. The row pins the pocket on
the grid at `Interval`, as built, to refuse
`Uncertified { shared: SharedCell::Edge(_), arm: Departure }`
(`crates/sweep/tests/band_closed_mixed_chain.rs:461`), and the door
now refuses it at a vertex:

    got Refused(Uncertified { a: FaceKey(2v1), b: FaceKey(31v3),
        shared: Vertex(VertexKey(27v3)), arm: Departure })

The pin cites
`work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`;
the closed EMBEDCORNER row
`work/embedcorner/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`
works the same pocket's corners, so a merge on that ground likely moved
the refusal from the line's edge to its vertex. The row is in the slow
set (`.config/nextest.toml`), so no per-PR gate sees it. Either the pin
widens to the vertex, citing the row that moved it, or the vertex
reading is the red to fix.

## 2026-12-05: re-pinned by EMBEDCHART's extent unit

The row is re-pinned by
`work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`
(branch `embedchart/extent-sliver`, PR 8266), whose fix moves the
pocket's pinned legs to `Embedded`. On main `139954ba57` the as-built
leg refuses `Budget { Depth 40 }` across `3v1 × 39v3`, not at the
vertex above. This row closes when that PR lands.

## Closed (2026-12-24, tracker clean-up): fixed

PR 8266, which this row waited on, is in: the row in `band_closed_mixed_chain.rs` asserts `Embedded` in every pose, and the EMBEDCHART row closed on 2026-12-05.
