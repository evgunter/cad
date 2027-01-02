---
id: a-lofts-corner-edge-touching-a-plane-at-its-waist-refuses-its-pinched-section
kind: issue
title: A brick that touches a loft's corner edge at its waist refuses every operation: the walls' sections meet at one point
status: open
opened: 2026-12-29
priority: P1
cost: M
---



A square loft set corner-on, half diagonals 1.4, 1, 1.4 at z = 0, 1, 2 (corners
at (±r, 0) and (0, ±r), v-degree 2), and the brick x ∈ [1, 2.4], y ∈ [−1, 1],
z ∈ [0.5, 1.5]. The corner edge toward x is `x = 1 + 0.4 s²`, `s = z − 1`, so it
touches the plane x = 1 at one point and runs into the brick either side of it.
At ε 1e-9, all three operations in both orders refuse:

    GermSectionUnbuilt { why: Refused(Pinched { BoundaryRead::Crossing }) }

The touch itself is read (the edge is split there). What is not built is the
section beside it: on x = 1 the two walls cut `y = ±0.4 s²`, two curves that
touch each other at the point, which lies on the border of each wall.

`crates/sweep/tests/a_corner_edge_touching_a_plane.rs` pins it
(`a_waists_corner_edge_refuses_by_name`). The same loft with a belly there,
and a hole of that shape, build in the same file.

Done: the three operations build in both orders, at three ε. The bodies in
common are two, which meet at the point.
