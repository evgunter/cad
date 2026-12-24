---
id: two-curved-edges-in-no-common-plane-have-no-side
kind: issue
title: Two edges on a curved face, neither a line nor a circle, have no side
status: open
opened: 2026-12-23
---


`edge_side` (`crates/geom-brep/src/claim/edge.rs`) reads two edges in one
plane by a walk, and against a line or a circle on a curved face by that
edge's wall. Two edges that are neither a line nor a circle, and that
leave the plane square to the face's normal by more than the band's zero,
refuse unread (`Unread::NoCommonPlane`), however far apart they stand,
where they leave within 60° of each other. A corner of 60° or more reads
`EdgeSide::Apart` and is not affected.

Two edges of a curved face leave that plane by about `L²/(2R)`, `L` the
longer's length and `R` the face's radius: past 1e-9 m on a face of 1 m
radius from 45 µm on. So it is every such pair, of which these are met:

- on a cylinder or a cone, two oblique cuts (ellipse against ellipse)
  that leave one vertex within 60°, as where two tilted planes cut a
  shaft through one point of it;
- on any curved face, a fitted section curve against a second one, or
  against an oblique cut.
- on any curved face, one fitted section curve stated twice, once each
  way: the two are one edge, as where two bodies share a face whose rim is
  such a curve and store it in opposite directions. Any length past the
  45 µm above meets it. Stated twice the same way it reads together.

What would answer them: a wall for an ellipse (the plane it lies in, which
on a cylinder or a cone is square enough to the face but where the cut is
steep), and for two splines the walk in the face's own chart.
