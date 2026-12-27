---
id: two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer
kind: issue
title: Two balls touching pole to pole, and a brick's corner on a ball, refuse CurvedPierceUnsupported: an edge ending tangent to the partner at the touch is refused before the point-touch door's decision is read
status: open
opened: 2026-11-30
priority: P2
cost: M
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported]
---

Found by the lane closing `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported` (branch `tang/ball-on-brick-pole`).

## Measured

- The unit ball about the origin and the ball of radius ½ about `(0, −1.5, 0)`, both poled `+y`, so the two touch pole to pole at `(0, −1, 0)`. Every op in both orders refuses `CurvedPierceUnsupported { operand: A, face: <A's sphere face>, edge: <the seam meridian> }` at ε default, 1e-6 and 1e-12. Pinned by kind in `crates/sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`, `point_touches_off_the_doors_lanes_refuse_typed`.
- The unit ball poled along `(1, 2, 3)` on the brick `[0, 2] × [−3, −1] × [0, 2]`, touching the brick's corner `(0, −1, 0)`: every op in both orders refuses `CurvedPierceUnsupported { face: <the ball's face>, edge: <a top edge of the brick> }` at the default ε (not pinned).

In both an edge of one operand ends on the other's curved face and is tangent to it there: a meridian ending at a pole on the other sphere, a straight edge ending at the corner in the ball's tangent plane. The crossing layer refuses the edge's tangent touch before any vertex is read.

## Where it starts

The sweep's edge × face reading (`boolean::reduce`), on an edge whose END lies on the face with the edge tangent there. A ball's pole on a PLANE face does not meet it: the meridian's end on a plane is read as the vertex on the face, and `boolean::point_touch` decides the touch at that vertex (`Where::AtVertex`). The door's vertex arm admits a sphere's vertex on a plane's face only, because nothing reaches it on any other pair; widen it with the edge reading.

## What a fix owes

An edge ending tangent on a face the point-touch door decides a touch with at that end is the vertex's touch, not a pierce: the crossing layer records the end vertex and reads no root along the edge there. Then ∪ is two solids with a vertex–vertex record (pole to pole) or a vertex–face record (the corner on the ball), ∖ returns the operand and ∩ is empty.

## A third pose (the review of PR 7905, the reviewer's measurement)

A ball whose pole is the touch, under a ball poled generically: every op refuses `CurvedPierceUnsupported`. One meridian ends tangent on the other sphere, inside its face.

## Moved by SPLICE's stretch reading (`splice/stretch-reading`, 2026-12-02)

Pole to pole no longer stops at the crossing layer. Each ball's seam
meridian ends at the touch, tangent to the other sphere, and runs within
the band of the other's seam meridian over the whole run it stays within
the band of that sphere. The boundary pass reads that run as the stretch
of the meridian's end meeting the other's pole, which is the end's (C5's
curve × face clause, PR 7887), so the crossing layer reads the touch as
the end vertex's. Every op in both orders now refuses
`CurvedBooleanUnsupported { kind: Sphere }` at ε 1e-6, 1e-9 and 1e-12,
pinned by kind in `point_touches_off_the_doors_lanes_refuse_typed`.
The brick's corner on the ball is not re-measured.

## A fourth pose: the edge meets the partner again at its other end (PR 10929)

An edge that ends tangent on the partner can leave it and end on it
again. The rod has radius 1 about `z`, `z` from −6 to 6. The other body
is the polygon `(x, z)` = `(1, 0) (4, −1) (4, 4) (−2.5, 4) (−1, 2)`,
extruded from `y = 0` to `y = 3` along `(0.35, 1, 0)`, less the ball of
radius `√5` centred on `(−1, 1, 0)`. That leaves an open arc of radius 2
in `y = 0`, tangent to the rod at its end `(1, 0, 0)`, off it in between,
and ending on it at `(−1, 0, 2)`. The lean keeps every other edge at
`(1, 0, 0)` off the tangent.

Every op in both orders refuses `CurvedPierceEscalated` at
`geom_brep::ConicQuadricRead::SubSide`, at ε 1e-6, 1e-7, 1e-9 and 1e-10,
and so does the cone of radius `1 − 0.05z` in the rod's place with the
arc made tangent to it. With the partner moved 0.05 either way along `x`
every op builds, at a quadrature's volume.

**What the fix owes here.** `boolean::sectors::germ_locus` puts a germ on
an open edge whose bound reads On at the site and whose far end records a
touch. This arc has both and does not run along the rod. It never gets
there, because the crossing layer refuses it first. A fix that records the
end vertex and reads no root along the edge there lets it through (by
reading, not measured), so the fix must also show the edge on the partner
between its ends before `germ_locus` names it.
