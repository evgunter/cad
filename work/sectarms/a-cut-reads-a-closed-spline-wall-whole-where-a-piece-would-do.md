---
id: a-cut-reads-a-closed-spline-wall-whole-where-a-piece-would-do
kind: issue
title: A cut of a spline wall that goes all the way round takes three times what it takes on the same surface in four walls
status: open
opened: 2026-12-26
priority: P1
cost: H
---


Filed by SPLINEWALL, whose revolved splines are to be one closed wall
(`the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`).

## Measured

On `splinewall/ovoid-probe`: a wall of revolution clear of its axis, one C¹
net of degree 4 on four spans, unweighted meridian, `f64`, ε 1e-9, release,
four cores with about one of them taken. Seconds, two runs each.

| | one wall | the same net cut at its joints into four walls |
|---|---|---|
| cut by a plane through the axis | 29–36 | 9.4–10.3 |
| a brick cut into the side | 40–44 | 15.4–15.7 |
| volume | 8.4–10.3 | 3.5–4.2 |

## Where the time goes

By stack samples, 45 on the cut and 50 on the brick:

- **The cut.** Half are in `spline_implicit::whole_read`, which reads the
  plane's section of the whole wall. 20 of 45 are in one call under it,
  `carrier_image::standoff`: it searches the wall for its distance from a
  point after an attempt at an image has stopped. The four-wall run has no
  sample there. That the seam is what stops the image is a guess.
- **The brick.** 21 in the same reading, 22 in certifying fitted curves on the
  chart (`carrier_chart_round`). The four-wall run spends its time in the
  same two places, and less of it.
- **The volume** takes no more processor time than on four walls. One face runs
  on one thread.

## Done when

The one wall costs about what the four do.
