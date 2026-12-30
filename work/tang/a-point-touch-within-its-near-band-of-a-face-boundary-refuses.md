---
id: a-point-touch-within-its-near-band-of-a-face-boundary-refuses
kind: issue
title: A point touch whose near band reaches a face's boundary refuses at the crossing layer: a ball resting 1e-4 from a brick's edge
status: open
opened: 2026-11-30
priority: P3
cost: M
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported]
---

Found by the lane closing `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported` (branch `tang/ball-on-brick-pole`). Pinned by kind in `crates/sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`: `a_touch_with_an_edge_in_the_band_of_the_ball_refuses_at_the_edges_own_touch` (the edge the sweep reads) and `a_touch_whose_near_band_reaches_an_edge_is_not_glued` (the edge inside the near band that the sweep does not read, where the certificate refuses `Escalated { Sphere(AgainstPlane) }`).

## Measured

The unit ball about the origin, poled along `(1, 2, 3)`, on the brick `[−2, x₁] × [−3, −1] × [−2, 2]`, whose top edge at `x = x₁` runs `x₁` from the touch `(0, −1, 0)`. Union, at the default ε (1e-9):

| `x₁` | outcome |
|---|---|
| 1e-2 | builds: two solids, the face–face record |
| 1e-3 | builds |
| 1e-4 | `CurvedPierceEscalated { decision: SphereRoots, margin −5.0e-9, predicate "curve_face_pose_disc" }` on the brick's edge |
| 1e-5 | `CurvedSectorSideUnsupported`: the edge is cut at its touch of the ball, and the ball's side of a sector there is in the band |

## Why

`boolean::point_touch` glues a touch only where its near band is placed inside both faces (`clearance`): the disc of radius `2√(2rm) + m` about the point, `m` twice the band's escalation threshold, 4e-4 at `r = 1` and ε = 1e-9, 1.3e-2 at ε = 1e-6. Inside that distance an edge of one face stands within the band of the other carrier, and the sweep reads it: here it refuses, a straight edge passing 5e-9 above the sphere. So the limit is the edge reading's, and the door's clearance only keeps the door from recording a touch beside an edge the sweep may also record.

## What a fix owes

Decide what a point touch within the band of an edge IS (the face's touch, the edge's, or both records), then let the edge reading record it rather than refuse. A touch on the ball's own seam meridian is the same question on the curved side and is unmeasured.
