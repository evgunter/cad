---
id: a-cylinders-horn-of-a-parallel-and-a-curve-is-read-by-no-corner
kind: issue
title: A cylinder's horn between a parallel and a curve, tied at one end, is read by no corner, so a rod's cap, wall and slanted face refuse where they meet tangent
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-23
---

## Finding

`sweep` `a_rim_in_a_face_beside_a_resting_ridge::a_rim_in_a_face_beside_a_resting_ridge_answers_every_op_as_before`
was refused by the gate at `cd2e8960f0`, `Uncertified { arm: Departure }`,
`f64`, default ε. Before PR 10025 the body was refused sooner, between the cap
and the ridge's slope at a vertex.

**The place.** The common part of the rod (radius 0.5 about `(0.3, 0)`) and the
ridge has its top in `z = 1.4` and a slope in `z = 1 - 2x`. At `V = (-0.2, 0,
1.4)` each half of the rod's wall is bounded by the top's circle and the
slope's ellipse. Both leave `V` along the wall's parallel, and the ellipse
falls away from the circle at 4 per metre: a horn.

**Traced.** This was filed as a horn of two arcs
(`a-cylinders-horn-of-two-arcs-beside-a-shared-arc-is-read-from-neither-arc`),
which the wall's chart does not have. The circle is a parallel there, a
coordinate line, so the horn is a line's and a curve's. Three pairs meet at it,
and each was refused:

| pair | shared | exit |
|---|---|---|
| cap and wall | the circle | `present_line_corner`: `leaves_line` signs no rate at the vertex, `Local` at every depth |
| slope and wall | the ellipse | `horn_graph`: asked, and read on a plane alone |
| the wall's two halves | `V` alone | `present_vertex_corner`: a tied horn is left `Local` for a plane's line reading, which a cylinder has not |

## The fix

No new reading. `lens_leaves` read a curve tied to a cylinder's parallel at
both ends (a lens), and one tied to a plane's line at one end (a horn). A
parallel tied at one end is now handed to it too, from the parallel and from the
curve. At `V` alone the corner is the quadrant about its ray, by
`present_horn`, with the parallel's chart path as a leg.

The curve is decided on the face's side by the tie's side, by its bend, and by
its first order (beside an edge at the tie's arm, at `V` alone as a dip within ε
over the cell, by `HornRay::opens`). Every copy by whole turns is asked. A
corner that opens at a decided angle is read at it, tied or not.

**A copy a turn on.** Where either edge runs on round the cylinder until its
copy ends in the cell behind the tip, the corner is read from neither edge nor
at its tip (`a_parallels_horn_beside_its_own_copy_a_turn_on_is_not_read`).

**Left unread:** a cylinder's horn of two curves, neither a parallel, beside
the one it shares: the row it was filed under stays open for that.

Rows, in `injective::presentation_rows`: `a_parallels_horn_is_read_from_either_edge_by_its_tie`,
`a_parallels_horn_at_a_vertex_alone_is_read_about_its_ray`, and the copy's.
The sweep test above passes at the three ε.
