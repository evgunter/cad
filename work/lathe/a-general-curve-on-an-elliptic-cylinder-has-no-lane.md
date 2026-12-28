---
id: a-general-curve-on-an-elliptic-cylinder-has-no-lane
kind: issue
title: A curve on an elliptic cylinder that is no ruling and no plane cut has no image, and its face no measures
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A ruling and a plane's cut have a closed-form image on an elliptic cylinder
(`crates/geom-brep/src/pcurve_cache.rs`). Any other curve on it, such as a
spline that another wall cuts it in, refuses there: the general lane has no
arm for the kind. What follows from it:

- `props`' closed-form and quadrature arms
  (`crates/geom-brep/src/props/{curved,elliptic}.rs`) refuse a face with
  such an edge, and `iso_rectangle_sides` answers `Unimplemented`;
- a ray's crossing of such a face refuses (`WallOutlineUnsupported`,
  `crates/topo/src/ruled_region.rs`);
- STEP import refuses the body whose edge it is.

The pull-back through the stretch (`RoundWall`,
`crates/geom-brep/src/elliptic_wall.rs`) carries a spline to a spline on a
round cylinder and keeps incidence, so the cylinder's general lane serves
the image. Its bounds are lengths on the stretched wall, which are at least
the wall's own.

**A sliver at the least tolerance meets it too.** At ε 1.37e-12 a plane along
a leaned post's wall and `30 ε` inside it cuts off a half that refuses at rest:
one edge's image reads its class in band (`ChartClass::RadialMoving`, a margin
of 2.8e-12). The upright post's half beside the sheared plane builds. No pose
tried at 1e-6 or 1e-9 did this.
