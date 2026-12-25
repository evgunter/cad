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

**The image is the foot along the ray from the axis, and that is near
enough.** On the round image the point's foot is radial, so on the wall it is
on the ray from the axis: up to `(a/b + b/a)/2` times as far as the nearest
point. A spline within ε of the wall whose ray foot is not would refuse.
Measured (2026-12-25, probes, not committed), at ε 1e-9, 1e-6 and 1.37e-12:

- The carriers that are marched today on a round cylinder against a cylinder,
  a ball or a torus (852, at sizes 0.01 to 100) stray by 0.03 ε at the median
  and 0.91 ε at the most. Set on an elliptic wall at any turn, none has its
  ray foot past ε at 2 to 1, 1 at 3 to 1, 8 at 5 to 1, 25 at 10 to 1.
- Sections of an elliptic wall itself with a round one, stepped by the
  march's own rule, are kinder: they lie along the flat side. Between 0.2 and
  1.5 % at 10 to 1 are within ε by the nearest foot and not by the ray's.

That is before the certificate's refinement, which splits where its bound is
over: read by the ray's foot it adds samples there, and the carrier passes.
A nearer foot would be the gradient's, `p − ∇Q·Q/|∇Q|²`: no affine map of the
net, so its own sectors, windows, rates and quadrature.

**The quadrature reads the kind** (`RotationalChartQ::EllipticCylinder`,
`crates/geom-brep/src/props/quad/wall.rs`): the flux and area of a face whose
edges' images are projected. No face reaches it yet, for want of the images:
`topo`'s chart table (`crates/topo/src/props/quad_lane.rs`) has no arm for it.

**The miss read on the round image comes back part by part**
(`RoundWall::own_share`, `crates/geom-brep/src/elliptic_wall.rs`): read whole,
at the longer semi-axis, a miss across the flat side counts `a/b` times.
What is left is the lane itself, in `pcurve_cache.rs` and
`pcurve_cache/projected.rs`: the framed net on the image, the certificate's
metres times that share, `lane_of`; then `topo`'s chart table, the ray's
crossings and the mesh.
