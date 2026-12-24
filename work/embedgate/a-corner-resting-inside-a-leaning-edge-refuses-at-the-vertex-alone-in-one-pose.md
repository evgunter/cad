---
id: a-corner-resting-inside-a-leaning-edge-refuses-at-the-vertex-alone-in-one-pose
kind: issue
title: A block's corner resting inside another's leaning edge, 45 degrees clear of it, refuses Departure at the vertex in one pose
status: open
opened: 2026-12-24
priority: P2
cost: C
---


## Finding

Found while measuring
`a-notch-corner-filled-in-the-faces-own-plane-is-parted-by-no-separator`:
two of 84 unions there stay refused with that shape read, at 1e-9, 1e-6 and
1e-12 alike. Measured on `embedgate/depth-floor-measure`, not on the gate's tip.

**The body.** In the plane's coordinates, over loops counter-clockwise:
- a block over `(-5, 0) (9, 0) (9, 1) (2.5, 1) (2, 0.5) (-2, 0.5) (-2, 1) (-5, 1)`,
  extruded over `-3 ≤ z ≤ 0`;
- a block over `(-7, 0.5) (2, 0.5) (3, 1.5) (-7, 1.5)`, over `0 ≤ z ≤ 1`;
- both turned by 0.37 rad about `z` and then `x`, each through
  `(0.1, 0.2, 0.3)`, and joined with the second one first.

The first block's corner `(2.5, 1)` rests in the middle of the second's
leaning edge. The refused pair is the second's face `z = 0` against the
first's face `y = 1`: the two are square to each other, share that point
alone, and leave it 45° apart. `Uncertified { Departure }` at the vertex.
The same with the first block's notch starting at `-2.0123` refuses too. The
body is embedded at rest, in the other member order, and turned by 1.234 rad
instead.

**What is known.** The refusing cells are cut `3e-16` off the vertex in the
second's chart. Three of the pair's piece pairs are signed apart there by a
plane through the vertex. The grown cell of PR 10395 and the 16ε floor of
PR 10274 do not free it. What the unparted piece pair lacks is not traced.
It is not `embedcorner/a-tied-corners-quadrant-is-presented-where-a-rounding-reads-its-side-on-the-face`,
which is about a horn with a tied curve.
