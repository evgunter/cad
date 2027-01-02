---
id: a-torus-parallel-edge-on-a-coaxial-touch-circle-refuses-its-parting
kind: issue
title: A torus whose own parallel edge lies on the circle it touches a plate along refuses EdgeInFace Tangent at the union and the nested crescent
status: closed
opened: 2026-12-01
priority: P3
cost: M
closed: 2026-12-26
---


## What

A torus revolved from a profile whose vertices sit at the tube's top
and bottom carries those two parallels as edges. Set on a plate (or
sunk in a slab) along the top or bottom parallel, the circle the glue
door glues the pair tangent along (`geom_brep::coaxial_tangent`) is
that edge, lying in the plate's face with both its walls tangent to the
face.

- The touch's union, in both orders, refuses `EdgeInFace { gap:
  Tangent }` at the slit lane (`boolean/slit.rs`, `part_riders`): the
  reader finds the edge in the face and refuses the parting a tangent
  wall leaves. C7 owes the touch's edge–face record of that edge and
  the plate's face, and no parting at all: the materials lie on opposite
  sides, so the plate's material does not cross the edge's wedge.
- The nested pair's outer less inner (the material crescent) refuses
  the same way, ahead of the finish that refuses it on the face–face
  record where the circle runs through the torus's face.

Every other op builds at its closed form, at rest and turned.

Pinned by `crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`
`a_torus_edge_on_the_circle_refuses_its_parting_typed`, and by
`crates/sweep/tests/germ_plane_torus_frame.rs`, whose
`a_touching_plane_keeps_its_on_carrier_refusal` holds the donut under
the half-space `y ≥ 0.5` (the TANG pose P3) since the glue door stopped
gluing it (below).

## The work

Read the edge's walls against the face's material before refusing a
tangent parting: where both walls leave on the face's empty side the
edge lies against the face, a touch the records carry, and there is
nothing to part. The line form of the same reading, a rim on a glued
line, is `a-rim-on-a-glued-line-records-no-edge-face-and-an-off-height-seam-no-strut-record`.

## 2026-12-02 — no longer glued (PR 7987's second delta check)

The glue door's guard (`glue::decided_glue`) now leaves this pose's
circle unglued. A seam of the glued carrier lying on the circle, or an
edge whose riding the circle the band leaves undecided, is not the
faces' own. So every op refuses as main does. The torus's parallel
refuses `CurvedBooleanUnsupported`; the ball's poles refuse
`CurvedPierceUnsupported`, in the bore, the rod and on the rod's end,
at every ε. Building it waits on the parting along the circle (or the
pole's germ on it) and on widening the guard for it, with a row.

## Closed (2026-12-26, TANG)

Fixed with `a-donut-resting-on-a-plane-along-a-seam-parallel-refuses-curved-boolean-unsupported`, whose closing note says how. The union on a plate builds with the parallel on record, and every op of the slab builds but the slab less the torus, whose two cusp edges nothing builds.

The ball with its poles on the circle still refuses `CurvedPierceUnsupported`: its edges end on the circle and do not ride it (`a_ball_with_its_poles_on_the_circle_refuses_typed`).
