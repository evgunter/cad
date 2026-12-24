---
id: a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box
kind: issue
title: A circle's closed foot goes through atan2 and back, so over a box a point on the circle reads its gap a second-order remainder off zero
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
refs: [a-closed-foots-zero-reach-enters-its-gap-as-an-unknown]
---


Measured at `Sym<Interval>`, ε 1e-9, a box of half-width 1e-4, with the
closed foot's gap read alone (`Foot::gap_reading`,
`crates/geom/src/curves/on_carrier.rs`). A point on a circle of radius
0.5, which every member puts on it, escalates on `curve_carrier_gap`:

| case | gap reads |
|---|---|
| the radius boxed, the point at angle 0.7 | `[0, 2.6e-7]` |
| the circle fixed, the point rolling about angle 0.7 | `[0, 3.0e-8]` |
| the circle fixed, the point `(x, √(r² − x²))`, `x` boxed about 0 | `[0, 2.0e-8]` |

A point at angle 0, and a circle moved with its point, read on. The
foot's angle is an `atan2` and its point a `cos` and a `sin` of it, whose
composition the forms do not reduce, so the gap is not the zero form and
the first-order read leaves its remainder.

`Curve3::clearance`, the same distance in closed form, proves zero in the
last two cases. It does not where the radius is boxed: it reads
`[0, 4.0e-8]` there.

The pin, the placed copies and `kitchen_sink` read every gap once the closed
foot carries no bound. **Two flush discs of one radius, one turned on the other
by a boxed angle about 0.7, need it**: from a half-width of 1e-4 up the union
refuses on `CarrierRead::Gap`, which reads `[0, 8.5e-8]` there, and with the gap
in closed form it refuses at `EndpointEnd` on the same expression.
BOXFINISH has a lane on it (2026-12-24).
