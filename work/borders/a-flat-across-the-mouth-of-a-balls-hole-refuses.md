---
id: a-flat-across-the-mouth-of-a-balls-hole-refuses
kind: issue
title: A flat milled across the mouth of a ball's hole refuses, unless the ball's seam runs through the flat
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
branch: borders/ring-through-a-wall
---


## What a user meets

A ball of radius 1, one full revolve, with a hole in its side, less a flat cut
straight across the hole's mouth. All four ops refuse:

> null face has a side-mixed section loop: its two copies do not read as one
> above and one below

## Measured

`f64`, the default ε, on main as of PR 11306 and with ORBIT's
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune` cured,
alike. Azimuths are from the seam. The flat's plane stands 0.953 from the axis,
square to azimuth *a*. The hole is a sector from radius 0.5 out.

| Hole | *a* | Result |
|---|---|---|
| azimuth *a* - 5 to *a* + 5, height -0.1 to 0.1 | 0, 8, 17, 352 | builds |
| the same | 25, 60, 63, 75, 90, 130, 180, 240, 300 | refuses |
| azimuth *a* - 5 to *a* + 5, height 0.12 to 0.2 | the same two lists | the same |
| azimuth *a* + 3 to *a* + 9, height -0.05 to 0.05 | all thirteen | builds |

The flat's circle reaches 17.6 degrees to each side, so *a* builds where the seam
runs through the circle.

## The cause

Where no edge crosses the circle, `boolean::ops::apply_cut_ins` cuts the ball
along the meridian through the circle's middle. That meridian runs into the hole
here, so the cut is refused and swallowed (`cut_in_made`), and the op goes on
without one. A meridian through the circle beside the hole crosses it as well,
which nothing tries. A hole as wide as the circle, or one that every such
meridian meets, would still want another answer.

## Done when

The table builds, and a hole that every meridian of the circle meets builds or
refuses in the words of its own cause.

## Done (2026-12-29)

Where the circle's own meridian does not take the cut, others are tried, in one
fixed order: nine turns about the axis, and six at quarters of the circle's own
half-width, so that a small circle has some (`interior_cuts::meridian_turns`,
`apply_cut_ins`). The first that takes it is the cut, and the closing deletes it
again. The table builds, and so does a round hole there, and one whose edge lies
on the middle. Row: `sweep`'s `a_flat_across_the_mouth_of_a_balls_hole_builds`.

A hole that every meridian of the circle meets does not reach this when it leaves
the circle, since its edges then cross the circle. Two slots, one above the
circle and one below, still refuse: `a-flat-between-two-slots-of-a-ball-refuses`.
