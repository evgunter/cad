---
id: a-hole-that-just-touches-a-balls-seam-or-the-cuts-meridian-refuses
kind: issue
title: A round hole that just touches a ball's seam refuses its own drilling, and one that just touches the meridian of a later cut refuses that cut
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found while running the table of
`work/borders/a-flat-on-a-ball-with-a-round-hole-refuses-unless-the-seam-runs-through-the-flat.md`
at four poles.

## What a user meets

A hole whose radius is its offset from the ball's middle: radius 0.2, axis 0.2 above the centre. Those
are round numbers, and the hole then touches the plane through the ball's middle exactly. Where the
ball's seam, or the meridian that a later cut is made along, lies in that plane, the operation refuses
as undecided. The same hole 0.0001 higher builds.

P1: a plain part on round numbers. Turning the ball's poles is the way round it.

## Measured

`f64`, at ε 1e-9, 1e-6 and 1.37e-12 alike, on main at 0a429e6f53a and at 5873a9d0559 with PR 11525 merged. The unit
ball about the origin, less a peg of radius 0.2 from 0.5 to 1.5 along `x` at `y` = 0.2, the peg turned
about `y` by an azimuth.

**The seam.** The ball poled on `z` with its seam at `x > 0`, the peg at 0, 5, 15, 40, 60 or 280 degrees:
the drilling refuses

`CurvedPierceEscalated { edge: <the ball's seam>, asked: { decision: ArcCylinderRoots, .. } }`

its margin 1.7e-9 to 2.7e-9 at ε 1e-9. At 180 degrees, clear of the seam, it builds, and so does every one of
these at radius 0.19 (read at 1e-9) but the peg at 0 (that one is
`work/sect/a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord.md`).

**The meridian of a later cut** (read with PR 11525, without which a spline edge there refuses first).
The ball poled on `x`, drilled at 140, 160 or 40 degrees, builds; then a flat 0.95 from the middle, 100
degrees round from the hole, refuses in all four operations:

`Escalated(AskedReading { decision: Sphere(CutIn), .. })`

its margin 2.5e-9 at ε 1e-9.

With the axis at 0.2001, 0.201 or 0.21 a pose of each kind builds, its solids passing tier 3′ (read at ε 1e-9).

## The cause

Not traced. Each reads the count of an edge's meetings with a curve it touches, which is a double root.
A cut has a choice that the drilling has not: any meridian that the section crosses will do.

## Beside it

The ball poled on `x` and the peg at 0 or 180 degrees puts the hole's edge through the pole itself, and
refuses `ResultInvalid { NoGeneralLane { chart: Sphere, carrier: Nurbs, gap: Pose } }`. It is another cause:
`work/pcert/the-pose-gap-cannot-tell-through-the-singular-set-from-beside-it.md`.

## Done when

The hole drills at every one of those azimuths, and the flat is cut in every operation, with the volumes that the ball poled
on `y` gives (4.129816784 for the drilled ball).
