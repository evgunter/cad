---
id: a-taper-that-runs-into-a-bend-refuses-to-re-import
kind: issue
title: A tapered pipe that runs into a bend, exported and imported again, refuses at the circle where they meet: the cone and the torus cross there, and import marches a spline for it
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10476
priority: P0
cost: M
---


Found by the lane that made a round pipe's bend re-import (branch
`importgate/pipe-bends`), as a sibling its circle does not reach.

P0 by the same reading as
`a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent`: the body
is our own, exported by us, and does not come back.

## What

A disc of radius 0.25 on `SketchPlane::xy()` swept 1 rad about x = 1, united
with a full revolve about the z axis: a cone's frustum of radius 0.4 at
z = −0.5 and 0.25 at z = 0, a taper that runs into the bend. Exported by
`step_string` and read by `import_step` at ε 1e-9 it refuses, after 109 s in
a debug build:

```
Topology { id: 41, what: "a built spline carrier whose end does not project onto it" }
```

Edge #41 is the circle where they meet, printed as a `CIRCLE` of radius 0.25
about the origin, between the torus and the cone. The union itself took 58 s
in the same build.

## Why

The walls are not tangent there: they cross at the cone's half angle, 0.29
rad. So import asks the pair's section, and a cone and a torus on no common
axis have no closed form in it. It marches one, a spline, and cannot place
the edge's end on it (`crates/step-import/src/build.rs`). The two walls hold
one circle, the torus's meridian circle and the cone's parallel, which is a
closed form: the torus's tube centre there stands on the cone's axis, and
that axis is square to the torus's.

`geom_brep::shared_section_circle` reads those same facts of a cylinder. It
is not asked of a crossing, and it takes no cone. Why the spline's end does
not project was not looked into.

## Done when

The body above re-imports with its volume and its faces' kinds unchanged, on
the circle.

## Closed by PR 10476 (2026-12-24)

`geom_brep::crossing_section_circles` builds the circle from the cone and the
torus, and import takes it where the printed edge lies on it, before it asks
the pair's section. The body above re-imports in 0.11 s (debug) with its
volume, faces and edge descriptions at ε 1e-9, 1e-6 and 1e-12. A ball on a
bend's end, which refused alike, imports the same way.

The spline's end did not project because its foot was sought from one end of
the marched loop; PR 10265 seeks it over the whole curve, and with that alone
the body imports on a marched spline.
