---
id: a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face
kind: issue
title: A spheroid face has no offset, no blend and no section with a curved face
status: open
opened: 2026-12-24
---

A spheroid is a valid surface that these doors refuse as not built, and
no other row of the program builds them:

- **Offset.** `OffsetError::Spheroid`
  (`crates/geom-brep/src/offset.rs`, `offset_surface`). The surface at a
  constant distance from a spheroid is no spheroid, so it takes a fitted
  offset, as a spline's does. A shell and a push of such a face wait on
  it.
- **Section with a curved surface.** `geom_brep::intersect::route`'s
  spheroid row (`crates/geom-brep/src/intersect.rs`). A plane is
  `a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`.
  Pulling the partner back through the stretch carries a plane to a
  plane and a sphere to a spheroid, so the other pairs gain nothing from
  it.
- **Blend.** `surface_distance` and `sheet_fn`
  (`crates/sweep/src/blend/reach.rs`) answer `None`: a rolling ball reads
  a distance from the face, which on a spheroid is the root of a quartic.
- **Distance.** `Surface::foot` (`crates/geom/src/surfaces.rs`) is `None`
  for the same reason, so nothing measures from such a face.
