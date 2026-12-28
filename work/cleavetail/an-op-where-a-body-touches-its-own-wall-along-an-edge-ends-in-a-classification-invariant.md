---
id: an-op-where-a-body-touches-its-own-wall-along-an-edge-ends-in-a-classification-invariant
kind: issue
title: An op at an edge where a body touches its own wall refuses ClassificationInvariant, two edges touching along a line read at other than their two ends
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: cleavetail/touch-own-wall
---


Found beside PR 11305 (SCALAR), whose merge base `188a3a73f57` answers the same.
At ε 1e-9:

`ClassificationInvariant { what: "two edges touching along a line are read at
other than their two ends" }` (`touch_rows`, `crates/topo/src/boolean/mod.rs`)

names a kernel fault, and planar solids reach it through the public ops.

## A small body that does

By unions, upright, `z` from 0 to 1: the box `[-3, 3] × [0, 3]`; the prism over
(0, 0), (-0.5, -2), (0.5, -2), whose upright edge at the origin lies on the box's
wall `y = 0`; and the prism over (-1, -3), (4, -3), (4, 1), (2.5, 1), (2.5, -2),
(-1, -2), which ties the two into one solid. It has volume 28 and three records,
and passes `validate_pseudomanifold`.

Unite it with the prism over a triangle with one corner at the origin and two
sides of 0.9 m, 30 degrees apart, the first at 15 degrees from `+x`, `z` from 0.4
to 1. Its upright edge at the origin runs along the touch.

Over 24 such angles, three widths (30, 45, 90 degrees), four heights and both
unions, the cut and the meet, 132 of 1,152 ops refuse so. The same tools on a
box's corner, on an L's reflex corner, and on two boxes that touch along an edge
at the origin (tied by a third) refuse so in none of 3,456. So what it takes, in
what was tried, is an edge of the body **inside its own wall**. The volumes of the
ops that built were not checked in this count.

## A second scene, of the review of PR 11305

A block, two posts, a slab and a bar, united in the order `[4, 2, 3, 0, 1]`
(the bar, the second post, the slab, the block, the first post). Outlines are
(x, y, bulge of the side that starts there); `z` last:

- block: (-1.6, -2, 0), (1.4, -2, 0), (1.4, 0, 0.2), (0, 0, -0.2), (-1.6, 0, 0); 0 to 1
- post: (0, 0, 0.3), (-0.5208064568450932, -0.09392751248036016, 0.2), (-0.44831743777334526, -0.2811996054062502, -0.15); 1 to 1.4
- post: (0, 0, 0), (-0.1363798040859566, -0.3083524764549749, 0), (0.007528603658912176, -0.33708162338725434, 0); 1 to 1.4
- slab: (-1.2, -0.5, 0), (-0.7, -0.5, 0), (-0.7, 0, 0), (0.7, 0, 0), (0.7, 0.8, 0), (-1.2, 0.8, 0); 1 to 1.2
- bar: (-1.241499497316264, -1.2768687649941353, 0), (-0.29140693930923256, 0.11172805055460287, 0), (-0.4284079446767046, 0.20546558054287323, 0), (-1.378500502683736, -1.1831312350058647, 0); 0.47 to 1.63

The post before the block stands with its edge at the origin on the slab's wall
`y = 0`, which is the same touch. That it is the same fault is by reading.

## Not known

Why the record is read at other than two vertex pairs was not traced.
`a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6`
(closed) met the same sentence of two short rods.
