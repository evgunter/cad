---
id: an-edge-lying-in-a-spline-wall-along-a-stretch-refuses
kind: issue
title: An edge that lies in a spline wall along a stretch refuses Floor, where one lying in a plane is read
status: open
opened: 2026-12-24
priority: P1
cost: H
---

## What

A brick whose edge lies in a loft's wall, along a stretch of the wall that
is still there, refuses its union with the loft:
`SplineCrossingUnsettled { why: Floor }` or `Exhausted`.

The pose: the square loft of half-widths 1, 1.4 and 1 at z = 0, 1 and 2
(degree 2), whole, and the brick x 0.3..1.3, y 0.5..2, z 0.5..1.5. The loft
is 1.3 wide at z = 0.5, so the brick's edge along y at (1.3, 0.5) lies in
the wall x = w(z) for y in 0.5..1.3. A brick made to the loft's width at
some height does this.

Three more like it, and both orders, are in
`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
`an_edge_lying_in_a_wall_still_there_refuses`, which goes red where one
builds. It refuses at ε 1e-9, 1e-6 and 1.37e-12.

## Why

The walk that looks for the edge's meetings with the wall
(`geom_brep::curve_face::spline_face`) reads crossings, each proved to be
one point. No box along the stretch is clear of the wall or holds one
crossing, so each goes to the floor. The refusal is right: nothing builds
the contact along a curve that this is.

`work/sectarms/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`
is the neighbour, a touch at one point.

Where the wall was cut away there, the edge meets no face and the union
builds.
