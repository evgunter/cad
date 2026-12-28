---
id: a-cone-cap-a-spiric-or-spline-bounds-is-read-about-its-apex
kind: issue
title: A cone face bounded by a spiric or a spline is still read about its apex, and its area divided by sin α
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Filed by NEARPOINT's cone lane, from its sweep for siblings of
`a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever`.
Read from the code, not measured.

## What

A cone face that lines, circles and ellipses bound is read at the face
(`geom_brep::props::cone_shape`, `[geom-brep.face-anchored.shape]`). One
that a spiric or a spline bounds goes to the certified cap lane instead,
`geom_brep::props::spiric::cone_cap_rounds`, which takes every term about
the apex: the flux as `A·A⃗` with `A⃗ = ½∮(x − A) × dx`, and the area as
`|â·A⃗|/sin α`. On a wall far from its apex both cancel by the apex's
distance over the face's size, and the area divides by a quantity that
vanishes with the half angle.

The lane is an enclosure, so the reading is not wrong: its width carries
the lever, and past the band a legal face refuses. Before NEARPOINT's
change the closed form read alike at `Interval` was `1.5e-7` of the area
wide with the apex 1 km off, `1.5e-4` at 10 km and `0.19` at 100 km, for a
metre wall turned and moved 600 m.

## Cure

The same split: `S(a)` and the area by Green on the cone's chart, a
slant counted from the boundary's own, with the spiric's and the spline's
edge integrals read by the Taylor rule the lane already has.
`cone_shape`'s module docs give the integrands.

## Read 2026-12-26 (nothing run)

Question: does the row still hold, and what of the cure is there already? It holds: `spiric::cone_cap_rounds` still takes a face read about the apex, and `face_bounds` (`props/spiric.rs`) still gives a cone's area as `|â·A⃗|/sin α`.
- The plane cap has moved off that shape: `plane_cap` (`crates/topo/src/props/quad_lane.rs`) reads its loops about a corner of the face (`loops_anchor`).
- Both caps go through one helper, `cap_about(loops, anchor, lever)`, which takes any anchor. Over closed loops `½∮(x − a) × dx` does not depend on `a`, so the cone's `A⃗` could be summed about a corner too, with the lever still the apex less the centre.
- That would remove only the rounding inside `A⃗`. The flux's product with the apex lever and the area's division by `sin α` both stay, so it is a part of the cure and not a replacement for the chart integrals.
