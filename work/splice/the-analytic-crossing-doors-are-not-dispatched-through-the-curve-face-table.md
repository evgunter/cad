---
id: the-analytic-crossing-doors-are-not-dispatched-through-the-curve-face-table
kind: issue
title: The sweep's analytic crossing doors are routed by curve_face::route on paper only: the sweep reaches them through its own surface and carrier matches
status: closed
opened: 2026-10-26
closed: 2026-12-24
priority: P2
cost: M
refs: [a-span-is-read-against-a-faces-boundary-edges-first, nurbs-edge-crossing-rung-is-the-ring-composite]
---



Filed by SPLICE's boundary-first lane (PR 5768), from its review.

## What

`geom_brep::curve_face::route` names a door for every
`(CurveKind, SurfaceKind)` pair. Since PR 5768 the sweep dispatches the
spline-face door through it (`topo` `reduce::curved_face_arm`: a pair
the table routes to `Door::SplineFace` goes to `spline_face`). The
analytic doors the table names (`PlaneCrossing`, `LineRoots`,
`ConicQuadric`, `ConicTorus`) and the unbuilt `SplineComposite` and
`Spiric` doors are still reached through the sweep's own matches:
the planar lane on `face_plane` and `geom_brep::curve_face::plane_crossing::plane_crossing_lane`,
the curved arm on the surface variant and the carrier kind. So for
those pairs the table documents a dispatch it does not perform, and a
door moved in one place does not move in the other.

## Why it did not ride PR 5768

The curved arm runs several rungs before any root door, in an order
that is part of their soundness: the carrier-identity rung, the
one-sided cover, the equal-cylinder factored crossing, then the roots
by carrier kind. The planar lane is a separate branch of the sweep's
face loop. Binding each door to `route` means restructuring both
around the table, which is the "become arms when next touched" migration
the design names, and is larger than the boundary pass.

## Fix

Dispatch the sweep's crossing reading on `route(curve, surface).door`,
each door one function, and let `route`'s `implemented` be what the
dispatch reads; the converse arm
(`nurbs-edge-crossing-rung-is-the-ring-composite`) is a natural first
consumer, since it replaces the planar lane's `Unlaned` refusal with the
`SplineComposite` door.

Moved from SPLICE to SPLICEFACE on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## The curved lane (GERM U4b)

The curved lane's `wall_crossing` reads `curve_face::cross` and the face
reading (`boolean::face_reading`), so its doors are the table's; the
planar lane's are U4c's.

## Closed (2026-12-24, tracker clean-up): fixed

GERM's U4b and U4c moved both lanes: the sweep's planar and curved arms (`boolean/reduce.rs`) read `geom_brep::curve_face::cross`, which picks its door by `route(curve, surface).door`. `plane_crossing_lane` and `PlaneCrossingLane` are gone. `docs/GERM-CROSSING-U4-SPEC.md` names this row as one U4c closes.
