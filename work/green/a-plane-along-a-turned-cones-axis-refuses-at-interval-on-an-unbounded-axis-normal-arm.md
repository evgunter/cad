---
id: a-plane-along-a-turned-cones-axis-refuses-at-interval-on-an-unbounded-axis-normal-arm
kind: issue
title: plane × cone: a plane whose normal is square to a turned cone's axis refuses at Interval (pn_axis_normal's margin reads Invalid) where f64 decides the hyperbola
status: open
opened: 2026-12-19
---


On main `289bf39827`, `plane_cone_section` at `Interval` refuses a plane
that runs along a cone's axis: its normal is square to the axis, and the
plane stands off the apex. The refusal is
`Escalated(Indeterminate { margin: Invalid, predicate: "pn_axis_normal" })`.
`f64` decides the same pair: an `OpenConic` hyperbola.

Reproduction, run by hand on main and on PR 9031's head with the same
reading:
- the cone's frame is `RigidMotion::rotation(squared(0.3, −0.7, 0.4), 1.1)`
  placed at apex `(1.25, −3.5, 7)`, half angle 0.3 or 0.6;
- the plane's normal is `0.6·u_ref + 0.8·v_ref`, and the plane stands
  0.5 or 3 off the apex;
- the reach is `Reach::of_face(apex, (2, 2), lever 4)`, with the plane and
  cone lifted to `Interval` by `Stated`.

An axis-aligned frame (axis `z`, normal `x`) decides at `Interval`, because
there `c = axis·normal` is exactly zero. Through a turned frame, `c`
encloses zero without being zero. Then `t = −δ/c`
(`crates/geom-brep/src/intersect.rs:2950` on main) is unbounded, the would-be
circle's radius `|t|·tan α` is unbounded, and its cover's lever, `arm`,
reads no enclosure (`:2951-2963`). So `Margin::levered(s, arm)`
(`:2964`) is `Invalid` before the margin `s = 1` is read, and the lane
choice escalates. It does not take the conic lane (step 4), where `f64`
goes.

PR 9031's delta-review probe counted it: on main the `Interval` lane
refuses 1,088 of 1,152 such planes that stand past the band from the
apex, at ε 1e-9. `f64` refuses 384 of them and decides the rest. A
cone cut by a plane along its axis is an ordinary body. Note that a
circle that cannot be built, an unbounded `t` included, is no candidate
for this choice, as the comment at `:2952-2953` says ("adds no reach").
The fix may be to read the arm as `extent` when `t` has no bound, or to
decide `c` against zero before the arm is formed.
