---
id: a-thin-plane-faces-cell-holding-both-long-sides-is-read-whole-on-the-distance-path
kind: issue
title: A thin plane face's cell holding both its long sides, or its end with them, has no part on the distance path, so it is read whole beside a partner sharing a vertex and the pair halves to the depth floor
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

From the trace of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10; `embedwalk/plane-corner-probe-trace`, MEASUREMENT ONLY,
probe run 48553583303: the gate's ask logged and passed on main
`1d2cc6898b` plus that row's fix, each distance-path pair split at depth
24 or at the floor logged with both cells, their `Local` and the part
read).

`sweep` `review_arm_vs_reach_probes::review_tilted` builds a slab whose
section has a corner `s = 300 ε` from another (`(0, 0)` and `(0, s)`),
and a boss alike, so their bodies hold plane faces `3e-7` wide. It
refuses `Budget(Depth)` on 54 asks, the same on main as with that row's
fix. At the floor the thin face's cell spans the face's width
(`u ∈ [−1.5e-7, 1.5e-7]`) and holds two or more of its edges with no
vertex (`12v3`: `Local { edges: [0, 2] }`) or with its end
(`10v1`: edges `[1, 2, 3]`, vertex `20v1`; `12v3`: four edges, three
vertices). `injective::plane_part_corners` reads none of these, so
`parted_on_faces` (`crates/topo/src/clearance.rs`) reads the whole cell
against a partner across a shared vertex, e.g. `8v7`/`10v1`, `3v1`/`12v3`,
`3v1`/`8v1` (12 asks).

`present_plane` reads a strip's end, and declines a strip's middle
("Two lines with no common end (a strip's middle) are not read: no
measured body needs them",
`work/embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width.md`,
closed). This is a measured body that needs it, on the distance path,
where only the part's hull is read, not a presentation's zero. Whether
the ends with three or more edges read here are ones `present_plane`'s
cap reading declines, or are not two-line ends at all, is not traced.
