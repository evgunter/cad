---
id: a-coaxial-cone-pairs-circle-has-two-closed-forms
kind: issue
title: A coaxial cone pair's circle has two closed forms: shared_curves' one-circle placement and the section value's pair of circles
status: open
opened: 2026-12-28
priority: P3
cost: E
---

Filed by `sectcone/coaxial-cones-circle`.

Two cones of two apertures on one axis meet in two circles, and the
crate places them twice, by two sets of readings:

- `crates/geom-brep/src/coaxial_cones.rs:90` `coaxial_cones_circle`, which
  step import's shared curves read (`shared_curves.rs:367`,
  `CurveKind::ConesCircle`): one circle, on the nappes a point stands
  beside, decided on `CoaxialConesRead::{Axes, MeridiansPart, Radius}`, the
  axes' miss read as one sum over the reach;
- `crates/geom-brep/src/pair_section/cones.rs:983` `coaxial_cone_circles`,
  which the section value lists: both circles, the region's window and
  ball reading which are listed, decided on
  `ConeDecision::{AxesParallel, ApertureEquality, ConesCoaxial,
  CoaxialCircleRadius}`, the coaxiality read across the tilt's swing
  over the listed circles.

They agree on every pose the rows read (the station `h = m₂c/(m₂ ∓ m₁)`
and radius `m₁|h|`), but a pose near a band edge can be coaxial on one and
not on the other. The work: one closed form both read, or the page saying
why each reader needs its own decision.
