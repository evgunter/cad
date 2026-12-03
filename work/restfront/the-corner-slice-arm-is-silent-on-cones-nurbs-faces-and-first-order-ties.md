---
id: the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties
kind: issue
title: Check 9's corner arm does not read a cone or NURBS/Approx face, a NURBS side, or two sides leaving along one tangent
status: open
opened: 2026-10-07
priority: P3
cost: M
refs: [4240, tier-3-passes-a-face-whose-loop-crosses-itself-at-a-repeated-vertex]
---


## What

Check 9's corner arm (`validate.rs`, `pinch_corner_errors` and
`wedge_holds`) refuses a corner whose wedge holds another edge of its
loop at a point the loop passes twice (`PinchCornerCrossed`). It reads
the wedge in the tangent plane at the point, about the outward normal
`face_normal::face_outward_normal_at` gives. It is silent on:

- a face that door gives no normal for: a cone (its apex has none),
  and a NURBS or `Approx` face;
- a side on a NURBS edge, for which `side` reads no departure;
- ~~two sides leaving along one tangent, and a cusp corner whose own
  sides do~~ — read since EMBEDCORNER's
  `tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact` (branch
  `embedcorner/tied-vertex`): the corner arm orders two sides that
  leave along one ray one order down (`tied_vertex::turn_about`,
  through `geom_brep::tied_germ_turn`), a horn corner holds no side
  apart from its ray and the whole turn but one every such side. Two
  that curve alike within the band's zero (two coincident lines) are
  still left to the first order and the census's `EdgeEdgeOverlap`.

No producer is known to reach any of these with a crossing. The JOIN
batteries the arm was measured on (PR body of
`join/tier3-pinch-checks`) build no cone or NURBS face through a pinch.

## The shape to give

A cone face off its apex can take the implicit gradient as
`sector_face::resolve` does. A NURBS side wants its departure off the curve's first
derivative at the end.
