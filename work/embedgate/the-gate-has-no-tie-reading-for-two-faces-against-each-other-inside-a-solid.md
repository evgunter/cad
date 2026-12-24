---
id: the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid
kind: issue
title: The at-rest gate reads two faces of one solid that touch along a straight line, and refuses two that touch over an area, along a curve or at a point
status: open
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed face–face record inside one solid as a tie where
the two faces touch along one straight line inside both
(`census::ties::touch_of`, `crates/topo/src/census/ties.rs`; how it reads the
line: `crates/topo/README.md`, *Two faces that touch along a straight line*).
It refuses the solid where they touch:

- **over an area** (`TouchesItself`): `docs/DESIGN.md`
  `[topology.conventions]` keeps such a piece one solid, and marks this
  *Not yet*;
- **along a curve** (`UnreadTie::FaceFaceCurvedLocus`): a ball seated in a
  cone along a circle, or any circle or spline locus;
- **at a point** (`UnreadTie::FaceFacePoint`): a ball standing on a plate.

P1: a design page discloses the area. The curve and the point refuse by
name.

## What the curve and the point need

- **A curve.** The reading beside the line takes the second derivative across
  a direction that is the same all along it. On a circle it turns with the
  point, and the depth is owed over an arc rather than a segment.
- **A point.** The line's reading divides the pair's cells by which side of
  the line they are on. Beside a point there are no two sides. The carriers
  part at second order in every direction, so the question needs that form's
  definite sign, and tier 3′ has no such reading. No link is owed, since the
  point lies inside both faces.
- **Ends.** A closed circle has none. The line's ends, and how the link cuts
  the two faces there, are in `crates/topo/src/link/README.md`.

A line that runs through the two faces in more than one stretch refuses
`FaceFaceNotOneTouch`, and one with an end that no record names refuses
`FaceFaceEndUnrecorded`: the first is a limit, the second a record that is
owed.
