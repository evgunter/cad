---
id: a-wall-a-hair-clear-of-a-plane-is-undecided-at-rest
kind: issue
title: Two parts that a union leaves a hair apart at a spline edge are undecided at rest, where the same two touching are read clear
status: open
opened: 2026-12-29
priority: P2
cost: E
---


The loft of half diagonals 1, 1.4, 1 set corner-on and a brick whose near face
stands `d` ε off its corner edge (`crates/sweep/tests/a_corner_edge_touching_a_plane.rs`,
`a_brick_near_the_edge_touches_refuses_in_the_band_or_is_apart`). For `d` from
30 to 10⁴ the union builds two solids of the right volume with no record. The
census of that result is `CensusUndecidable` for the walls beside the edge and
five or so of the brick's faces, at ε 1e-9. At `d` = ±0.3, where the two touch
on record, it is clear.

The bodies are apart, and the plane of the brick's near face parts them. A
wall's reach box is its control net's, which runs to x = 1.8, so no world axis
does, and the pair's own reading does not take the plane. The ball that clears
the faces beside a touch (`geom_brep::wall_touch::wall_near`) would clear them
here too, but only a record proposes the plane to it
(`census::backstop_face_proximity`, `beside_touches`).

Done: the walls' height over the plane parts the pair with no record, and the
row's census reads clear.
