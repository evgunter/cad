---
id: a-torus-face-is-stuck-at-a-vertex-of-its-section-with-a-plane
kind: issue
title: A torus face is Structural at a vertex of its spline section with a plane, so the pair refuses there
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding (2026-12-23)

Measured on main with PR 9971, PR 9880's diff and the one-shared straight
run (`embedgate/one-shared-run-probe`) together, f64, ε 1e-9, each refusing
pair asked alone (`embedgate/torus-line-beside-a-row-ab-probe`). A torus
face and a plane share a section spline. In cells that hold a vertex of the
section the torus is `Unpresented::Structural` at that vertex, and the pair
refuses `Uncertified`, `Departure`, where the plane is stuck there too or
splits to the depth floor beside it.

| test | a pair | the torus is stuck at |
|---|---|---|
| `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form` | plane `3v3`, torus `5v1`, edge 16v1 | 8v1 |
| `germ_interior_oval::the_corner_bar_builds_its_lenses` | plane `1v11`, torus `3v1`, edge 8v5 | 12v1, 14v1 |
| `germ_plane_torus_frame::the_donuts_corner_bar_builds_at_its_end_squares` | plane `1v11`, torus `3v1`, edge 8v5 | 12v1, 14v1 |
| `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` | torus `3v1`, plane `5v5`, edge 14v5 | 12v1, 14v1 |

`germ_torus_doors::subtract_and_intersect_reach_the_doors_union_does` has the
same exits on its first body (torus `4v1`, planes `7v5` and `1v7`), beside
more cells where both faces are `Local`.

The landing census put the exit at `graph_read`'s return for a reflex corner
(`crates/topo/src/injective.rs`). Not re-traced here.

**Angles not measured**, nor which edges meet at each vertex. If the corners
are reflex, this is near
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`,
filed on PR 9971. That is the first thing to measure.
