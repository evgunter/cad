---
id: a-ball-touching-a-cylinder-wall-or-a-torus-at-a-point-refuses
kind: issue
title: A ball touching a cylinder's wall or a torus at one point refuses FallbackExtentUnsupported at every op: the point-touch door and the census read sphere on plane and sphere on sphere only
status: open
opened: 2026-11-30
priority: P2
cost: H
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported]
---

Found by the lane closing `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported` (branch `tang/ball-on-brick-pole`), measuring point touches off the plane.

## Measured

The unit ball about the origin, poled along `(1, 2, 3)`, against:

- a cylinder of radius 1 about the line `x = 2, z = 0`, `y ∈ [−1.5, 1.5]`, turned 0.7 rad about its axis: the touch is `(1, 0, 0)`, inside its wall and inside the ball's face;
- a ring torus `(2, ½)` about the line `x = 3.5, z = 0`, turned 0.7 rad: the touch is `(1, 0, 0)`, on its outer equator.

Every op in both orders, at ε default, 1e-6 and 1e-12, refuses

```
FallbackExtentUnsupported { operand: <the cylinder's or torus's>, face: <its wall>,
  what: "a curved face and a face of the other solid have tangent or near-tangent carriers and no crossing layer saw an event; the section's component count is not certified there" }
```

raised by `boolean::ops::section_extent_pass`: the section certificate reads the pair's touch (`section_cert`, "A touch": sphere × cylinder at its nearest ruling, a sphere centred off a torus's core) and refuses R-tan because the point is inside both faces. Pinned by kind in `crates/sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`, `point_touches_off_the_doors_lanes_refuse_typed`.

With the ball poled `+y` its seam meridian passes within the band of the partner at the touch, and the crossing layer refuses first: `CurvedPierceEscalated { decision: ArcCylinderRoots }` (margin 1.97e-9) and `{ decision: ArcTorusRoots }` (1.91e-9) at the default ε.

## What a fix owes

Two pieces, and the second gates the first's union:

- `boolean::point_touch` decides a point touch on three lanes, a convex sphere on a plane, two convex spheres, and a bulged spline wall on a plane (by a certificate, `geom_brep::wall_touch`). A sphere × cylinder lane and a torus lane each need the gap's closed form, `κ_rel` across the touch (two principal curvatures, not one) and the near band's reach on each carrier.
- The at-rest census confirms a face–face point record on the same three lanes (`census::point::face_face`); a record on any other pair is read by the line lane, which derives no line for these. Without a confirm lane the union's record cannot be certified at rest, though ∖ and ∩ need none.
