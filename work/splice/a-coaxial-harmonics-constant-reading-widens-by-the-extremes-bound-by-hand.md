---
id: a-coaxial-harmonics-constant-reading-widens-by-the-extremes-bound-by-hand
kind: issue
title: harmonic_constant_as reads the extremes' values and their widest bound into a hand formula
status: open
opened: 2026-12-04
priority: P3
cost: C
---

Found by the second pass of `oneround/rounded-fields` (the sweep for a
`Rounded`'s bound combined by hand outside `geom_core::running`), shaped at
a bound copied into a local and combined later.

`geom_brep::curve_face::pose::harmonic_constant_as` (`pose.rs:2174`) reads
the first harmonic's extremes as `c0 = (lo.value + hi.value)/2`,
`a1 = (hi.value − lo.value)/2`, and hands `constant_residual_as` the spread
`a1 + noise`, `noise` the widest of the two extremes' bounds
(`FirstHarmonic::noise`, now `running::widest_bound`), at `pose.rs:2181`. The
ends it decides are `lo − noise` and `hi + noise` by hand, with the extra
rounding of the midpoint and half-swing.

What the ends should be follows from the extremes alone: the exact residual
over the turn lies between the exact extremes, each within its own bound,
so the ends are `min(lo.lower_end(), hi.lower_end())` and
`max(lo.upper_end(), hi.upper_end())` (the `min` is owed: in this arm `a1`
is in the zero band, so `hi`'s lower end can lie under `lo`'s). Those are
no wider than today's, so the change can move a `curve_face_pose_constant`
verdict toward accepting, and needs the differential that shows it. It is
splice's ground and the reading of a coaxial pose, so it was not changed
in that unit; `extremes_residual_as` already takes two ends.

Two more hand readings in the same function:

- `Margin::of(a1)` (`pose.rs:2178`) decides the half-swing coaxial on the
  extremes' values alone, with no bound: a half-swing within its bound of
  zero reads as its value does.
- `h.most() / floor` (`pose.rs:2190`), a cone's reach, divides the larger
  magnitude (with its bound, `FirstHarmonic::most`) by the floor by hand.

