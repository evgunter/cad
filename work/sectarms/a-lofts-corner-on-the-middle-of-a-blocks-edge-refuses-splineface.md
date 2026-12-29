---
id: a-lofts-corner-on-the-middle-of-a-blocks-edge-refuses-splineface
kind: issue
title: A boolean where a loft's corner rests on the middle of a block's edge refuses EdgeInFace SplineFace
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Two everyday cuts refuse `EdgeInFace { SplineFace }`, the same at ε 1e-9,
1.37e-12 and 1e-6, on the head of PR 11663:

- the waist (squares of half-widths 1.4, 1 and 1.4 at `z` 0, 1 and 2, degree 1)
  less the square bore of half-width 1 through it, whose four edges each pass a
  corner of the waist's ring;
- the block `x` and `y` −3 to 1.4, `z` −1 to 3, less the frustum of half-widths
  1 and 1.4 at `z` 0 and 1, whose widest corner rests on the block's edge.
  Less the belly (1, 1.4, 1) it refuses alike.

In each a vertex-on-edge record rests the loft's corner on the middle of the
block's edge. `boolean::slit::riders` takes that record as naming a crossing
and asks the edge of every face at the corner, two of them spline walls.
`carrier_on_surface` does not read a line against a spline face, and
`walls_inside` finds both the edge's faces on the wall's material side at that
corner, so `holding` refuses. The edge lies in neither wall: it meets each at
the one point.

The waist less a block over its corner (`x` and `y` from 1), where the block's
edge passes the corner too, builds at its closed form, 11.52.

A cure shows the edge clear of the wall but for the corner, as the wall's
control points against a plane through the edge would.
