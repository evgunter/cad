---
id: a-corner-with-a-curved-edge-is-read-by-straight-sides-that-are-not-the-edge
kind: issue
title: A vertex-alone corner with a curved edge is read through a quadrant whose straight sides are not the edge, so a contact the edge itself parts is refused
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 7 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Tests:** 16 pairs of
`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs`
`ellipse_rims_tangent_outside_build_every_op`; 4 of
`review_4781_r1_probes.rs` `review_4781_kiss_with_overlap`; 11 of
`sheets_part_on_slanted_rims.rs` `rims_crossing_on_tangent_walls_build_every_op`.

`present_vertex_corner` and `present_curves_corner` read the corner as a
quadrant of an affine chart that holds the face. Its sides are not the edges:
- on a cylinder, a side along an ellipse rim is straight in the chart, so it
  is off the plane the tied-vertex arm reads and the arm answers nothing;
- on a plane, the side leans 1/16 past the rim's tangent (`LEANS`), so it
  crosses the other face's surface at a sine of 0.062, where the rim only
  touches it and bends away.

## Next

The ruling (2026-12-23): reading the edge should replace the stand-in, not sit
beside it, if that holds everywhere the stand-in is used.

The kiss and the crossing rims also need tier 3's fact for an edge inside a
corner (PR 9885).
