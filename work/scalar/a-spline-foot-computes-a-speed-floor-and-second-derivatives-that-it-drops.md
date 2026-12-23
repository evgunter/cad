---
id: a-spline-foot-computes-a-speed-floor-and-second-derivatives-that-it-drops
kind: issue
title: A foot on a spline computes the net's speed floor, and a second derivative at each residual, and uses neither
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Found on 2026-12-23 by the lane that made a dual's spline hold its value view (`a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh`), as what is left of a foot's cost once nothing is read twice. It is the same at every scalar.

- **The first foot on a curve value computes the speed floor as well as the sup.** The search reads the sup alone (`Reads::speed_hi`, through `Curve3::speed_hi_between_at` in `crates/geom/src/places.rs`), but `carrier_speed::speed_between` answers the pair, and on a spline each half is a pass over the net (`NurbsCurve3::speed_lower_bound`, `NurbsCurve3::speed_upper_bound`).
- **Every residual of the search computes `C″`.** `one_foot::search`'s `read`, `residual_at` and `posed`'s `gap` take `Reads::jet`, whose second derivative is a basis pass of its own (`Curve3::jet_at`), and use the point and the first derivative. Only the slope at a bracket's ends reads `C″`.

## Measured

`geom` at opt-level 1, `f64`, one clamped cubic of uneven weights, medians of 15, on an idle machine:

| control points | the floor | the sup | the cover | a jet | its point and `C′` alone | jets a foot |
|---|---|---|---|---|---|---|
| 24 | 0.47 ms | 0.50 ms | 0.03 ms | 1.3 µs | 0.45 µs | 60 |
| 200 | 4.4 ms | 4.7 ms | 0.19 ms | 1.3 µs | 0.45 µs | 46 |
| 1500 | 38 ms | 41 ms | 1.5 ms | 1.3 µs | 0.47 µs | 66 |

So about half of the first foot on a curve value (1.1, 9 and 71 ms), and by these numbers more than half of every later one (52 to 82 µs), goes to readings that nothing uses.

## Fix

A sup-only reading for a caller that wants the sup, and a point-and-first-derivative read beside `Reads::jet`.
