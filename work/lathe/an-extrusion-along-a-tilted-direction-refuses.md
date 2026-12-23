---
id: an-extrusion-along-a-tilted-direction-refuses
kind: issue
title: a profile cannot be extruded along a direction that leans out of its normal (lily wall 3)
status: open
opened: 2026-12-23
priority: P0
cost: H
design: true
refs: [extrude-arc-walls-are-ruled-in-n-not-w, extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment]
---

`extrude` along a vector that is not the sketch's normal refuses
`ExtrudeError::ObliqueExtrusion` (`crates/sweep/src/extrude.rs`). The tour
pins it as lily wall 3, "tilt a leaf out of its own plane the cheap way"
(`demos/tour/src/lily.rs`, `wall(3, …)`). The refusal says it was
deferred past M2, and no row held it.

## What it takes

A straight leg's wall is a plane either way. An arc leg's wall is a
cylinder only along the normal; along a lean it is an elliptic cylinder,
which has no surface kind. That is the question SPLINEWALL's
`extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment`
is weighing for an ellipse leg, so decide the two together.
`extrude-arc-walls-are-ruled-in-n-not-w` is the same wall inside the
tolerance the door admits today. All-line profiles need no new surface
and could go first.

## Done when

Lily wall 3 builds and its probe is retired, and a leaning extrusion of
lines and arcs matches its closed-form volume (base area times height).
