---
id: an-ellipse-between-two-bands-of-one-wall-refuses-at-import
kind: issue
title: A tube of ours cut across on a slant and united again refuses to re-import at the ellipse between its two walls' bands
status: closed
opened: 2026-12-26
closed: 2026-12-27
pr: 11824
branch: importgate/two-bands
priority: P1
cost: M
---

Found by the draw that measured
`two-bands-of-one-round-wall-refuse-at-the-circle-between-them` (2026-12-26).

## What

A round tube is cut across by a plane that leans on its axis, and the two
pieces are united. Its walls are not simply connected, so each stays two faces
on one cylinder
(`a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip`),
with the ellipse of the cut between them. The body is valid and exports. Import
refuses it at every uncertainty tried:

    NotYetSupported: edge #N: a curve inside one cylinder that no generator of
    it through its ends holds at the file's band

All 32 tubes drawn with a lean of 0.05 to 0.5 rad refuse, at ε 1e-9. Those cut
square come back, since the circle is the cylinder's parallel.

`deferred_carrier` in `crates/step-import/src/build.rs` builds an edge between
two faces of one round surface from the two isos of its chart through a built
end (`generators_through`). An ellipse is no iso. The two ends do not fix it
either: a plane has three numbers to choose, and no surface of the file states
them, where a parallel has one, which the end gives.

A cone cut so was not tried. A sphere's wall merges, and a torus's cut by
such a plane is no closed form.

## Done when

A plane section of one round surface is among the curves an edge inside it may
be, built by the kernel from a plane that the printed curve chooses, and the
tubes come back. If the merge that the row above asks for lands first, the
kernel no longer writes such a wall, but other tools still do.

## Done

An edge inside one round wall that is no generator of it is the wall's section
by a plane through the edge's built ends, which leans as the printed curve does
(`plane_section` in `crates/step-import/src/build.rs`). The edge is still a
curve of the one wall's chart, as the kernel's own is, and keeps no plane. It
serves an ellipse on a cylinder, an ellipse, a parabola or a hyperbola on a
cone, and a leaning circle on a sphere. Cones and spheres were tried: they
refused as cylinders did. What is left is
`a-curve-inside-one-wall-that-no-plane-cuts-refuses-at-import`.
