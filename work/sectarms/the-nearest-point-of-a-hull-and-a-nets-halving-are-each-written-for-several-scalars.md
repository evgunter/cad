---
id: the-nearest-point-of-a-hull-and-a-nets-halving-are-each-written-for-several-scalars
kind: issue
title: A hull's nearest point has three writings and a Bézier net's halving two, by the scalar each serves
status: open
opened: 2026-12-24
---

`geom_brep::one_net::hull_clearance` reads how far a point stands off a
spline patch, at any `Decide` scalar. Two of its steps are written elsewhere
for other scalars.

- **The direction towards a hull's nearest point:**
  `geom_core::linalg::min_norm::min_norm_point_iterates` (Wolfe) and
  `frank_wolfe_iterates` (`geom-core/src/spline/compose/patch.rs`) take
  `[f64; 3]`. Their callers read midpoints off enclosures. `Decide` hands out
  no `f64` to choose by, so `one_net::parted` finds its directions at `T`,
  with each choice asked of the funnel.
- **A Bézier net halved at the middle:** `Grid::halved`
  (`geom-core/src/spline/derivative.rs`) is private to that module, on
  `Vector<T, D>`. `one_net::halves` halves a row of points or of weights.

All of them only choose a direction or a piece, and the bound is read apart,
so none can make another wrong. One home would be the min-norm iterates over
a scalar and its order, and `Grid::halved` made a door of `geom-core`.
