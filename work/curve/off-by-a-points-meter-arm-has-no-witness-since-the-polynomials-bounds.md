---
id: off-by-a-points-meter-arm-has-no-witness-since-the-polynomials-bounds
kind: issue
title: slit's off_by_a_point has no row whose pose refuses by its noise meter since the polynomial's bounds
status: open
opened: 2026-12-13
priority: P3
cost: E
---


`topo`'s `boolean::slit::off_by_a_point` (`slit.rs`, the arm `conic_or_line_on` takes where the conic × quadric pose refuses by its noise meter) had one row that reached it through that refusal: `curved_carrier_rows::a_rim_the_meter_refuses_on_a_far_stored_wall_reads_off_by_a_point`, a rim beside a wall whose origin is stored `1 km` down its axis (`far_wall_and_rim`).

Since `conic/polynomial` (PR 9150) the pose reads the wall's form along the rim from the polynomial along the conic, each coefficient bounded by its own operations (`geom::Position::squared_distance`). The far origin lies along the wall's exact `z` axis, so its projection off the axis is exact and the noise meter no longer refuses: the pose answers, the door certifies both crossings within the band of the closed form `θ = ±acos(−0.2)`, and `slit` reads the rim off through them. The row is re-baselined to that (`a_rim_crossing_a_far_stored_wall_is_answered_and_reads_off`).

What is owed: a row on which the pose does refuse by its noise meter, so `off_by_a_point`'s arm is exercised again — likely a wall on a tilted axis stored far enough that the projection's rounding (`u·|d|`, linear in the stored offset, where the retired whole-turn charge was quadratic) passes the band's zero. If no such pose remains reachable at a size the session box admits, the arm is a candidate to retire with its own evidence.

## What the arm reads (review 9150 r1, delta)

`off_by_a_point` (`crates/topo/src/boolean/slit.rs:2346`) reads
`geom_brep::curve_face::pose::conic_quadric_noise` as a bound on the error
of an independent reading: `geom_brep::implicit::implicit_residual` at
an evaluated point of the carrier. That noise is the pose's meter: on the
zero lane the first degree's extremes' bounds plus the second harmonic's
remainder (`pose.rs`, `lane_noise`), a bound on the form's extremes, not
on another evaluation's rounding at a point. PR 9150 also changed what
that noise is (the extremes read in running arithmetic, the remainder
folded exactly), so whatever the arm held before is not what it holds
now. Whoever gives the arm a witness owes it a bound on the residual it
actually reads, or retires the arm.

Banded 2026-12-24 (tracker clean-up): P3, an arm no row reaches.

Since 2027-01-02 the arm serves a cone alone: a conic's pose against a sphere or
a round wall has no noise meter. So the witness owed is a conic beside a cone,
and the arm retires with unit U3 of `site-rounding-charges-owed-a-re-posing`.
