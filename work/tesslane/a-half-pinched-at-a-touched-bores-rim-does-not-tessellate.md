---
id: a-half-pinched-at-a-touched-bores-rim-does-not-tessellate
kind: issue
title: The half of a split that holds a bore's rim, pinched where the plane touches it, is valid and named, and no tolerance meshes it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## Witness

A block x and y from -2 to 2, z from 0 to 1, less a cylinder of radius 0.5
about the z axis, extruded. A `Split` by the plane that holds the bottom rim's
tangent at azimuth 0.4 and leans off the wall's tangent plane by 0.3, into the
bore. The half that holds the rim (`split()[1]`) validates and has a
volume, and `tessellate` refuses it. Through Python, `f64`, ε 1e-9:

| Lean | δ from 0.1 down to 0.0002 (m) |
|---|---|
| 0.05, 0.3 | refuses: the chord pass's lens read still finds a boundary point between a chord and its arc |
| 0.7 | refuses: the CDT rejected a point or a boundary constraint |

So the user has a sound, named half that cannot be drawn or exported. Of 305
scenes round this one, 88 build and do not tessellate, nearly all of them this
half. The words differ from pose to pose, among them "a boundary passes several
vertices at one point" and "a triangle whose winding is inside the f64
rounding".

It is not new with the naming. Where the plane touches the rim at the rim's own
vertex (azimuth 0 on the same bore), the document named the half before, and
its mesh is refused the same way.

## Why

The mesh refuses, and the body reads as sound: it validates, and the volumes of
the two halves add up to the block's to 1e-4 at every pose of a through bore
(3 bores, 5 leans, 3 azimuths). The half is
pinched at the touch, so it holds two vertices at one position, and its faces
there pass both. Read and not yet run: `crates/mesh/src/lens.rs` skips a chord's
own end by its identity, a topology vertex. So it reads the *other* vertex at
that position against the chord, where the foot can land a rounding inside the
arc. No cut clears that point, and each one adds a chord point beside it. The
other half has one vertex there, and meshes.

## Done

When the half meshes watertight at the leans above, for an extruded bore and a
revolved one.
