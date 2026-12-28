---
id: two-corners-within-a-zero-across-a-shallow-pair-refuse-to-fuse
kind: issue
title: Two vertices less than a zero apart at two faces that meet at a shallow angle refuse the union at an edge's end
status: open
opened: 2026-12-28
priority: P2
cost: M
---


Measured on main at 963c9442c06, ε 1e-9, `f64`.

A frustum about `y`, its base circle of radius 1 in `y = 0` and its wall 30° off
that plane (profile `(0,0), (1,0), (1 − 0.3√3, 0.3), (0, 0.3)`, revolved whole). A
slab under it, its top at `y = 0.4 ε`, with a corner at radius 1, 0.85 ε along the
rim from the rim's vertex `(1, 0, 0)`. Its other corners, as `(x, s)` with
`s = −z`: `(3, s₀), (3, 3), (−2, 3), (−2, s₀ + 0.9)`.

The two vertices are 0.94 ε apart, so they are found to be one, and the
intersection and the difference build. The union refuses in both operand orders:
`Euler(RebasedCarrier { EndpointEnd })`, margin 1.17 ε in band. The vertex kept
stands farther off the end of the other solid's edge than the two vertices stand
from each other: the slab's corner is off the wall by up to its height above the
base over the tangent of the angle between the faces, and the gap along the rim comes
on top.

Of 420 operations on such poses (gaps to 0.9 ε, the top up to 0.45 ε above the
base, the corner up to 0.2 ε off the rim), 46 unions refuse so. The same poses on a
rod, whose wall stands square on the slab, all build: 168 of 168.

**What to build.** Not decided: either the two are no one vertex where an edge of
either could not end at it, or the fused vertex stands where both edges' ends are
within the band.

**Done** when each such union builds in both orders, or refuses at the contact and
names the two vertices.
