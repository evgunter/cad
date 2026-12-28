---
id: a-splines-proved-speed-enters-t-as-a-constant
kind: issue
title: A spline's proved speed bound enters T by from_f64, as a constant
status: open
opened: 2026-12-26
priority: P3
cost: M
---


`crates/geom/src/carrier_speed.rs`, `greatest`: a clamped spline's speed
bound is proved at `Interval` and kept as an `f64`
(`NurbsCurve3::proved_speeds`), and `ProvedSpeed::sup` and `sup_between`
enter it by `Real::from_f64`, for the `SupSpeed<T>` that every other carrier
answers. `crates/geom-core/README.md`'s DL5.2 says that a bound is decided at
`f64` or is an allowance of a margin, and never becomes a `T`.

No wrong answer is known. In a symbolic session the net is read over its
box, so the bound holds at every member, and the number then reads as a
constant of the model, which a bound is not. At a dual its tangent is zero.

The readers are `crates/geom-brep/src/chart_singularity.rs` (`sampled_near`,
`step_bound`, both in arithmetic at `T`) and `step-import`'s
`Ray::reach_on`, which is at `f64`.

`a-screw-walls-certified-bounds-enter-as-t` is the same debt for a screw's
wall.

A spline chart's least radius of curvature along an edge enters the same way
(`crates/geom-brep/src/curve_pair/on_face.rs`, `least_radius`): it says how
short a part of the edge is read across at a time.

## Done when

The three readings take the bound as a bound (`geom_core::SupSpeedEnds`), or
DL5.2 says why it may enter.
