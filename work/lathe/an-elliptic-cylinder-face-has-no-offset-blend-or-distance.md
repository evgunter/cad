---
id: an-elliptic-cylinder-face-has-no-offset-blend-or-distance
kind: issue
title: An elliptic cylinder's face has no offset, no blend and no distance
status: open
opened: 2026-12-24
priority: P2
cost: M
---

An elliptic cylinder is a valid surface that these doors refuse as not
built:

- **Offset.** `OffsetError::EllipticCylinder`
  (`crates/geom-brep/src/offset.rs`, `offset_surface`). The surface at a
  constant distance from it is a cylinder over an ellipse's parallel
  curve, which is no ellipse, so it takes a fitted offset, as a spline's
  does. The fit is of the section alone, and is ruled along the axis. A
  shell and a push of such a face wait on it.
- **Distance.** `Surface::foot` (`crates/geom/src/surfaces.rs`) is `None`
  for it. The nearest point is the ellipse's own in the section plane, the
  root of a quartic.
- **Blend.** `surface_distance` and `sheet_fn`
  (`crates/sweep/src/blend/reach.rs`) answer `None`, since a rolling ball
  reads a distance from the face.
