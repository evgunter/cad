---
id: radius-headroom-on-a-spline-support-builds-its-margin-from-poison
kind: issue
title: blend: fillet3_radius_headroom on a spline support face whose ball lies on its outer side builds its margin from a poison arm
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P3
cost: E
---


Found by SPLICE's sweep for the klein wall 3 fix
(`work/splice/main-red-klein-wall-3-escalates-an-invalid-pierce-margin.md`),
whose defect was a charge lever read from
`geom_brep::min_radius_of_curvature` on a spline, which is poison.

`sweep::blend::battery`'s radius-headroom predicate
(`crates/sweep/src/blend/battery.rs`, the `RadiusHeadroom` check) reads
`arm = geom_brep::min_radius_of_curvature_toward(s, p, side)` and builds
`radius·(1 − radius/arm)`. For `Surface::Nurbs` and `Surface::Approx`
the `Outer` side is poison by contract
(`crates/geom-brep/src/implicit.rs`, `min_radius_of_curvature_toward`),
so a support spline whose ball lies on its outer side classifies a
non-number and refuses `RadiusHeadroom` with an `Invalid` margin,
rather than a refusal saying the spline's bend toward the ball is not
bounded (or a bound read from the chart's certified arm, as the
boolean's pierce lane reads one).

Not reproduced on a body; read from the code. Whether any blend
request reaches a spline support face with that convexity today is
the first thing to check.

## Done when

- The predicate refuses a spline support's unbounded bend by name, or
  reads a certified bound for it, with a row pinning it; no margin is
  built from poison.

## Closed (2026-12-24, tracker clean-up): moot

No request takes a spline support to this predicate. Every arm of the blend table is between planes, spheres, cylinders and cones (`ARM_ROSTER`, `crates/sweep/src/blend/battery.rs`), and a link outside it refuses when its arm is classified, before predicate 1 runs. The row had not found a request that reached it either. An arm for a spline support would owe the bound then.
