---
id: the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties
kind: issue
title: Check 9's corner arm does not read a cone or NURBS/Approx face, a NURBS side, or two sides along one ray at two vertex keys of one point
status: open
opened: 2026-10-07
priority: P3
cost: M
refs: [4240, tier-3-passes-a-face-whose-loop-crosses-itself-at-a-repeated-vertex]
---


## What

Check 9's corner arm (`validate.rs`, `pinch_corner_errors` and
`pinch_corners_at`) refuses a corner whose wedge holds another edge of its
loop at a point the loop passes twice (`PinchCornerCrossed`). It reads
the corner by its edges (`geom_brep::claim::corner`), about the outward
normal `face_normal::face_outward_normal_at` gives at the point. It is silent on:

- a face that door gives no normal for: a cone (its apex has none),
  and a NURBS or `Approx` face;
- a side on a NURBS edge, for which `side` reads no departure;
- two sides that leave along one ray at two vertex keys of ONE POINT KEY,
  which it reads at first order (`TieReads::ray_pair` answers `Unread`
  there). So a crossing whose two sides are tangent there passes tier 3 in
  silence: a tip on a dome's top vertex whose far side leaves along the
  dome's tangent on a tighter arc, under the dome
  (`loop_crossing_rows::tangent_sides_at_two_vertices_of_one_place`, hand
  built). At two point keys the self-meeting arm (`loop_crossing.rs`)
  orders the same two sides one order down and tells that crossing from a
  touch, on planar faces with line, circle and ellipse sides.

Two sides that leave one vertex along one ray, a cusp corner's own two
among them, it orders from the tie tier 3 keeps (`validate::TieReads::ray_pair`,
`tied_vertex::turn_of`); a pair tier 3 refused it does not read again,
and two straight sides that coincide it reads at first order, the
census's collinear overlap.

No producer is known to reach any of these with a crossing. The JOIN
batteries the arm was measured on (PR body of
`join/tier3-pinch-checks`) build no cone or NURBS face through a pinch.

## The shape to give

A cone face off its apex can take the implicit gradient as
`sector_face::resolve` does. A NURBS side wants its departure off the curve's first
derivative at the end. Two sides at two vertices of one point key want
the tie read there, as `ray_pair` reads it at two places
(`tied_vertex::read_tie`), and a typed refusal where it is not decided.
