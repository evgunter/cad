---
id: a-merged-rim-edge-no-longer-says-which-plane-cut-it
kind: issue
title: An edge left inside one wall by a merge no longer says which surface cut it, so a spline's direction at a corner is read off its fit
status: open
opened: 2026-12-29
priority: P2
cost: H
refs: [a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim]
---


## What

A pocket's rim is described as the `Intersection` of the wall and the plane
that cut it. Where the pocket is filled again and the rim stays, both sides are
one wall, and the edge is described again as a `Chart` image in it
(`geom_brep::ChartCurve`): the surface, the image and the wrap flag. The plane
is gone, and with it the one reading of the edge's direction at its ends that
rests on no fit, the two surfaces' normals there.

The join asks at such a rim's corners whether two edges run on into each other
(`edge_join::spline_corner`). A line's and a conic's direction is exact. A
spline's is read off the fit, whose certificate bounds where it lies and not
which way it runs. So the reading assumes that the true curve has the fit's own
form, its degree and weights, over the fit's last span
(`edge_join::Stretch::leaves`).

## What follows where the assumption fails

Two edges of one curve read as a definite corner. The vertex is joinable, stays
and is not named by check 11. The body is right: its volume, faces and edges are
where they should be, and one edge is drawn in two. No pose is known.

## Cure

The edge keeps the pair that cut it through the fuse, beside its image in the
one wall, and its direction at an end is read from the two surfaces' normals,
as every other section's is. The assumption and its arm then go.

## Done when

`spline_corner` reads no direction off a fit whose edge was cut by a known pair.
