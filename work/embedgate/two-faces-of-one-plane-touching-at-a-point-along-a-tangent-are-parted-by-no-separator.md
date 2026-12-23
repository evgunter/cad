---
id: two-faces-of-one-plane-touching-at-a-point-along-a-tangent-are-parted-by-no-separator
kind: issue
title: Two faces of one plane that touch at a point, a line of one tangent to an arc of the other there, are parted by no separator
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 3 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Test:** `crates/sweep/tests/a_split_through_a_wrap_edges_vertex.rs`,
`a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, `A ∪ B`, one pair;
and two more in `a_boolean_tangent_to_a_holes_rim_at_a_vertex_builds_sound`.

One face is bounded there by a straight line and the other by an arc tangent
to it, bending away at 1.09 per metre in the plane. Neither surface separates
the faces, being one plane.

## Next

The orchestrator's ruling (2026-12-23): keep to a separator that touches each
face only on what is shared. A plane square to the faces through the line is
zero along the line's face's own edge, so it is not one; a separator bent
between the line and the arc is. Come back if only the first can be built.
Must refuse: an arc bending across the line, and one parting within the band.
