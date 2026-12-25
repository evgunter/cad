---
id: a-curve-tied-with-a-spline-face-to-second-order-is-taken-as-on-it
kind: issue
title: A curve that ties with a spline face to second order is taken as lying on it, and nothing proves it does
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by both reviews' note on PR 10741 (its N8) and by the slow set on it.

`crates/topo/src/boolean/sectors.rs`, `unproved_bend`. Where a curve leaves a
vertex tangent to a face and `departure` reads no side of it, the two bends at
the vertex are compared. A side they give is refused, since they prove no
point there. Where they agree the curve is read as on the face, and that is
not proved either: a curve that leaves the face at third order or later reads
the same.

`departure` has no distance to a spline or to a spindle torus, so those faces
are where it is met. No body is known to be wrong by it. Refusing it was tried
and loses a valid one:
`a_rim_arc_on_a_cylinder_beside_a_spline_wall::a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder`,
whose rim does lie on the wall.

## What closing it takes

A reading that proves the curve on the face as far as it runs, or a point of
it off: the distance along the curve to a spline face, bounded between
samples, or the edge's own record that it is a rim of that face. Then a tie
that neither settles refuses.
