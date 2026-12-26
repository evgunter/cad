---
id: a-cones-tip-touching-a-spline-wall-refuses-for-want-of-a-tangent-plane-datum
kind: issue
title: A cone's tip touching a spline wall refuses, since the pierce hands its corner no tangent plane to subdivide by
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Filed from the lane that gave the apex incidence one home
(`splitdoor/apex-one-home`).

## What

A cone's tip resting on an analytic curved face builds. On a spline wall it
refuses `CurvedBooleanUnsupported { kind: Nurbs }` in every op, though the
section value lists the touch (`ComponentShape::Point`), and a pyramid's
tip on the same wall builds
(`sweep` `a_pyramid_apex_touching_a_spline_wall`). Pinned by `sweep`
`a_cone_tip_touching_a_curved_face::a_cone_tip_on_a_spline_wall_refuses_naming_the_wall`,
on a flat wall.

## Why

The pierce reads which side of the wall each ruling leaves on from the
corner's bounds, and the corner at an apex has to be cut first where the
wall's tangent plane turns side along the rulings
(`boolean::sectors::build_sectors`, `star::Datum::Plane`). That datum is a
direction at `T`, and the pierce holds a spline face's normal on the value
channel (`face_normal::spline_outward_normal_at`), which nothing lifts
back. So `vtxfac` refuses before it reads the corner.

## What would close it

The apex corner cut at a datum on the value channel, or the wall's normal
evaluated at `T` at the placed chart point. A wall that *crosses* the cone
at its apex waits on the value besides
(`a-spline-wall-crossing-a-cone-at-its-apex-lists-no-node`).
