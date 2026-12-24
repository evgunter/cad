---
id: an-extrusion-along-a-tilted-direction-refuses
kind: issue
title: a profile that holds an arc cannot be extruded along a direction that leans out of its normal (lily wall 3)
status: open
opened: 2026-12-23
priority: P0
cost: H
refs: [extrude-arc-walls-are-ruled-in-n-not-w, extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment, 10337]
---

A profile of lines, holes included, extrudes along any vector that
leaves its sketch plane (`sweeps_planes_alone` in
`crates/sweep/src/extrude.rs`; the closed forms are
`crates/sweep/tests/a_profile_of_lines_extrudes_along_any_lean.rs`). What
is left is a profile that holds an arc, in any loop: along a vector with
a decided part in the sketch plane it refuses
`ExtrudeError::ObliqueExtrusion`. The tour pins it as lily wall 3, "tilt a
leaf out of its own plane the cheap way" (`demos/tour/src/lily.rs`,
`wall(3, …)`): the leaf is two arcs.

## What it takes

An arc leg's wall is a cylinder only along the normal; along a lean it is
an elliptic cylinder.
`extrude-arc-walls-are-ruled-in-n-not-w` is the same wall inside the
tolerance the door admits today.

## Done when

Lily wall 3 builds and its probe is retired, and a leaning extrusion of
lines and arcs matches its closed-form volume (base area times height).

## Decided (Ev, PR 10337), and what the build has to watch

An elliptic cylinder is a surface kind (`[surfaces]`), and circular against
elliptic is a choice of form that never refuses in band.

- The kind is held by its right section: a frame and two semi-axes. One
  mint serves the extrusion of a circular arc, the extrusion of an ellipse
  arc and STEP's `SURFACE_OF_LINEAR_EXTRUSION`.
- Every wall is ruled along the vector as it is written. The obliquity
  reading and `ObliqueExtrusion` go, which closes
  `extrude-arc-walls-are-ruled-in-n-not-w`. A vector in the sketch plane is
  `DegenerateExtrusion`, and there is no largest lean.
- A wall is stored as circular only where a circular cylinder stands in for
  it to within ε over the whole wall, its tangent joints included. The mean
  radius halves what the rims stand off by. If no reading leaves every edge
  certified and a smooth joint with a plane smooth, the question goes back
  to Ev. Test at a difference of semi-axes just under ε, on an obround.
- No reader divides by the difference of the semi-axes. Merging two faces
  compares the quadratic form of the section and not its axes, whose
  directions mean nothing on a nearly round one.
- A row at `Dual` seeds the lean at 0.
- The argument at `rim_refused` has to be made again.
