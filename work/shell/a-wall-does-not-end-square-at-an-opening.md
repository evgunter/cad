---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: A face that runs smoothly into its neighbours does not open, so the flat top of a block with rounded edges refuses at every thickness
status: dispatched
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
branch: shell/tangent-rim
---

## What is owed

The definition is in `crates/geom-brep/README.md` (O4, *Opened*): an
opened face does not move, and where a kept face runs smoothly into it,
the strip of their shared normals, `t` high, bounds the hollow. The code
has no strip. It finds every edge again where the two moved surfaces meet,
and beside a smooth edge they do not meet there.

Measured at `f64` on main, 2026-12-23:

- a block with all twelve edges rounded refuses to open at its flat top,
  at any thickness: the moved rounds top out a wall's thickness below it;
- a box with its upright edges rounded refuses to open at a side.

A crease stays as it is on main:

- beside a round of radius `R` that meets the opened flat at a crease of
  angle `a`, the moved round reaches the flat only where
  `R·cos a ≤ R − t`, and refuses elsewhere (a bar of radius 1, `t = 0.2`:
  20° refuses and 45° builds);
- beside a flat neighbour the rim is `t / sin a` wide: at `t = 0.2`, 1.15
  at 10° and 2.29 at 5°.

## What the build has to do

- **One routine moves the faces of a body, each by its own distance**, and
  shell is its caller.
- **At an edge that the body holds as smooth, between a kept face and an
  opened one, make the strip**: a plane along a straight edge, and a
  plane, a cylinder or a cone along a circular one. Beside it, a rim in the
  opened face ends at an ordinary corner of three surfaces: the strip, the
  opened face and the next wall, moved.
- **The edge decides, and not whether the two surfaces cross.** A flat
  wall that runs smoothly into an opened round, and a flat that is opened
  beside a concave round, do cross the other's moved twin further off. That
  is another place, and not this edge.
- **Make the rim's record a list**: for each opened face, one end face for
  each edge that it shares with a kept one, named by the two faces and that
  edge.
- **Refuse, typed**: a strip along an edge that is neither straight nor a
  circle; one beside a round whose radius is no more than `t`, which has no
  inner side for the strip to end on; and two strips of different opened
  faces that meet.
- **A crease that is too shallow says what to do**: the wall of this face
  does not reach the opened one; it opens below such a thickness
  (`R(1 − cos a)` beside a round, and only where it is known); or open that
  face too, or make the edge smooth.
- `OpenFaceChartPartial` loses its reason: two faces on one surface meet
  smoothly, so the strip stands at the edge between them.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.
