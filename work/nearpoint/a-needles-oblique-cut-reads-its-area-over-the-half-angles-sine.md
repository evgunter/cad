---
id: a-needles-oblique-cut-reads-its-area-over-the-half-angles-sine
kind: issue
title: A needle cone's oblique cut near its apex reads its area over the half angle's sine, and loses digits as the cone narrows
status: open
opened: 2026-12-24
priority: P2
cost: M
---


`[geom-brep.face-anchored.shape]` asks that no area be divided by
something that vanishes as the face flattens. `props::cone_shape`'s
`ellipse_near` (`crates/geom-brep/src/props/cone_shape.rs`) still does: an
ellipse arc's closed form is its fan's axial part over `sin α`. It is read
only where the quadrature's bound is not proved, which is where the plane
leans enough to take the arc a fair part of the way to the apex.

## Measured

Faces cut by a plane at 95% of the cone's own steepness, turned 1.3 rad
and moved 600 m, against `scripts/oracles/cone_face_mpmath.py`. Each miss
and width is over the face's area.

| half angle | radius | `f64` area | `Interval` area width |
|---|---|---|---|
| 1e-5 | 0.3 m | 3.9e-8 | 4.8e-4 |
| 1e-3 | 2 m | 1.8e-10 | 4.0e-6 |
| 1e-3 | 0.3 m | 3.3e-11 | 1.9e-6 |

At 1e-5 the arc is some 1e4 m long on a cone a metre across. No such face
is known in a model, and every enclosure holds its reference, so this is
P2 and not the P1 that a page's *Not yet* defaults to.

## Where a cure might be

- The ellipse's parts across the axis, whose size is the sine's: an
  enclosure already meets that reading with the fan's. It loses the
  ellipse's length over its width, since each part is what is left of a
  long semi-axis less its share along the axis. An exact split of each
  stored semi-axis, as `geom_core`'s `axis_split` makes of a point, would
  not.
- More pieces near the apex, so the quadrature is proved for every arc and
  the closed form goes.
