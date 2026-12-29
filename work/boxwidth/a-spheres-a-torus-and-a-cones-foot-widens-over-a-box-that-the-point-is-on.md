---
id: a-spheres-a-torus-and-a-cones-foot-widens-over-a-box-that-the-point-is-on
kind: issue
title: The foot of a point on a sphere, a torus or a cone is wider than the point over a box
status: open
opened: 2026-12-27
priority: P3
cost: E
---

`Surface::foot` (`crates/geom/src/chart_point.rs`) puts a sphere's foot at the centre plus `radius` along the unit direction
to the point, and a torus's at its tube's centre plus the minor radius along one. For a point on the surface at every member
of a box, that is `r · w / |w|` with `|w| = r`, and the two do not cancel op by op. So the foot reads as wide as the box, or
its square, where the point is exact. A cone's foot is the projection onto the generator through a unit direction, with the
same loss.

A cylinder's had it, and it kept a press fit in an extruded bore from certifying. There the foot is now
`q + w · √((r/ρ)²)`, which is `q + w` by its expression where the point is on the wall
(`a_point_a_wall_holds_over_a_box_is_its_own_foot`). The sphere and the torus take the same form. Not the form that takes the
offset past the surface away from the point: far from the surface that keeps the point's rounding, and was up to eleven times
worse there, measured on the cylinder.

No document is known to need it.

**Done** when a point on each of the three over a box reads as its own foot, with no loss of accuracy far from the surface,
or the kind that cannot have it is named here.
