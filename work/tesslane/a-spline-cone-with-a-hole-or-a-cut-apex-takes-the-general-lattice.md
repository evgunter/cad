---
id: a-spline-cone-with-a-hole-or-a-cut-apex-takes-the-general-lattice
kind: issue
title: A spline wall ruled to one point that has a hole, a notch, or its point cut away is meshed with the general net's lattice, not along its rulings
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by `tesslane/spline-wall-rows`, which triangulates a wall ruled to one
point along its rulings.

## The finding

A spline wall ruled to one point is triangulated along its rulings where its
boundary is one loop through that point that goes round it once
(`crates/mesh/src/trimmed.rs`, `TrimPolygon::is_radial`;
`spline_apex` is the chord pass's reading of the same). Any other such face
takes the general net's rows and columns, whose bound charges a twist along
the rulings that the surface does not have:

- a face with a hole or a notch, where a ruling leaves the face and comes back;
- a face whose point was cut away, which no longer reads as a cone about it.

Triangles in the whole of the 20 x 10 rectangle lofted to a circle of radius 4
at height 6, after one subtraction:

| cut | delta | before the rulings | now |
|---|---|---|---|
| none | 1e-2 | 96784 | 124 |
| a bore across it | 3e-1, 3e-2, 5e-3 | 7208, 38492, 185584 | 2036, 16598, 94364 |
| a cylinder along its axis | 3e-1, 3e-2, 5e-3 | 7058, 37980, 184522 | 734, 5388, 29822 |

Every one of the 81 cut ducts that were tried meshes at all three deltas; the
cost is triangles alone.

## What would settle it

Size and certify the face by what a cone charges wherever it is a cone about a
point, whether or not the point is on the face, and lay rows only where a
ruling crosses the face more than once. A triangle beside a hole has no edge
along a ruling, so `cert_about`'s charge for how far round it reaches is what
bounds it, and the lattice's rows are then needed only to keep triangles from
reaching far round.
