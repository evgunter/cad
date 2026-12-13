---
id: a-spline-meridian-coplanar-only-to-rounding-gets-no-plane
kind: issue
title: A spline meridian whose control points are one plane only to rounding (a moved dome, a meridian at 30°) gets no plane, so its pairs refuse as before
status: dispatched
opened: 2026-12-13
priority: P2
cost: M
branch: embedsmooth/revolved-plane
---


## Finding

Moved here from
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
when that row closed (2026-12-13).

The dome of `crates/step-import/tests/fixtures/spline-pole/dome.step`,
asked pair by pair as two scopes, holds every pair at `f64`
(`a_spline_walls_pole_is_read_where_its_half_bands_meet::a_spline_domes_quarters_part_at_their_pole`).
It has not been asked with the body held as enclosures (`Interval`).

- **The pole-only pairs.** They read by the plane through the pole
  (`planes_through`, at a shared vertex alone). Whether that holds at
  `Interval` has not been measured.
- **The edge-sharing pairs.** They part by the plane their meridian
  lies in. `injective::spline_plane` builds that plane only where every
  control point of the edge is a point, one value for every member, and
  the points are decided coplanar exactly. On a net held as enclosures
  wider than a point (a moved dome, for one) it builds no plane, so
  these pairs would refuse `Uncertified { shared: Edge(_), arm:
  Departure }` at the depth floor beside the pole, as they did on main
  before. Reading them there needs a plane for every member of the
  family: a plane that holds the edge only to the band
  ([`Banded`], read by value) does not serve the corner beside the
  pole, whose reading needs the side's zero exactly.
- **A meridian off the axes.** The same test also refuses a meridian
  whose control points are coplanar in ℝ but not as stored. Take a
  meridian at 30°, its points `(ρ·cos 30°, ρ·sin 30°, z)` rounded to
  `f64`: generally no four of them lie on one plane exactly.

  The dome reads only because its meridians lie at 0°, 90°, 180° and
  270°, so its control points carry exact zeros. A revolved spline
  stated at any other quadrant boundary would refuse at its meridians
  as the dome did on main.
- **What a fix needs.** A plane for which, for every member, the
  meridian's side is zero exactly. One route is the face's own
  revolution: the side is a meridian of a surface of revolution whose
  axis the net states. That is not built.
