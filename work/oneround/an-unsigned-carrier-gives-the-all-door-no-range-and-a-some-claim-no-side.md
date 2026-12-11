---
id: an-unsigned-carrier-gives-the-all-door-no-range-and-a-some-claim-no-side
kind: issue
title: A spline or spindle-sheet carrier gives the All door no range and a SomeNonzero no side
status: open
opened: 2026-12-11
priority: P2
cost: M
---


Found building `geom_brep::claim` (`oneround/claim-types`, the first
unit of `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`).

- **The All door has no range against a spline or a spindle sheet**
  (`claim::range_of` returns `None`; the door refuses `AllRefused::NoBound`
  unless a `Tilt` is handed). `geom::cover::Cover` reads a region's
  range along a direction and its distance range from a point, a line or
  a circle, which is a stand-off's range for a plane, a sphere, a
  cylinder, a cone and a ring torus. It has no distance between two
  covers, and a spline carrier is held only as its control net's cover
  (`Surface::cover`), so no bound on a point's distance from a spline
  over a region is read; a spindle sheet's distance
  (`geom::sheet_distance`) is unsigned and is not monotone in the reads
  a cover gives.
- **The Some door's read against them is a bound from below, unsigned**
  (`claim::stand_off`): a point's distance from the carrier's cover
  (spline) or from the sheet's meridian arc (`geom::sheet_distance`). So
  a `SomeNonzero` read there holds no side (`SomeNonzero::side` is
  `None`), where the approved text says it holds one.
- **`Reach::of_closed_face` places no point on a spline carrier**: the
  chart's parameter window is its knots', which the door does not read.

Owed by the spline lanes' unit (the parent row's scoping): what a
spline face's stand-off claim reads, and whether a sideless
`SomeNonzero` is a claim its consumers can act on, or a fourth shape.
