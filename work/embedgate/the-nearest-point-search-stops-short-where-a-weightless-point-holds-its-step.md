---
id: the-nearest-point-search-stops-short-where-a-weightless-point-holds-its-step
kind: unit
title: The search for a hull's point nearest the origin stops short where a point with next to no weight holds its step to nothing, so a plane that parts two faces at a corner is missed
status: review
opened: 2026-12-24
priority: P2
cost: M
pr: 10727
branch: embedgate/nearest-point-stall
---


## The finding

`crates/geom-core/src/linalg/min_norm.rs` finds the point of a hull nearest
the origin by Wolfe's method. It steps from the weights it has toward the
minimizer's weights, as far as the first weight to reach zero, and then drops
points. It dropped every point whose weight was at most `1e-14`.

A solve can leave a point with a weight of a few rounding units above zero.
The next step can then go no further than that weight, so the point just added
is still at next to nothing, and both were dropped. The iterate did not move,
and the search ended there, short of the nearest point.

Met at a corner where one block fills a notch in another whose far wall leans
by 1: the four axes of the two faces are symmetric, and the second weight is
zero but for rounding. In about one turn in a hundred of that corner
`injective::parting_normal` got a direction square to one of the axes, kept
none, and the pair had no plane to be read under.

## The fix

The step drops only the points whose weight stops it, which is Wolfe's own
rule and needs no limit. Clearing weightless points from a corral at a limit
instead mends the corner, but every limit from `1e-16` to `1e-10` misses
some set: long ones, 40 or 1,000 times as long as wide, have weights that are
rounding and lie above it.
