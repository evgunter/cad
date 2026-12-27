---
id: a-cone-cut-by-a-slot-whose-face-turns-half-round-on-a-hyperbola-refuses-its-winding
kind: issue
title: A cone of ours whose face runs half round its axis along a hyperbola refuses to re-import, its winding unread
status: open
opened: 2026-12-27
priority: P1
cost: E
---

Found while making the curves inside one round wall come back (2026-12-27). It
refuses the same without that change, before any edge is built.

## What

A tube about `y` over `0 ≤ y ≤ 2`, its walls the cones of radius `0.3 + y` and
`0.6 + y`, is cut by a plane that passes through `(0, 1, 0)` and leans 1 rad on
the plane `y = 1`, about `z`. The two pieces are united, so that a hyperbola
runs inside each wall. The body comes back whole. With the block
`0 ≤ x ≤ 3, 0.8 ≤ y ≤ 1.2, −3 ≤ z ≤ 3` cut from it, it exports and import
refuses, at ε 1e-9:

    a sphere or cone face whose boundary's winding about the surface axis its
    own geometry cannot state through the chart inverse, so whether the pole or
    apex lies inside it is a guess, and D7 forbids guessing it

(`unreadable`, `crates/step-import/src/normalize/singularity.rs`.) The face
it names is bounded by the hyperbola from `(0, 1, −1.3)` to `(0, 1, 1.3)`, by
two rulings and by arcs of circles and of a second plane's hyperbolas. The ends
of that hyperbola stand at opposite azimuths, exactly half a turn apart.

## The cause

The half turn has nothing to do with it. The slot cuts the hyperbola into
pieces, and the export writes each piece as an edge with its own vertices on
the whole hyperbola's spline, which STEP allows. Import gives an edge on a
spline the spline's whole domain as its interval (`endpoint_params`, the
`Nurbs` arm, `crates/step-import/src/geometry.rs`), whatever its vertices are.
The build cuts the print at its vertices (`between_vertices` in `build.rs`),
but the singularity pass runs before it and reads the interval as it stands. So
three edges of the face each run the whole curve, the loop jumps 1.3 m from the
end of one edge to the start of the next, and `walk_loop` rightly certifies no
winding for it.

With the interval that this pass reads cut at the vertices' feet, the winding
reads, and the body stops at the next reader of the same interval:
`plane_section` asks the whole printed hyperbola to lie on the arc built
between the edge's ends.

The kernel's reading of the winding is right and needs no change.

## Done when

An edge whose vertices stand inside its spline is read between them by every
reader before the build as well, and the body comes back.
