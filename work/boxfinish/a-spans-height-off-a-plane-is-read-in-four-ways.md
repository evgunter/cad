---
id: a-spans-height-off-a-plane-is-read-in-four-ways
kind: issue
title: How far a span stands off a plane is read in four ways
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 11260 (S3). In `crates/geom-brep/src/curve_face/pose.rs`, each reads
heights off a plane its own way:

- `run_heights`, a conic's run: by the conic's own height, its crest or trough
  read by the belly (`conic_extremes`) as the arm reads it. It was `span_over`,
  by the run's cover from the run's start, until the far-centred conics showed
  that a cover adds a range of the conic's size to a height of that size
  (`main-red-a-graze-of-a-far-centred-conic-is-read-wrong-by-a-plane-at-every-seed`);
- `lies_in_plane`, a spline's: from the plane's origin;
- `span_in_plane`, a spiric's: by the cover's ball.

`geom::conic_arc_extent_along` (`crates/geom/src/curves/boxes.rs`) is a fourth way to a conic's.

They differ in rounding. From the plane's origin a height is rounded by the distance to the cover's
stored point. For carriers that a body at rest stores that is under the band's headroom
(`crates/geom-core/README.md`, "Stored lengths"), and a plane that nothing admitted may be stored
farther off.

**Closes when** one reading serves them, or each says why it needs its own. A cover's
range cannot serve a conic's run, by the above.
