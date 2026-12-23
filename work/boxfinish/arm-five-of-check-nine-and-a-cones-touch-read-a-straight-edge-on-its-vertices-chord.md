---
id: arm-five-of-check-nine-and-a-cones-touch-read-a-straight-edge-on-its-vertices-chord
kind: issue
title: Check 9's line against an arc, and a cone's touch, read a straight edge on the chord of its vertices and not on the line it holds
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Left by PR 10137, which reads a straight edge on the line it holds
(`geom_brep::line_through`) in the census, the point-in-loop walk and the
ruled faces' boundary. Both its reviews named these.

- `validate.rs`, check 9's arm 5: `MeetSegment::Line` holds two points, and
  `segments_meet` (a line against an arc) and `window` (a point's place on the
  line) draw `UnitVec3::squared(b - a)` between them.
- `link.rs`, a cone's touch along an edge: which side of the apex the edge's
  ends stand on is asked along `UnitVec3::squared(b - a)` of `face.ends`.

**What it costs.** Over a box a chord's direction is as wide as the box over
the edge's length, so these leave undecided what the held line decides. At
`f64` the two differ by rounding. Neither has been seen to lose a leaf.

**What done is.** Both carry the edge's line beside its ends, as
`containment::LoopEdge::Straight` does.
