---
id: a-loops-step-along-a-collapsed-side-is-found-three-ways
kind: issue
title: A loop's step along a spline chart's collapsed side is found in three places, each from its own evidence
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Filed by LATHE's `lathe/ringed-spline-face` (PR 10537), from its review.

## What

A pinned loft's wall has a whole side of its chart at one point. The wall's
loop steps along that side between two of its edges, with no edge on it. Three
readers find the step, and each asks a different thing:

- `topo::props::quad_lane::trim_rectangle` (the rectangle volume lane): two
  consecutive images hold lines on one axis at different values, and the way
  the first runs names the domain's end, where the net has a collapsed side.
- `topo::props::quad_lane::along_a_collapsed_side` (the trimmed volume lane):
  both ends stand within the band's zero of a collapsed side, in metres, and
  are certainly apart along it. It cannot ask for held lines, since a cut
  leaves images that hold none.
- `mesh::trimmed`'s `CollapsedSides::points` and `flat_points` (the mesher): a
  loop vertex is decided on exactly one side's point, and the loop's two
  copies of it are not one chart point.

They read the sides themselves from one home,
`geom_brep::chart_singularity::collapsed_sides` (the mesher through
`singular_points`). They have not been seen to disagree on a joint.

`topo::spline_trim`'s `close_gap` is no fourth: it closes every gap by a
segment and does not ask why there is one.

## Why it matters

A joint that one reader calls a step and another a vertex gives the volume and
the mesh two boundaries for one face. A corner shared by two collapsed sides
is such a place: the mesher keeps the two copies with nothing between
(`work/tesslane/a-spline-vertex-on-two-collapsed-sides-keeps-its-polygons-copies-unwalked.md`),
and the trimmed lane reads one vertex with a wide bracket. Both are sound, and
no body is known to have one.

## What would close it

The step as a property of the joint, on the lift that all three start from
(`topo::pcurves::Lift`): which side a joint runs along, if any, decided once.
