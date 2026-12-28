---
id: an-elliptic-cylinder-has-no-section-with-a-curved-surface
kind: issue
title: An elliptic cylinder has no section with a curved surface
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: H
refs: [a-general-curve-on-an-elliptic-cylinder-has-no-lane, two-elliptic-cylinders-on-parallel-axes-have-no-section, an-elliptic-wall-of-its-partners-width-has-no-bisector]
---

Two cylinders whose axes cross, either of them elliptic, are built
(`CylinderCylinderPose`, `crates/geom-brep/src/pair_section/cylinders.rs`),
and a round drill through a leaned post holds its volume
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`). So are
parallel axes, touching or not
(`two-elliptic-cylinders-on-parallel-axes-have-no-section`). So are
walls as wide as each other across axes that meet.

**A sphere and a torus are marched** over the ball that holds them
(`EllipticMarchedPose`, `crates/geom-brep/src/pair_section/elliptic_marched.rs`),
and a ball, a ring and a cone's frustum across a leaned post's wall and a leaned
bore's combine in all four ways, each against a quadrature
(`crates/sweep/tests/a_ball_and_a_ring_cross_a_leaned_post.rs`). *Not yet*: a
touch of the two has no name, where a round wall's is read ahead of the march.
The wall's rulings against a sphere are a quadratic whose discriminant is a
trigonometric polynomial of degree two in the wall's angle, where a round wall's
is of degree one, so its double roots are the touches.

**A cone is swept by its rulings** (`ConeRuledPose`,
`crates/geom-brep/src/pair_section/cones.rs`), each read on the round image that
the wall shrinks to; its apex on the wall, a graze from outside and a crossing
from inside are named
(`crates/geom-brep/tests/an_elliptic_cylinder_meets_a_cone.rs`).

**An extruded body states such a pair** (`lathe/oblique-arcs`): two arcs
that meet, leaned, meet along a ruling of both walls. The body builds,
measures and meshes, since its strut is held in the walls' own charts, and
exports; STEP import builds an edge from its two faces' section, which is
their rulings, so a leaned leaf of two arcs comes back.

## Closed

Every pair of an elliptic cylinder with a plane, a cylinder of either kind, a
sphere, a cone and a torus classifies and carries. What was left has rows of its
own:

- a spline: `an-elliptic-cylinder-has-no-section-with-a-spline`;
- a touch, and the gap about it: `an-elliptic-wall-that-a-ball-or-a-ring-touches-has-no-named-touch`;
- a slender cone along the wall: `a-cone-along-an-elliptic-wall-refuses-now-and-then`.
