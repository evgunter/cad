---
id: a-recorded-radial-walked-the-radius-misses-its-vertex-by-a-rounding-at-far-poses
kind: issue
title: At a far pose a recorded radial walked the stored radius misses its vertex by a rounding of the pose, and validation escalates on segment_direction where the door refused before
status: closed
opened: 2026-11-28
closed: 2026-12-24
priority: P2
cost: M
---


Found by the signed-radius unit's review (PR 7686) and measured in its
fix pass: 5,040 generated `f64` documents (twelve arc verbs, seven
poses, sixty quantities each), head against main `f2815a232a`.

Seven of them refuse on both trees at a different stage, all at the
far pose (the fixture scaled by `1e6` about `(5e6, 5e6)`):

- **Two arcs of radius 3e6 to 4e6** (a clockwise bulge, bulge
  `−0.389`; a clockwise via arc). Main validated them and refused at
  the sweep door (`carrier_endpoint_end` and
  `carrier_matches_mapped_source`, `1.86e-9` against a band of
  `1e-9`). The head escalates in validation, `segment_direction`, on
  the same `1.86e-9`: the recorded radial walked the stored radius from
  the centre, `‖c + r·d − p‖`, misses the vertex by one rounding of a
  coordinate at `5e6`. The reading is new with the recorded radial: on
  main these verbs recorded none, and validation minted the radial from
  the points.
- **Five split circles** (radii `6e-4` to `17`, centred `6e6` out).
  Main built the door and refused the finish (`OutsideSessionBox`). The
  head refuses at the door, `carrier_matches_mapped_source`, `1.317e-9`:
  the recorded radials are `sin_cos` at the lane scalar and the vertex
  is `c + r·d` rounded at `6e6`.

None is a reading of a point against a radius
(`geom_core::radius_gap`): they are the recorded radial's own rounding
at a far pose. Nothing that built on main refuses here, and nothing
that refused builds.

`profile` `a_radius_is_decided_before_it_is_read::a_far_poses_recorded_radial_escalates_in_validation`
pins the first as it stands.

**Not examined:** whether `segment_direction` should be asked of a
constructed loop's recorded radial at all at `f64` (its construction
proves the walk over the reals), or should carry the pose's rounding
in its band as the door's checks do
(`segment_direction_resolution`).

**The tests that say it is closed.**
- The pinned document validates, or refuses with a resolution reading
  that names the pose's rounding, and the pin is restated.

**Moved by `boxfinish/unit-vec2` (2026-12-05).** A table no longer
carries directions and the `segment_direction` reading is gone, so the
far bulge and via documents read back as tables validate, their radials
minted from their points (`profile`'s
`a_far_poses_table_validates_with_its_radials_minted`, re-cut from the
row that pinned the escalation). A constructed loop's recorded radial
was never read against its vertex at validate, so what remains of this
row is the door's reading (`carrier_endpoint_end`,
`carrier_matches_mapped_source`) of the recorded radial at a far pose.
Measured in the fix pass: the far bulge read as a table validates and
its extrude refuses typed at the door, `DescriptionUncertified` →
`EndpointEnd` (`carrier_endpoint_end`), margin `1.862645149230957e-9`
against the band `(1e-9, 1e-8)`, the same number base escalated
`segment_direction` on (`sweep`'s
`a_far_poses_table_bulge_is_refused_typed_at_the_door`).

**Its witness stands past the session box (ONEROUND, PR 7272,
2026-12-11).** With certification asking the session box of every edge
(1 km per coordinate), the far bulge's door refuses at its first edge by
the box (`OutsideSessionBox`, margin about `-9e6` m) before
`carrier_endpoint_end` reads it, so `sweep`'s
`a_far_poses_table_bulge_is_refused_typed_at_the_door` is pinned at the
box's refusal. The rounding this row reads is a pose's at `5e6` m; inside
the box a coordinate's rounding is about `1e-13` m, four orders under
the band, so no witness inside the box is known to reach the miss.
Whoever takes the row decides whether it still stands.

## Closed (2026-12-24, tracker clean-up): moot

The row's own notes say it: the `segment_direction` reading is gone, and the witness stands at `5e6` m, where certification now refuses by the session box (1 km per coordinate). Inside the box a coordinate rounds by about `1e-13` m, four orders under the band, so no pose that is admitted can reach the miss.
