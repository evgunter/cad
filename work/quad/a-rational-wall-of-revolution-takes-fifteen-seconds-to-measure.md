---
id: a-rational-wall-of-revolution-takes-fifteen-seconds-to-measure
kind: issue
title: A rational spline wall of revolution takes 15 seconds to a minute to measure, where the same net unweighted takes one
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall. Seconds of the volume at `f64`; the runs marked * shared the machine
with two others and are up to twice too long.

| body, four walls | rational meridian | the same polygon, weights 1 |
|---|---|---|
| egg (two cubic spans, C¹) | 15 (28*) | 1.0 |
| a wall clear of the axis | 7.5* | 1.2 |
| spheroid of aspect 1.6 (one cubic span) | 73*, stopped at the work budget | not run |

Both nets are rational around the turn, so what differs is the weights along
the meridian. At a twentieth of the size the egg takes 1.4 s. Not traced.
Every value holds its closed form. A Boolean on the egg measures its result
too, which adds up to a minute.

Filed by SPLINEWALL.
