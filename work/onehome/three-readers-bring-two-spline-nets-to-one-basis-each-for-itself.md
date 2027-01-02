---
id: three-readers-bring-two-spline-nets-to-one-basis-each-for-itself
kind: issue
title: Three readers bring two spline nets to one basis and bound their difference, each for itself
status: open
opened: 2026-12-29
priority: P2
---


Raising two spline curves to one degree, giving them each other's knots and
bounding how far they then stand apart is written out three times:

- `crates/sweep/src/skin.rs`, `make_compatible`'s raise to one degree and
  `NurbsCurve3::refine_to_union`;
- `crates/geom/src/curves/fit.rs`, `deviation_from`: `refine_to_union`, then
  `same_structure_deviation_bound` (`crates/geom/src/curves/nurbs.rs`), which
  charges the weights by a formula of its own;
- `crates/geom-brep/src/curve_pair/walk.rs`, `in_step`: the raise,
  `refine_to_union`, then the farthest pair of control points and the weights'
  ratio times the net's reach.

The second and third bound one thing, `|A − B|` at equal parameters, by two
formulas, so two nets can be one curve to the one and not to the other. No pose
is known where that shows.

## Done when

One function in `geom` brings two nets to one basis, one bounds their
difference there, and the three read those; or a line at each says why its own
bound is needed.
