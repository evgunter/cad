---
id: off-by-a-points-meter-arm-has-no-witness-since-the-polynomials-bounds
kind: issue
title: slit's off_by_a_point has no row whose pose refuses by its noise meter since the polynomial's bounds
status: open
opened: 2026-12-13
---


`topo`'s `boolean::slit::off_by_a_point` (`slit.rs`, the arm `conic_or_line_on` takes where the conic × quadric pose refuses by its noise meter) had one row that reached it through that refusal: `curved_carrier_rows::a_rim_the_meter_refuses_on_a_far_stored_wall_reads_off_by_a_point`, a rim beside a wall whose origin is stored `1 km` down its axis (`far_wall_and_rim`).

Since `conic/polynomial` (PR 9150) the pose reads the wall's form along the rim from the polynomial along the conic, each coefficient bounded by its own operations (`geom::Position::squared_distance`). The far origin lies along the wall's exact `z` axis, so its projection off the axis is exact and the noise meter no longer refuses: the pose answers, the door certifies both crossings within the band of the closed form `θ = ±acos(−0.2)`, and `slit` reads the rim off through them. The row is re-baselined to that (`a_rim_crossing_a_far_stored_wall_is_answered_and_reads_off`).

What is owed: a row on which the pose does refuse by its noise meter, so `off_by_a_point`'s arm is exercised again — likely a wall on a tilted axis stored far enough that the projection's rounding (`u·|d|`, linear in the stored offset, where the retired whole-turn charge was quadratic) passes the band's zero. If no such pose remains reachable at a size the session box admits, the arm is a candidate to retire with its own evidence.
