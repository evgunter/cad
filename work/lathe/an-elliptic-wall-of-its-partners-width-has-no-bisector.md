---
id: an-elliptic-wall-of-its-partners-width-has-no-bisector
kind: issue
title: Two walls as wide as each other across their meeting axes, one of them elliptic, have no section
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Two round walls of one radius whose axes meet cross in two ellipses, in the
planes that bisect the axes (`CcNode::Bisector`,
`crates/geom-brep/src/pair_section/cylinders.rs`). With an elliptic wall the
same pose is read by the walls' half-widths along the common perpendicular:
equal on meeting axes, the section is two plane ellipses through the two
points where both walls reach that far. `CylinderCylinderPose::decide` refuses
it by name (`SectionError::RoutesToGeneralRung`).

**It is an everyday pose**: one circle extruded along two leans, or a leaned
post and an upright one drawn from equal circles, are as wide as each other
across the plane that holds both axes. There one of the two ellipses is the
shared circle's own section.

The closed form is at hand. In the pose's frame each wall is
`half·cos ψ·n + (p cos ψ + q sin ψ)·v + t·a` (`Silhouette`), and at equal
half-widths and no gap the roots of `RuledCylinders` are linear in
`(cos ψ, sin ψ)`: two conjugate pairs about the axes' meeting point, the form
that `elliptic_wall::oblique_section` already turns into an ellipse or a
circle. What takes the round pair's symmetry and needs restating is the
readers of the pose: the arcs' spans and the nodes' lines and sectors
(`bisector_nodes`), and `bisector_planes`, which `topo::boolean::node` reads
the crossings beside a node through.

## Done when

A leaned post and an upright one of equal circles, and two leaned ones,
combine in all four ways, each result against a quadrature of the sections;
the row is red with the section's second ellipse taken as the mirror of its
first, as it is for round walls.
