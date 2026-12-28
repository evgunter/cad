---
id: an-elliptic-wall-of-its-partners-width-has-no-bisector
kind: issue
title: Two walls as wide as each other across their meeting axes, one of them elliptic, have no section
status: closed
opened: 2026-12-27
closed: 2026-12-28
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

## Closed

Built as the closed form above has it (`Conjugates` and
`CylinderCylinderPose::node_planes`, `crates/geom-brep/src/pair_section/cylinders.rs`).
On the first wall the second's residual is a product of two planes' distances for
walls of either kind; round walls' planes bisect the axes, and these bisect nothing
and are not square to each other. One can be square to an axis, so a plane carries
its own lever and its own reference direction. The posts combine in all four ways,
with seams off the nodes and through them
(`crates/sweep/tests/walls_as_wide_as_each_other_cross_at_two_nodes.rs`).

**How near equal width refuses.** Two half-widths `d` apart on meeting axes, `k`
the greater of the walls' farthest reach over its half-width: one answer up to
`k·d = ε`, the other from `d = 10 ε`, a refusal by name between. Round walls have
`k = 1`. Axes that miss each other by `e` answer up to `ε` and from `10 ε` for
either kind.

**What is left** is the pair whose foot is the shared curve, for round walls as for
these: `work/tang/posts-that-share-their-foots-curve-refuse-at-its-nodes.md`.
