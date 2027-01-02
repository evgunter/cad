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

## The search is waste, and dividing the wall is the rest (2026-12-26)

Timed with `standoff` answering the band's far edge at once, the bound that it
already falls back to. The trial is the file
`crates/step-import/tests/ovoid-standoff.patch` on `splinewall/ovoid-probe`.
Seconds, two runs each, on a shared machine. "Of the cubic" is one wall of
degree 3, read from STEP.

| | today | search off | the same net in four walls | of the cubic, search off |
|---|---|---|---|---|
| cut through the axis | 28–36 | 20–22 | 10–13 | 11–13 (20 with it) |
| a brick cut into the side | 40–49 | 37–41 | 16–19 | 33–40 |

- **The search** works out how far off the wall a failed attempt stood, for the
  refusal that carries the distance (`ImageRefusal::OffWall`). Every volume is
  the same without it. Three callers ask it: where nobody reads the distance it
  can be left out, and no caller's verdict changes. This is easy, and worth
  about a third of the cut.
- **The brick** gains nothing clear from that. 24 of its 50 samples read a plane's
  section of the whole wall, or of what is left of it, for each of the brick's
  planes. Four faces let a plane skip the ones whose boxes it does not meet. So
  the reader should divide a wall at its knots for itself and leave out the
  pieces that the pair's boxes do not meet. The faces do not change.
- **Everything runs on one thread**, the volume too, where four faces run on
  four.

Ev asked on PR 11452 how far this gap closes, and may decide whether the kernel
cuts such walls for speed by it.

## Done when

One wall costs about what the same net in four walls does.
