---
id: a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh
kind: issue
title: A foot on a spline at a dual projects the carrier and bounds its speed afresh every time, hundreds of times the foot's cost at f64
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found on 2026-12-23 by the lane that stopped a foot from covering its carrier (`every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled`): the same defect on the one route that lane left.

`Curve3::settle_foot` (`crates/geom/src/curves/on_carrier.rs`) searches on `self.value_view()`. At `f64` and `Interval` the view borrows the carrier, so what the spline remembers of itself (`NurbsCurve3::speed_upper_bound`, `NurbsCurve3::largest_coordinate`) is read once however many feet are taken. At a dual the view is a projected copy (`Real::view`), new for each foot, whose memos are empty. So each foot reads the whole net's speed pieces again for its reach. The scale is read again too, one pass over the net.

## Measured

Ten feet on one clamped cubic of uneven weights, `geom` at opt-level 1, on a machine running other builds:

| control points | a foot at `f64` | a foot at `Dual64` | the projection | the view's speed bound |
|---|---|---|---|---|
| 24 | 0.10 ms | 2.3 ms | 0.7 µs | 1.0 ms |
| 200 | 0.10 ms | 16.6 ms | 4 µs | 14.9 ms |
| 1500 | 0.20 ms | 84.9 ms | 40 µs | 77.5 ms |

The copy is cheap; the empty memos are the cost.

## Fix

Hold the projection with the spline, filled on first read on the terms of its other memos (nothing mutates the fields it is a function of), so its own memos last as long as the carrier. Or let a caller that reads many feet on one carrier hold the view across them. No verdict moves: the same bounds are read.

**Row:** many feet on one spline at a dual read its speed bound no more than one foot does, counted and not timed.
