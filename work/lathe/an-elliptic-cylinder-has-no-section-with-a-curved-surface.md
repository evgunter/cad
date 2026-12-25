---
id: an-elliptic-cylinder-has-no-section-with-a-curved-surface
kind: issue
title: An elliptic cylinder has no section with a curved surface
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-general-curve-on-an-elliptic-cylinder-has-no-lane, two-elliptic-cylinders-on-parallel-axes-have-no-section]
---

`geom_brep::intersect::route` (`crates/geom-brep/src/intersect.rs`) and
`pair_section`'s `arm` (`crates/geom-brep/src/pair_section.rs`) serve an
elliptic cylinder with a plane, and refuse it as not built with every
curved kind. Pulling the pair back through the stretch along the section's
axis makes the wall round, but takes a sphere to a spheroid and a round
cylinder to an elliptic one, so it gains nothing for them. Two walls on
parallel axes meet in rulings
(`two-elliptic-cylinders-on-parallel-axes-have-no-section`). The others take
the certified sweep, whose edges on the wall are splines, so
`a-general-curve-on-an-elliptic-cylinder-has-no-lane` comes first. **A round
hole drilled through a leaned post is this row's pair**, and an everyday
part.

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
round edge that touches or crosses the wall. Three faults planted in the readers
of such an edge turn no Boolean row red for that reason, though each reds a row
of its own reader: the greater length of `elliptic_wall::nearest` for the
lesser, a floor in `conic_elliptic` that is not in metres, and a piece of a span
cleared by its middle. With the gate forced open, over 549 poses of the review's
probe, the first and the last change 850 results between them, and the gate as it
stands refuses every one. An arm that lets such a pair in owes a Boolean row that
each of them turns red.
