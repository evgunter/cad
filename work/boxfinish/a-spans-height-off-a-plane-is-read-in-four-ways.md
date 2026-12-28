---
id: a-spans-height-off-a-plane-is-read-in-four-ways
kind: issue
title: How far a span stands off a plane is read off its cover in four ways, from different points, and one alone poses the point it reads from
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 11260 (S3). In `crates/geom-brep/src/curve_face/pose.rs`, each builds the
span's cover and reads heights off a plane from it:

- `span_over`, a conic's run: from the run's start, whose own height is posed
  (`geom::plane_offset`), met over a box with the range from the plane's origin;
- `lies_in_plane`, a spline's: from the plane's origin;
- `span_in_plane`, a spiric's: by the cover's ball.

`geom::conic_arc_extent_along` (`crates/geom/src/curves/boxes.rs`) is a fourth way to a conic's.

They differ in rounding. From the plane's origin a height is rounded by the distance to the cover's
stored point. For carriers that a body at rest stores that is under the band's headroom
(`crates/geom-core/README.md`, "Stored lengths"), and a plane that nothing admitted may be stored
farther off.

**Closes when** one reading serves them, posed as `span_over`'s is, or each says why it needs its own.
