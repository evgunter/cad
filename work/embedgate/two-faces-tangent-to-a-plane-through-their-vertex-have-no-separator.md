---
id: two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator
kind: issue
title: Two faces that share a vertex alone, each tangent there to a plane that is neither face's own, are parted by no separator the question tries
status: open
opened: 2026-12-23
priority: P1
---


## Finding

The order-two reading at a vertex two faces share alone (`tangent_at` in `crates/topo/src/injective.rs`) tries one kind of separator: one face's own surface against the other. Valid bodies need two more. Both are read off the poses, not traced.

**1. The plane of the two tangent lines.** Each face runs straight through the vertex, its two edges leaving in opposite directions, and each crosses the other's plane there. What parts them is the plane that holds both tangent lines, which each face touches along its own run and leaves to its own side. DESIGN `[topology.tiers]` calls that the proof's tangency: tier 3 owes it no tie. From the cylinder-node lane (PR 9903), all at the vertex `(1, 0, 0)`, refused `Uncertified { Departure }` with no tie kept; helpers in `crates/sweep/tests/rim_star_nodes.rs`:

| Body | Normals | Edges at the vertex |
|---|---|---|
| `subtract(foot(), across(rod(0, 4)))` | `(0,1,0)`, `(0,0,1)` | `±z`, both circles; `−y` a circle, `+y` a line |
| `union(square_mouth(), across(rod(0, 4)))` | `(0,0,−1)`, `(0,−1,0)` | `−y` a circle, `+y` a line; `±z`, both circles |
| `union(square_mouth(), oblique_rod())` | `(0,0,−1)`, `(0,−0.447,0.894)` | `−y` a circle, `+y` a line; `±(0,0.894,0.447)`, both ellipses |

In each the plane is `x = 1`: it holds each face's tangent line and stands square to that face, so one face gives it.

**2. Two faces of one plane, their arcs tangent at the vertex and bending one way.** `sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` and `…_tangent_to_it_turned`: a disc inside a hole of the plate it stands on, touching the hole's rim at one point, the disc's face and the plate's in one plane. The plate's face stands on both sides of the tangent line, so no plane parts the two. The tie's own plane is the faces' plane. What parts them is one arc's upright wall, off which the other arc stands by the tie's parting.

## Fix

- For 1, a separator through the vertex: the plane that holds a face's tangent line there and stands square to it, each face read off it by `tangent_at` with no tie asked. A straight half of a run lies in that plane and has no bend: it is read as lying on it, with the face leaving at order one, and the partner must meet it at the vertex alone. Must refuse: two faces that leave to one side, and two whose straight halves share a ray.
- For 2, the cylinder an arc of a plane face sweeps square to the face, as a separator at order two, held to the tie.
