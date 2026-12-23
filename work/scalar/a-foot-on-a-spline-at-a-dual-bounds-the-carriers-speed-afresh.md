---
id: a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh
kind: issue
title: A foot on a spline at a dual projects the carrier and bounds its speed afresh every time, hundreds of times the foot's cost at f64
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
pr: 10020
---

Found on 2026-12-23 by the lane that stopped a foot from covering its carrier (`every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled`): the same defect on the one route that lane left.

`Curve3::settle_foot` (`crates/geom/src/curves/on_carrier.rs`) searches on `self.value_view()`. At `f64` and `Interval` the view borrows the carrier, so what the spline remembers of itself (`NurbsCurve3::speed_upper_bound`, `NurbsCurve3::held_scale`) is read once however many feet are taken. At a dual the view is a projected copy (`Real::view`), new for each foot, whose memos are empty. So each foot reads the whole net's speed pieces again for its reach. The scale is read again too, a cover of the whole carrier where a bracket is posed.

## Measured

Ten feet on one clamped cubic of uneven weights, `geom` at opt-level 1, on a machine running other builds:

| control points | a foot at `f64` | a foot at `Dual64` | the projection | the view's speed bound |
|---|---|---|---|---|
| 24 | 0.10 ms | 2.3 ms | 0.7 µs | 1.0 ms |
| 200 | 0.10 ms | 16.6 ms | 4 µs | 14.9 ms |
| 1500 | 0.20 ms | 84.9 ms | 40 µs | 77.5 ms |

The copy is cheap; the empty memos are the cost. (Taken where the scale was a pass over the net; a cover per foot is on top.)

**PR 9203 caused it.** Before it a foot was polished at the scalar itself and read neither the view nor a speed bound. Ten feet, `geom` at opt-level 1:

| control points | `78165e506`, `f64` | `78165e506`, `Dual64` | PR 9203's merge `7e6ff5b63`, `f64` | the merge, `Dual64` |
|---|---|---|---|---|
| 24 | 5.9 µs | 4.2 µs | 0.11 ms | 2.0 ms |
| 200 | 3.5 µs | 3.3 µs | 0.30 ms | 12.6 ms |
| 1500 | 3.4 µs | 3.4 µs | 1.7 ms | 87.7 ms |

## Fix

Hold the projection with the spline, filled on first read on the terms of its other memos (nothing mutates the fields it is a function of), so its own memos last as long as the carrier. Or let a caller that reads many feet on one carrier hold the view across them. No verdict moves: the same bounds are read.

**Row:** many feet on one spline at a dual read its speed bound, and cover it, no more than one foot does, counted and not timed.

## Measured with the view held (2026-12-23)

The first fix: `NurbsCurve3` and `PeriodicNurbs3` hold their projection, and `Curve3::value_view` hands it out, so every reader of a carrier's view shares it. Ten feet on one curve, `geom` at opt-level 1, on an idle machine, the three trees built and run there in turn (the middle one of three runs, each a median or mean over 15 curves). The mean of ten feet, a foot:

| carrier, control points | `78165e506`, `Dual64` | main `4385e6c4672`, `Dual64` | held, `Dual64` | held, `f64` |
|---|---|---|---|---|
| clamped, 24 | 3.4 µs | 1.06 ms | 0.18 ms | 0.18 ms |
| clamped, 200 | 3.4 µs | 9.2 ms | 0.98 ms | 0.97 ms |
| clamped, 1500 | 4.3 µs | 75 ms | 7.2 ms | 7.2 ms |
| periodic, 24 | 4.2 µs | 0.91 ms | 0.20 ms | 0.19 ms |
| periodic, 200 | 5.6 µs | 6.4 ms | 0.73 ms | 0.73 ms |
| periodic, 1500 | 6.0 µs | 51 ms | 5.1 ms | 5.2 ms |

The first of the ten, and each of the nine after it:

| carrier, control points | first, held, `Dual64` | later, `78165e506`, `Dual64` | later, main, `Dual64` | later, held, `Dual64` | later, held, `f64` |
|---|---|---|---|---|---|
| clamped, 24 | 1.1 ms | 2.7 µs | 1.05 ms | 86 µs | 82 µs |
| clamped, 200 | 9.1 ms | 2.8 µs | 9.2 ms | 57 µs | 52 µs |
| clamped, 1500 | 71 ms | 3.5 µs | 74 ms | 79 µs | 74 µs |
| periodic, 24 | 0.82 ms | 3.6 µs | 0.91 ms | 126 µs | 120 µs |
| periodic, 200 | 6.4 ms | 4.2 µs | 6.4 ms | 76 µs | 71 µs |
| periodic, 1500 | 51 ms | 3.9 µs | 50 ms | 101 µs | 96 µs |

A dual's foot now costs what an `f64` foot does, and 4 to 6 µs. It is still far from `78165e506`'s cost, as an `f64` foot is, for two reasons:

- **The first foot on a curve value** bounds the net's speed and covers it, which a foot at `78165e506` read neither of. This grows with the net, and is paid once.
- **Each later foot** takes PR 9203's search and bracket, 46 to 66 readings of a clamped carrier at 1.3 µs each, where the whole foot took 3 to 4 µs. This does not grow with the net.

About half of each is computed and dropped, at every scalar: `a-spline-foot-computes-a-speed-floor-and-second-derivatives-that-it-drops`.

## Closed by PR 10020 (2026-12-23)

`NurbsCurve3` and `PeriodicNurbs3` hold their projection, filled on first read, and `Curve3::value_view` hands it out at a dual. So a foot at a dual reads the memos that the last one filled, and costs what it does at `f64` plus 4 to 6 µs. `SplineArc` in `crates/topo/src/ring_path.rs` had copied its net for each wall path, at every scalar, and takes its carrier's view now. No answer moved.

What is left of a foot's cost is the same at every scalar: `a-spline-foot-computes-a-speed-floor-and-second-derivatives-that-it-drops` (P3).
