---
id: a-general-curve-on-an-elliptic-cylinder-has-no-lane
kind: issue
title: A curve on an elliptic cylinder that is no ruling and no plane cut has no image, and its face no measures
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**Built on `lathe/boolean-elliptic-wall`, and closed by the PR that takes it to
main.** A spline on an elliptic cylinder, and a conic or a line there whose
class is not shown, has its image on the round cylinder that the section
stretches to (`RoundWall`, `crates/geom-brep/src/elliptic_wall.rs`), and with
it the certificate, the face's flux, area and side, a ray's crossing of the
face, and the mesh.

What it rests on:

- **The image is the foot along the ray from the axis, and that is near
  enough.** On the round image the point's foot is radial, so on the wall it is
  on the ray from the axis: up to `(a/b + b/a)/2` times as far as the nearest
  point. A spline within ε of the wall whose ray foot is not would refuse.
  Measured (2026-12-25, probes, not committed), at ε 1e-9, 1e-6 and 1.37e-12:
  the carriers that are marched today on a round cylinder against a cylinder,
  a ball or a torus (852, at sizes 0.01 to 100) stray by 0.03 ε at the median
  and 0.91 ε at the most. Set on an elliptic wall at any turn, none has its
  ray foot past ε at 2 to 1, 1 at 3 to 1, 8 at 5 to 1, 25 at 10 to 1. Sections
  of an elliptic wall itself with a round one, stepped by the march's own rule,
  lie along the flat side: between 0.2 and 1.5 % at 10 to 1 are within ε by the
  nearest foot and not by the ray's. A nearer foot would be the gradient's,
  `p − ∇Q·Q/|∇Q|²`: no affine map of the net, so its own sectors, windows,
  rates and quadrature.
- **A miss on the image comes back part by part** (`RoundWall::own_share`):
  read whole, at the longer semi-axis, a miss across the flat side counts
  `a/b` times.

What is not here:

- a span of a spline or a spiric against the wall's face, for a Boolean:
  `a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots`;
- the certificate of an edge that a spline carrier marks between an elliptic
  wall and another curved one, whose tube reads the wall's implicit form:
  `an-elliptic-cylinder-has-no-section-with-a-curved-surface`;
- STEP import of a curve inside one surface, of any kind:
  `importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`;
- the mesh of a line that is no ruling, on a round cylinder as on this one.
