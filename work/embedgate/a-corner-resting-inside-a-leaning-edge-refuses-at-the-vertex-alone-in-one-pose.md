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

**What was ruled out.** The grown cell of PR 10395, the 16ε floor of PR 10274
and `embedgate/a-vertex-tied-inside-an-edge` (021a12da001) do not free it.

## Cause

`geom_core::linalg::min_norm::min_norm_point` finds no direction where there is
one. The plane through a vertex that parts two corners takes its normal from it
(`injective::parting_normal`), and at this corner the four axes can all be
leaned from by about 30°. Three of the pair's four piece pairs are offered a
plane and parted; the fourth is offered none, at every depth.

Wolfe's iteration keeps a point of weight `5.6e-17` in its working set, zero but
for a rounding. The next point is added, the step toward the set's nearest point
is held to that weight, so to nothing, and the new point's weight stays under
the `1e-14` that drops a point. Both go, the iterate has not moved, and the
iteration ends short of the optimum.

It takes a symmetric corner, where a nearest point lies on fewer of the points
than the set holds. At a lean of 1 the four axes are missed in about 1 rotation
in 100, and at the other leans tried in none of 20,000 each.

## The fix, on main

PR 10727 (merged into main 2026-12-24) drops only the points that stop the
step, which is Wolfe's own rule. A limit on the weight mends this corner too,
and misses longer sets at any value. With it, on PR 10663's code, all 84 unions
are embedded at 1e-9, 1e-6 and 1e-12, and of 260 more at a lean of 1, over 65
turns, none refuses, where 19 do without it.

It chooses a direction and decides nothing, so no certificate rests on it. It
reaches the gate with the next merge of main. That merge closes this row, with
one of the 19 as a test: a filler against a notch whose far wall leans by 1,
in the pose this row names.
