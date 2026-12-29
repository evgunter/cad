---
id: a-flat-and-a-tiny-corner-ball-refuse-at-the-departure-at-the-least-eps
kind: issue
title: A corner ball of 2 to 3 K eps and its neighbour's cylinder refuse Uncertified at the departure at some eps, the least among them
status: closed
opened: 2026-12-26
closed: 2026-12-28
priority: P2
cost: H
branch: embedgate/tiny-corner-ball-at-the-least-eps
---


## What

`sweep::all contact_edge_must_carry::a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor`,
from PR 10274, was red at the least ε, 1.37e-12, on main `a3c1da3fa4f`:

    Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(9v11), shared: Vertex(VertexKey(10v1)), arm: Departure, spent: Some(40) })

The first form of this row said "green at 1e-12". That was no reading at 1e-12: it is under the
least ε, so the kernel ran at the default.

Asked at main `d07c30b2d78`, the die's edges rounded at a radius of r·Kε:

| r | refused at ε | embedded at ε |
|---|---|---|
| 2.2 | 1.37e-12, 3e-12, 7e-12, 1e-11, 1.5e-9 | 1e-9, 1e-6 |
| 3 | 1.37e-12, 3e-12, 7e-12 | 1e-11, 1e-9, 1.5e-9, 1e-6 |
| 6, 20 | none | all seven |

## Why

**The pair that stops is not the one named.** The refusal names the first pair cut past the depth
floor, a flat and a ball. The pair that never parts is the ball `8v3` and the cylinder `13v1`
(and its seven images), which share an arc.

A cell of either may stand off that arc by more than its own width and be in band of it still, so
the pair is near the arc. `injective::present_chart` widened a cell's rectangle to a line only
across a gap no wider than the cell, so such a cell was presented with no zero, and
`needs_smaller` asked for a smaller one. Halving the cell leaves the gap, so no depth helps. A
smaller `FINE_CELL` (16 ε down to 0.5 ε) does not either.

## Fix

By PR 12119: a pair near an edge that one of its cells stands off by more than that cell's own width is asked
once more where it would split, each face presented toward the edge
(`injective::parted_past_a_width`): the rectangle is widened to the edge's line, unless another edge
of the face stands on the way (`way_is_clear`). Only a certificate is taken, so a pair that its own
rectangles certify stays certified.
