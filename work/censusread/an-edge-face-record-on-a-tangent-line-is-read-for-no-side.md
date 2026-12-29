---
id: an-edge-face-record-on-a-tangent-line-is-read-for-no-side
kind: issue
title: The gate reads no side at an edge-face record that only the line two faces touch along confirms
status: open
opened: 2026-12-29
priority: P2
cost: S
refs: [the-gate-reads-no-side-where-an-edge-touches-another-solids-face]
---

**What.** `census::inside_edges::vouch_edge_face_points` vouches for an
edge–face record of two solids where `point::edge_touch` places the touch, and
`read_edge_face_sides` reads those. A record that `point::edge_on_tangent_line`
confirms (the line that a face of the edge and the other face touch along) is
not placed by `edge_touch`, so it is confirmed at a point and no side is read
there. Found by reading; no body was built.

**What it takes.** The point is where the edge meets the line. With it, the
reading is `census::touch_walls::walls_over`, whose tie along a tangent line
is already asked of `tangent_line::at_rest`. The two faces' own record is read for
its sides along the line, and whether that names every overlap here is not
shown.
