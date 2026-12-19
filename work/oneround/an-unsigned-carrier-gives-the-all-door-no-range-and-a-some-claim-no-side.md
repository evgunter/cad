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

- **The All door has no range against a spline or a spindle sheet**:
  `geom::cover::Cover::stand_off_range` returns `None` for them, and
  `claim::all_as` refuses `AllRefused::NoBound`. A cover reads a region's
  range along a direction and its distance range from a point, a line or
  a circle, which is a stand-off's range for a plane, a sphere, a
  cylinder, a cone and a ring torus. It has no distance between two
  covers, and a spline carrier is held only as its control net's cover
  (`Surface::cover`), so no bound on a point's distance from a spline
  over a region is read; a spindle sheet's distance
  (`geom::sheet_distance`) is unsigned and is no function of a cover's
  reads.
- **The Some door's read against them is a bound from below, unsigned**
  (`geom::Surface::distance_floor`, read by `claim::some_as`): a point's
  distance from the carrier's cover (spline) or from the sheet's
  meridian arc (`geom::sheet_distance`). So a `SomeNonzero` read there
  holds no side (`SomeNonzero::side` is `None`), where the approved text
  says it holds one, and a bound decided Zero shows nothing
  (`SomeRefused::NothingShown`).
- **A face with no boundary has no reach constructor.** One
  (`Reach::of_closed_face`, a point of the whole carrier) was built and
  removed in review: no caller, and it placed the chart origin's point
  on carriers no closed face lies on. The unit that first holds a closed
  face (a whole sphere, a torus, a periodic spline) builds it, and
  places a spline's point inside its knots' window.
  `crates/geom-core/README.md`'s consumed-extent bullet (PR 7948's
  text) names three kinds of known point (a vertex, a point of an edge's
  carrier inside its span, a point of the whole carrier of a face with no
  boundary); the tree builds the first two (`Reach::of_span`,
  `Reach::of_face_region`), and the third waits for that unit.

Owed by the spline lanes' unit (the parent row's scoping): what a
spline face's stand-off claim reads, and whether a sideless
`SomeNonzero` is a claim its consumers can act on, or a fourth shape.
