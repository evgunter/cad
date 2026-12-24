---
id: a-cell-beside-a-vertex-two-plane-faces-share-alone-is-read-by-distance-and-never-answers
kind: unit
title: A cell beside a vertex two plane faces share alone is read by its distance, which a shallow angle keeps within the band, so the question never answers; it is asked again on cells grown to the vertex
status: review
opened: 2026-12-24
priority: P0
cost: H
pr: 10395
branch: embedgate/grown-to-vertex
---

## The finding

Two plane faces that meet at a vertex alone, a small angle apart, are parted
in a cell that holds the vertex by that angle, whatever its size. A cell
beside the vertex is presented with no zero and read by its distance from the
separator, against the band. Within the band over the angle of the vertex that
distance decides nothing at any depth, so the pair splits to the floor and
refuses `Uncertified { Departure }`.

It takes a short edge at the corner to be met: only there must the cell that
holds the vertex be small enough for its neighbours to lie so near. Two bodies
at the merged gate:

- `the_corners_offer_executes`: planes `1e-7` rad apart, a corner edge of 1 mm,
  ε = 9e-12. The cells that never answer are 0.4 to 1 mm from the vertex, where
  the faces are at most `1e-10` apart and the band is `9e-11`.
- `a_cup_with_a_handle_and_a_u_tube_refuse_wholly_inside`: a 4.3° corner, both its
  edges 4.2 µm, planes 4.3° apart.

`strip` already grows two cells to an edge their faces share.

## The unit

`injective::to_vertex`, beside `strip`: where the cells' own reading splits, a
pair of plane faces that share vertices and no edge is asked again on the least
chart rectangles that hold each cell and one shared vertex.

A pair of faces is remembered, vertex by vertex, once a cell holding the vertex
and no more of either face's boundary than its edges there does not part it.
Every cell covering the same quarters about the vertex holds the same corners,
so it is not asked again. Without that, a pair of faces that cross at the
vertex is asked in every cell along the crossing.

## Not covered

`a-cell-beside-a-shared-vertex-is-grown-to-it-between-two-planes-that-share-no-edge-alone`.
