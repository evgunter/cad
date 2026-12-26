---
id: a-spirics-certificate-loses-a-fine-uncertainty-tens-of-metres-from-the-origin
kind: issue
title: A spiric tens of metres from the origin refuses STEP export at the least eps, though its spline is close enough: the certificate's own rounding is several times the spline's
status: open
opened: 2026-12-26
priority: P4
cost: M
---


Found by the review of PR 11425.

The certificate of the writer's spline (`certified_error`,
`crates/step-export/src/spiric.rs`) reads the spline and the spiric at each
cell's ends in interval arithmetic, at world coordinates. What it certifies
therefore has a floor that grows with the distance from the origin, however
many intervals are spent, and that floor is well above the distance the
spline stands at.

| | |
|---|---|
| The floor, measured | about 5.5e-15 per metre from the origin, 8 to 11 times the sampled distance |
| At 10 m, ε = 1.37e-12, measured | certifies |
| At 100 m, ε = 1.37e-12, measured | refuses, though the sampled distance is 5.7e-14 to 7.1e-14 m and `ε/4` is 3.4e-13 |
| Where 1.37e-12 is lost, extrapolated | about 60 m |
| Where 1e-9 is lost, extrapolated | about 45 km |

So a refusal here is no proof that `f64` cannot hold the curve there. It is
sound: nothing past its bound is written. The refusal's text names moving the
body nearer the origin.

**What would close it.** The differences read about a point near the edge
and not about the world's origin: the spiric's centre taken from the
spline's control points first, in arithmetic that is exact or whose rounding
is charged once, so the floor is that of one subtraction.
