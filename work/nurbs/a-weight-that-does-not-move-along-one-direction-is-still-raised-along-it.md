---
id: a-weight-that-does-not-move-along-one-direction-is-still-raised-along-it
kind: issue
title: A spline wall's first partials are read at twice its degree along a direction its weight does not move in, and a Boolean spends a fifth of its time there
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
branch: lathe/uniform-weight
pr: 10837
---

Found by LATHE's loft probe (`lathe/loft-probe`, b333f765fe).

## What

`geom_core::spline`'s first-order quotients read `S_u = N_u/W²` and
`S_v = N_v/W²` over a cell with every coefficient grid at `W²`'s bidegree,
`(2p, 2q)`. On a wall lofted between arcs of one angle, each row of
control points along the loft carries one weight. `W` is then a function
of `u` alone and `W_v` is zero, so degree `q` along `v` holds both.

## Closed

Such a cell is read at `(2p, q)`, and one whose weight moves along `v`
alone at `(p, 2q)` (`spline/derivative.rs`, "A weight that varies along
one axis alone", which holds the proof). A cell of equal weights keeps
`(2p, 2q)`, for its tightness over a whole cell.

## Left

The point, the area element, the second-order and the measure quotients:
`a-rational-cells-other-quotients-are-raised-along-an-axis-its-weight-does-not-vary-on`.
