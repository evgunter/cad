---
id: a-flat-between-two-slots-of-a-ball-refuses
kind: issue
title: A flat milled on a ball between a slot above it and one below it refuses, unless the seam runs through the flat
status: open
opened: 2026-12-26
priority: P1
cost: M
---



## What a user meets

A ball with a slot above and a slot below, each as wide as the flat or wider, less
a flat milled between the two. All four ops refuse:

> the Boolean cannot be sure whether one lies inside the other (the cut's meridian
> joins two loops of the sphere face)

## Measured

`f64`, the default ε, on main and with ORBIT's
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune` cured,
alike. Found by the review of PR 11398 (`both44_arms_1` of
`review-probes/ball-wedge-11306/gen13.py 70 21`, on the branch
`doors/lists-keep-their-entries-review`): slots of 64 degrees over heights 0.486 to
0.536 and the same below, and a flat 0.9 from the centre, with the seam at 23 and
at 120 degrees.

## The cause

The flat's circle crosses no edge, so `boolean::ops::apply_cut_ins` cuts the ball
along the meridian through the circle. The nearest boundary below the circle is one
slot's and the nearest above is the other's, so the cut would run from one hole to
another. A `mef` divides a face along a chord of one loop. A chord between two
loops joins them and divides nothing (`mekr`), so the circle is crossed at one cut
and the face stays one piece, which neither the re-entry nor the closing is known
to take.

The cut has to join two holes. It takes another meridian where one passes beside
a slot, and here both are wider than the circle. The refusal is held by `sweep`'s
`a_flat_between_two_slots_of_a_ball_refuses`.

## Done when

It builds, with the volumes of the same cut turned onto the seam.
