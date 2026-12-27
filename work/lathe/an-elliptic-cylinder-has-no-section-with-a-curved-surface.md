---
id: an-elliptic-cylinder-has-no-section-with-a-curved-surface
kind: issue
title: An elliptic cylinder has no section with a curved surface
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-general-curve-on-an-elliptic-cylinder-has-no-lane, two-elliptic-cylinders-on-parallel-axes-have-no-section, an-elliptic-wall-of-its-partners-width-has-no-bisector]
---

Two cylinders whose axes cross, either of them elliptic, are built
(`CylinderCylinderPose`, `crates/geom-brep/src/pair_section/cylinders.rs`),
and a round drill through a leaned post holds its volume
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`). Two of their
poses have rows of their own: parallel axes
(`two-elliptic-cylinders-on-parallel-axes-have-no-section`), and walls as wide
as each other across axes that meet
(`an-elliptic-wall-of-its-partners-width-has-no-bisector`).

**What is left is a cone, a sphere, a torus and a spline.**
`geom_brep::intersect::route` (`crates/geom-brep/src/intersect.rs`) and
`pair_section`'s `arm` (`crates/geom-brep/src/pair_section.rs`) refuse them as
not built. The wall's enclosures, its one-point Hessian and its path series
are there for the march (`crates/geom-brep/src/ssi/enclose.rs`, `jet.rs`), so
what each wants is its pose and its count. The wall's rulings against a sphere
are a quadratic whose discriminant is a trigonometric polynomial of degree two
in the wall's angle, where a round wall's is of degree one; a cone's rulings
against the wall take the form that `RuledCone` reads, with a third coefficient
(`pair_section/ruling.rs`, `Form`). A node end of a cone's apex on the wall is
read in metres from above (`implicit_reach`), since the wall's form reads a
distance short.

**An extruded body states such a pair** (`lathe/oblique-arcs`): two arcs
that meet, leaned, meet along a ruling of both walls. The body builds,
measures and meshes, since its strut is held in the walls' own charts, and
exports; STEP import builds an edge from its two faces' section, so a leaned
leaf of two arcs refuses there as not built yet.

## Done when

A pair of two elliptic cylinders whose axes cross, and one of each with a
cylinder, a cone, a sphere, a torus and a spline, classifies and carries, or
a row of its own says why it does not; and a round hole drilled through a
leaned post holds its volume against a quadrature of its sections.
The shear that straightens the post makes the hole elliptic, so the round
lanes are no oracle here.

**What the operand gate hides until then.** A pair of an elliptic wall and a
curved face is let in only where the two are proved apart, so no Boolean has a
round edge that touches or crosses the wall. Two faults planted in the readers of
such an edge turn no Boolean row red for that reason, though each reds a row of
its own reader: the greater length of `elliptic_wall::nearest` for the lesser, and
a floor in `conic_elliptic` that is not in metres. An arm that lets such a pair in
owes a Boolean row that each of them turns red.
