---
id: the-two-faces-reading-leaves-some-ends-of-a-face-unread
kind: issue
title: The guard's reading of two faces leaves some ends of an implicit face unread, so a graze past one still refuses
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## What

The interior-loop guard asks a spline face and an implicit one first
whether a closed loop of their section can lie inside both faces
(`crates/geom-brep/src/pair_section/spline_implicit/faces.rs`). It clears
a graze or a touch that lies past an **end** of the implicit face. An end
that it does not read is taken as no end: the wall past it counts as inside
the face, so the stage declines there and the pair is read by its surfaces
as before. Nothing is cleared wrongly; a pair whose faces do not meet can
still refuse.

The ends it does not read:

- **a cylinder's, cone's or sphere's sides about the axis**
  (`FaceEnds::Axial` holds the heights alone). A quarter of a cylinder and
  a wall that grazes the other three quarters;
- **the sides of a wall of two implicit faces, where they are not known**
  (`crates/topo/src/cover.rs`, `implicit_face`): a cone's face is held a
  whole turn, having no chart window, and so is a sphere's that reaches a
  pole. A loop could then cross the seam, and the reading declines where
  the section comes to it. Two implicit faces with a plane among them are
  not asked at all, their section being closed form;
- **a plane face's outline**, beyond its extent along the plane's two axes
  (`FaceEnds::Plane`): a graze in the notch of an L, or beside a slanted
  side;
- **a tube end of a torus face beyond the crown** (`Ends::of`): where the
  face holds the tube's highest or lowest point, its end past that point
  is lower and is not read;
- **a torus face not read as its loop's bounded side**
  (`crates/topo/src/cover.rs`, `face_ends`), taken as the whole torus;
- **the wall face's own outline** inside its chart: the whole rectangle is
  read, so a loop or a graze in a trimmed-off part of it declines.

A graze that is past an end which it does read can refuse too:

- **where a critical point cannot be joined to the wall's boundary**
  (`FacesDeclined::Enclosed`), as in two donuts
  (`work/secttorus/`, their placement 1);
- **where the work budget ends** (`FacesDeclined::Budget`).

A scalar other than `f64` runs no such stage (`SsiLaneOf::faces`).

## Done when

Each is read, or a pair that needs it is shown to be met by another reading.
A torus face's two angles and a sector's two half-planes are already read
for a torus (`Beyond`), so the sides about the axis are the nearest.
