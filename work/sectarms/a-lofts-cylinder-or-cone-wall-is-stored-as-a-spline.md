---
id: a-lofts-cylinder-or-cone-wall-is-stored-as-a-spline
kind: issue
title: A loft's wall that is a cylinder or a cone is stored as a spline
status: open
opened: 2026-12-24
priority: P1
cost: M
---


A loft through two circles, or through arcs of one angle about one axis, has
walls that are cylinders or cones, and stores them as NURBS. DESIGN
`[surfaces]` stores an analytic kind as what it is. Ev, on PR 10347
(2026-12-24): "supporting cylinders and cones in the same way should be at
least P1".

Owed: the loft reads the kind off the sections that the wall joins, by a
margin, at every scalar, as `a-lofts-flat-wall-is-stored-as-a-spline` does for
planes; in the band the wall stays a NURBS. Pose both for one reading, so that
a kind is added in one place. The edges and the chart images of such a wall
follow its kind. STEP import already promotes these patches
(`recognize.rs`): find what the two can share.
