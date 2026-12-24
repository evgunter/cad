---
id: an-extrusion-along-a-tilted-direction-refuses
kind: issue
title: a profile that holds an arc cannot be extruded along a direction that leans out of its normal (lily wall 3)
status: open
opened: 2026-12-23
priority: P0
cost: H
design: true
refs: [extrude-arc-walls-are-ruled-in-n-not-w, extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment]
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
an elliptic cylinder, which has no surface kind. That is the question
SPLINEWALL's `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment`
is weighing for an ellipse leg, so decide the two together.
`extrude-arc-walls-are-ruled-in-n-not-w` is the same wall inside the
tolerance the door admits today.

## Done when

Lily wall 3 builds and its probe is retired, and a leaning extrusion of
lines and arcs matches its closed-form volume (base area times height).
