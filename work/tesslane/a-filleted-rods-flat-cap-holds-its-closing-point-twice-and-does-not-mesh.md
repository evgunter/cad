---
id: a-filleted-rods-flat-cap-holds-its-closing-point-twice-and-does-not-mesh
kind: issue
title: The flat cap inside a tee's filleted end circle holds its closing point twice, 2e-18 m apart, and does not mesh
status: open
opened: 2026-12-24
priority: P1
cost: M
---


A rod of radius 10 mm from z = −40 mm to 40 mm, united with a rod of
radius 6 mm and length 40 mm along x, then only its end circles (the two
of the pipe and the branch's one) filleted at 1 mm. The body builds and
passes tier 3. `mesh::tessellate` at a chord of 1e-4 m refuses the pipe's
flat cap at z = −40 mm:

> UnresolvedWinding: corners (0.009000000000000001, −2.204e-18, −0.04),
> (0.00887…, −0.00152…, −0.04), (0.009000000000000001, 0, −0.04)

Two of the three corners are one point made twice. The cap's one edge is
the fillet's trim, a circle run back over [−2π, −0]. Its vertex holds the
circle's point at −2π, whose y is the rounding of sin 2π, and the point at
−0 has y = 0.

Measured at ε 1e-6 on `canal/fitted-volume` at `5e6ae333e51`, which holds
the main it had merged and does not touch the mesher. It was measured
again with the closed run's shared carve of `canal/carve`, and the
refusal and the cap's trim are the same. Nothing in it is a fitted
band's.

The same pipe alone, its two end circles filleted at the same size and
meshed at the same chord, has the same trim and the same vertex, and
meshes. What makes the difference on the tee is not known, nor is which
side owes the cure: the blend, which could put the vertex on the seam's
own point, or the mesher, which could take a closed edge's two ends from
its vertex.

## Done when

The body above meshes closed.
