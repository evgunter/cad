---
id: a-parallel-within-tens-of-bands-of-an-apex-tilts-its-seam-out-of-its-plane-and-a-debug-build-panics
kind: issue
title: A cone's parallel within tens of bands of its apex takes its seam from the start point less the centre, so rounding tilts the seam out of the circle's plane and a build with debug assertions panics
status: closed
opened: 2026-12-23
priority: P2
cost: C
closed: 2026-12-24
pr: 10357
branch: embed/a-parallels-seam-off-the-frame
---


Filed by EMBED's `embed/leg-by-the-cones-parallel` lane, from the review
of PR 10170, which met it on that PR and on its base alike.

**What happens.** `SurfaceCurve::parallel` hands its circle a seam taken
from the start point less the centre (`SurfaceCurve::circle`,
`crates/geom-brep/src/curve_pair/on_surface.rs`). The start is read by
`surface.eval`, so its rounding is that of the model's coordinates. On a
parallel tens of bands in radius, about 1 m from the origin, that rounding
is past what `SurfaceCurve::plane_surface` asserts, "a curve's seam or
direction lies in its own plane", and a build with debug assertions panics.
`[profile.release]` sets `debug-assertions = true`, so a release build
does too.

**Seen** on random strips of a cone's face near its apex: 2 of 40 seeds of
the review's probe (`rv_cone_apex` in
`crates/topo/src/cone_leg_review.rs` on
`embed/leg-by-the-cones-parallel-review-c3b667`, with `RV_AP` down to tens
of bands). No body was seen to reach it, and no wrong side was read.

**Its sibling** is
`work/cpair/a-cone-rulings-direction-is-rounding-near-the-apex.md`: the same
assertion on a ruling, whose direction is formed the same way. Its mend, the
chart's own generator at `uv.x`, does not reach a parallel. The like for a
parallel is the chart's own radial there, a unit with no cancellation.

## Resolution (2026-12-24): it was the ruling, and no seam leaves its plane

**The panic was the ruling's.** Its assertion says "seam or direction" for
both. The review's probe, with the assertion naming the curve, 20 strips a
seed at slants from 1.5 to 3,000 bands: 16 of 160 seeds panic, all 16 on a
line and none on a circle. With the ruling's direction read off the frame
(PR 10170) and nothing else changed, none of the 160 does.

**A circle's seam cannot do it.** The seam is the start less the centre, as
this row says, but `SurfaceCurve::circle` squares it about the axis, and
`starting_at` takes the axis out of it again. What rounding leaves is in its
azimuth, a rounding over the radius, which moves a point of the circle by a
rounding. Over 400 drawn frames, up to 1e3 from the origin, with starts from 1
down to 1e-15 off the axis, no family's seam or direction stands more than
2.2e-16 out of its plane. So no kernel line changes.

**Every constructor of `on_surface.rs`, by what forms its directions:**

| | direction or seam | plane's normal |
|---|---|---|
| `ruling`, `from_apex` | the frame and the half-angle | the frame |
| `u_line` | the frame | the frame |
| `parallel`, `meridian` | start less centre, squared about the normal | the frame |
| `great_circle` | the same | the start's radius across the tangent given; one along the radius refuses |
| `about` | the same | the pole less the sphere's centre, a whole radius |

**Rows.**
- `a_circle_started_near_its_axis_has_its_seam_in_its_plane` (`on_surface.rs`):
  every family that is a circle, near its axis, as built and as started. Red
  where the seam is the start less the centre as it stands.
- `a_cell_near_a_cones_apex_and_short_of_the_face_is_outside`
  (`surface_stratum_rows.rs`): the cell written out in
  `a-cone-rulings-direction-is-rounding-near-the-apex`. Red with the ruling's
  old direction.
