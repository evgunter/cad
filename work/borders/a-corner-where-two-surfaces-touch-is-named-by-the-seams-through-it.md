---
id: a-corner-where-two-surfaces-touch-is-named-by-the-seams-through-it
kind: issue
title: Two surfaces that touch at several points give the points names that the seams through them cannot tell apart, or tell apart by which way a loop runs
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Two equal rods that cross touch at two points, and all four seams of their intersect run through both. The points' names list
those seams with their senses, so in most poses the two are one tied name. Where they differ (both rods as drawn, 0,0), only
the senses of the seams do, and those read which way the loops of the faces run. Mirror a rod across the plane between the
points and the names stay as they are, so in the mirrored part they stand on opposite points: a left hand, against
`[determinism.equivariance]`. By reading, any name that cites a seam's sense at such a point has it.

A ring cut by a plane that touches it on the inside, and two equal cones, are the like, and are not built or not run.

The kernel can say which of an operand's own faces, from before any merge, hold a vertex of a finished intersect. It cannot
inside a step of a fold.

## Not taken up now

PR 12283 asked Ev for a rule: name such a vertex by each operand's own edge or face there, and by whether the bodies lie on one
side of the common tangent plane or on opposite sides. Ev asked whether that is relevant beyond rods, and would not want it for
rods alone "if it's only going to be made irrelevant soon". It was withdrawn:

- Pairs that touch at several points: equal rods or bores that cross; cones; a ring with a plane, a ball, a rod or a ring; a spline
  wall with anything. A flat face or a ball against a flat face, a ball, a rod or a cone touches at one point at most.
- Of those the kernel builds rods, bores and cones. Where each has one wall all round, the rule tells the points apart no better,
  and `work/profile/circle-lowers-to-one-segment.md` makes that the usual case. What is left is a round wall that the author
  drew in pieces.
- A tie refuses, so a point that the name does not tell apart is not taken for the other.

**Take it up again** when a ring's touch with a plane builds, since there the side tells the two points apart, or when an everyday
part needs it. Whether one-wall rods still show the left hand at 0,0 is to be run once `circle` is one wall.

## Done when

A vertex where two operands' faces are tangent is named from each operand's own edge or face there and the side, at every
pair of turns, in every member order; a mirrored part has the mirrored names; and what that leaves alike ties.
