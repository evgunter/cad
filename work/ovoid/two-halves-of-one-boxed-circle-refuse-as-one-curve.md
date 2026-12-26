---
id: two-halves-of-one-boxed-circle-refuse-as-one-curve
kind: issue
title: The two halves of a circle with a boxed centre or radius refuse on whether they are one curve
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-26
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

**Measured**, at `Sym<Interval>`: a circle as two half arcs, its centre and
radius boxed by 1e-6 or more. `seg` proves the two carriers one circle by
symbol and reads the two joints. The instance refuses on
`EdgePairPose::OneCurve`.

It is the only pair of `recorded_directions`' loops on which the two differ:
the row is `a_circles_radials_are_exactly_plus_and_minus_x_over_a_box`.

**Closes when** the instance reads those halves as one curve with two joints,
and that row lists no difference (`KNOWN` in
`crates/profile/tests/recorded_directions.rs`).

**Closed 2026-12-26.** Main reads a run off its length (`curve_pair::arcs_run`), and
with it merged the two halves agree with `seg` at ε 1e-9, 1e-6 and 1.37e-12.
The list is empty.
