---
id: a-round-corner-over-walls-that-lean-refuses
kind: issue
title: blend: a round edge and the one it meets refuse at a corner whose walls lean off the face the edges share, alike or not
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-round-rim-ends-at-no-mitre-and-no-patch]
---

A round edge and the one it meets build at a corner only over walls square
to the face the two edges share. There are two refusals past that:

- **Walls that lean differently**, `UnbuiltEnd::WallsLeanApart`: a disc cut
  by a slanted plane. One band ends deeper than the other, so it would run
  on past the seam, cut off by the other band's wall: the overrun. Where
  the round band runs on, a plane cuts its torus in a spiric, which has a
  stored carrier where the plane is parallel to the axis, and a frustum in
  a conic. Where the straight band runs on, a cylinder or a cone cuts it.
- **Walls that lean alike**, `UnsupportedGeometry` ("a split edge's carrier
  has no closed-form parameter of a point on it"). The two bands end at
  one point of the third edge, and the seam is in hand. But the third edge
  is a conic held as a spline, and the plan cannot say where on it the foot
  stands (`surgery::foot_param`). An everyday way to it is to round the rim
  that a bevel left: the bevel's walls lean 45° alike. Its text also names
  the wrong lever, the edge being no line or circle.

Pinned by `band_round_turn::walls_that_lean_differently_refuse` and
`band_round_turn::a_corner_on_a_curved_third_edge_refuses`. The second is
the smaller half: the foot is the seam's own end, so its parameter is a
projection to be certified within the band.

## Read 2026-12-26 (nothing run)

Where the walls-lean-alike half stops: `foot_param` calls
`surgery::split_param_in_span`, which asks `Curve3::param_near`. That answers
for a line, a circle, an ellipse and a spiric, and `None` for `Nurbs` and
`Periodic`. So a third edge held as an ellipse or a spiric passes this read,
and only a spline-held one refuses. The splines do have a point projection,
a solve (`project` in `crates/geom/src/curves/projection.rs`), which this path
does not call. What follows it is an inside-the-span test on the parameter's
enclosure (`certified_lo(t - st0) > 0`), so a projected parameter has to carry
its own error there. That error is not looked at here. The same function also
serves `seam_split_param` and the split itself, so the answer goes in one place.
