---
id: arm-five-of-check-nine-and-a-cones-touch-read-a-straight-edge-on-its-vertices-chord
kind: issue
title: Check 9's line against an arc, and a cone's touch, read a straight edge on the chord of its vertices and not along its two planes
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Left by PR 10137, which reads a straight edge along its two planes'
direction (`topo::straight_edge`) in the census, the point-in-loop walk and the
overlap's reading. These still read its chord.

- `validate.rs`, check 9's arm 5: `MeetSegment::Line` holds two points, and
  `segments_meet` (a line against an arc) and `window` (a point's place on the
  line) draw `UnitVec3::squared(b - a)` between them.
- `face_boundary.rs`, `FaceBoundary::stored_spans`: the boolean's crossing pass
  (`carrier_cross.rs`, `read_boundary`) reads a face's boundary on the stored
  carriers, because it keeps the parameter that it finds and splits the edge
  there.
- `ruled_region.rs`, `on_edge`: a ruled face's straight edge is read on the chord
  between its stored line's points at the two ends of its interval
  (`ray_walk::on_segment`).
- `link.rs`, a cone's touch along an edge: which side of the apex the edge's
  ends stand on is asked along `UnitVec3::squared(b - a)` of `face.ends`.

**What it costs.** Over a box a chord's direction is as wide as the box over
the edge's length, so these leave undecided what the planes' direction
decides. At `f64` the two differ by rounding. None has been seen to lose a
leaf.

**What done is.** Each carries the edge's direction beside its ends, as
`containment::LoopEdge::Straight` does.
