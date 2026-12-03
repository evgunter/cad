---
id: two-shared-walls-converging-are-presented-on-one-and-never-parted
kind: issue
title: a cell holding two shared walls that converge with no vertex in reach is presented by one of them, its zero that one alone, so no separator parts the pair at any depth
status: dispatched
opened: 2026-12-02
priority: P0
cost: M
branch: embedcorner/shared-walls
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/converging-walls`
(2026-12-02), the remainder of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`.
That unit presents a cell holding two walls and no vertex by one of
them, the other decided on its face side (`beside_wall`,
`graph_beside`). Where both walls are shared with the partner, the
presentation's zero is the one read, and the other's points lie in the
part of `R` its sign is read strictly over; they are on the partner too,
so no separator takes opposite strict signs on the two faces there
(sound, never certified). The pair is presented on both sides and
splits unparted to depth 40.

## What a fix needs

The reading the unit's row named: the face's part of the cell between
two graphs over one axis, both of them its zero; for instance two
pieces cut by a level between the two graphs on the sheared axis
`graph_beside` reads (`Presentation::Pair`), each with one graph as its
zero, or a separator that vanishes on both.

## Evidence

Measured on `embedcorner/converging-walls-measure`:

- `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`
  (11 E, 6 R): plane `7v5` × cylinder `10v1`, the ellipses `10v3` and
  `15v1` both shared; 2 asks unparted with both faces `Of(Curve)`, 4
  `Local` on both faces off the last arm.
- `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`
  (24 E, 4 R): the ellipses `11v3` and `17v1` both shared, unparted with
  both faces `Of(Curve)`.
